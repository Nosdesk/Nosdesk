//! The tool registry: what an agent may do in Nosdesk, in one list.
//!
//! The MCP endpoint (`services::mcp`) lists and calls these, and the
//! in-product agent is meant to pass the same definitions to its model.
//! Nothing here knows about JSON-RPC.
//!
//! A tool runs as the person behind the request, in the request's workspace.
//! It calls the same handler code the matching REST route runs, with
//! extractors built from the request that carried the call, so role checks,
//! ticket and page visibility, the requester roster, sync emission and audit
//! triggers are the handlers' own and are not written twice. [`call`] is the
//! one place a tool's class is checked against the credential's scope.

mod docs;
mod response;
mod search;
mod tickets;

use actix_web::{FromRequest, HttpRequest};
use futures::future::LocalBoxFuture;
use serde::Serialize;
use serde_json::Value;

use crate::extractors::{AuthContext, TenantConn};
use crate::utils::scopes::{Action, Domain, ScopeSet};

pub use response::{handler_json, handler_result_json};

/// What a tool does, which decides the scope it needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolClass {
    /// Reads, with the caller's own visibility. Needs `mcp:read`.
    Read,
    /// Changes something nobody outside the team is told about. Needs
    /// `mcp:write`.
    Write,
    /// A write the requester may hear about (a status move to another
    /// category mails them). Needs `mcp:write`; kept apart so a caller that
    /// must not notify (the in-product agent) can leave these out.
    Notifying,
}

impl ToolClass {
    /// The MCP scope action a tool of this class needs.
    pub fn action(self) -> Action {
        match self {
            Self::Read => Action::Read,
            Self::Write | Self::Notifying => Action::Write,
        }
    }

    /// The scope string to name in a refusal.
    pub fn scope_name(self) -> &'static str {
        match self.action() {
            Action::Read => "mcp:read",
            Action::Write => "mcp:write",
        }
    }
}

/// The future a tool's body returns. Local: handler extractors hold an
/// `HttpRequest`, which stays on its worker.
pub type ToolFuture<'a> = LocalBoxFuture<'a, Result<Value, ToolError>>;

/// One tool.
pub struct Tool {
    /// snake_case, stable: agents and saved prompts name it.
    pub name: &'static str,
    /// A short label a host can show.
    pub title: &'static str,
    /// What it does and when to use it. Agents choose tools by this text.
    pub description: &'static str,
    pub class: ToolClass,
    /// Calling it twice with the same input leaves the same result.
    pub idempotent: bool,
    /// JSON Schema for the arguments.
    pub input_schema: fn() -> Value,
    pub run: for<'a> fn(&'a ToolCtx, Value) -> ToolFuture<'a>,
}

/// Every tool, in the order a host lists them.
pub fn all() -> &'static [Tool] {
    static TOOLS: [Tool; 7] = [
        search::SEARCH,
        tickets::GET_TICKET,
        tickets::LIST_MY_TICKETS,
        docs::GET_DOCUMENTATION,
        tickets::ADD_INTERNAL_NOTE,
        tickets::UPDATE_TICKET,
        tickets::CREATE_TICKET,
    ];
    &TOOLS
}

/// The tool called `name`.
pub fn find(name: &str) -> Option<&'static Tool> {
    all().iter().find(|t| t.name == name)
}

/// The authenticated request a tool runs on behalf of.
pub struct ToolCtx {
    req: HttpRequest,
    scopes: ScopeSet,
}

impl ToolCtx {
    /// A context for the request that carried the call, with the scope its
    /// credential holds.
    pub fn new(req: HttpRequest, scope: &str) -> Self {
        Self {
            req,
            scopes: ScopeSet::parse(scope),
        }
    }

    /// Whether this credential may call `tool`.
    pub fn may_call(&self, tool: &Tool) -> bool {
        self.scopes.grants(Domain::Mcp, tool.class.action())
    }

    /// The request, for handlers that take one.
    pub fn req(&self) -> &HttpRequest {
        &self.req
    }

    /// The request's workspace-pinned connection, as a handler gets it.
    pub async fn tenant_conn(&self) -> Result<TenantConn, ToolError> {
        TenantConn::extract(&self.req)
            .await
            .map_err(|_| ToolError::unavailable())
    }

    /// The caller, as a handler gets them.
    pub async fn auth(&self) -> Result<AuthContext, ToolError> {
        AuthContext::extract(&self.req)
            .await
            .map_err(|_| ToolError::not_permitted("Your account can't use this workspace"))
    }

    /// App data a handler takes (`web::Data<T>`).
    pub fn data<T: ?Sized + 'static>(&self) -> Result<actix_web::web::Data<T>, ToolError> {
        self.req
            .app_data::<actix_web::web::Data<T>>()
            .cloned()
            .ok_or_else(ToolError::unavailable)
    }
}

/// Run `tool` for `ctx`: the scope check, then the tool.
pub async fn call(ctx: &ToolCtx, tool: &Tool, args: Value) -> Result<Value, ToolError> {
    if !ctx.may_call(tool) {
        return Err(ToolError::not_permitted(format!(
            "This token needs the {} scope for {}",
            tool.class.scope_name(),
            tool.name
        )));
    }
    let args = match args {
        Value::Null => Value::Object(Default::default()),
        Value::Object(_) => args,
        _ => return Err(ToolError::invalid_input("Arguments must be an object")),
    };
    (tool.run)(ctx, args).await
}

/// Why a tool call failed, in words an agent can act on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolErrorKind {
    /// It doesn't exist, or the caller can't see it.
    NotFound,
    /// The caller's role or the token's scope doesn't allow it.
    NotPermitted,
    /// The arguments are wrong; fix them and retry.
    InvalidInput,
    /// It changed underneath; read it again.
    Conflict,
    /// Too many calls; wait and retry.
    RateLimited,
    /// Something on the server failed; retrying later may work.
    TemporaryFailure,
}

impl ToolErrorKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotFound => "not_found",
            Self::NotPermitted => "not_permitted",
            Self::InvalidInput => "invalid_input",
            Self::Conflict => "conflict",
            Self::RateLimited => "rate_limited",
            Self::TemporaryFailure => "temporary_failure",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ToolError {
    pub kind: ToolErrorKind,
    pub message: String,
}

impl ToolError {
    pub fn new(kind: ToolErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(ToolErrorKind::NotFound, message)
    }

    pub fn not_permitted(message: impl Into<String>) -> Self {
        Self::new(ToolErrorKind::NotPermitted, message)
    }

    pub fn invalid_input(message: impl Into<String>) -> Self {
        Self::new(ToolErrorKind::InvalidInput, message)
    }

    pub fn unavailable() -> Self {
        Self::new(
            ToolErrorKind::TemporaryFailure,
            "Nosdesk couldn't complete this just now",
        )
    }
}

/// Argument readers shared by the tools.
pub(crate) mod args {
    use super::ToolError;
    use serde_json::Value;

    /// A string argument, trimmed; `None` when absent, null or blank.
    pub fn opt_str<'a>(args: &'a Value, key: &str) -> Result<Option<&'a str>, ToolError> {
        match args.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(s)) => {
                let s = s.trim();
                Ok((!s.is_empty()).then_some(s))
            }
            Some(_) => Err(ToolError::invalid_input(format!("{key} must be a string"))),
        }
    }

    /// A required string argument.
    pub fn str<'a>(args: &'a Value, key: &str) -> Result<&'a str, ToolError> {
        opt_str(args, key)?.ok_or_else(|| ToolError::invalid_input(format!("{key} is required")))
    }

    /// A ticket number, given as `432`, `"432"` or `"#432"`.
    pub fn ticket_number(args: &Value, key: &str) -> Result<i32, ToolError> {
        let bad = || ToolError::invalid_input(format!("{key} must be a ticket number like 432"));
        match args.get(key) {
            Some(Value::Number(n)) => n
                .as_i64()
                .and_then(|n| i32::try_from(n).ok())
                .filter(|n| *n > 0)
                .ok_or_else(bad),
            Some(Value::String(s)) => s
                .trim()
                .trim_start_matches('#')
                .parse::<i32>()
                .ok()
                .filter(|n| *n > 0)
                .ok_or_else(bad),
            None | Some(Value::Null) => Err(ToolError::invalid_input(format!("{key} is required"))),
            Some(_) => Err(bad()),
        }
    }

    /// A whole-number argument within `min..=max`, or `default` when absent.
    pub fn int_in(
        args: &Value,
        key: &str,
        default: i64,
        min: i64,
        max: i64,
    ) -> Result<i64, ToolError> {
        match args.get(key) {
            None | Some(Value::Null) => Ok(default),
            Some(v) => v
                .as_i64()
                .filter(|n| (min..=max).contains(n))
                .ok_or_else(|| {
                    ToolError::invalid_input(format!(
                        "{key} must be a whole number from {min} to {max}"
                    ))
                }),
        }
    }

    /// A boolean argument, or `default` when absent.
    pub fn bool_or(args: &Value, key: &str, default: bool) -> Result<bool, ToolError> {
        match args.get(key) {
            None | Some(Value::Null) => Ok(default),
            Some(Value::Bool(b)) => Ok(*b),
            Some(_) => Err(ToolError::invalid_input(format!(
                "{key} must be true or false"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_unique_snake_case() {
        let mut seen = std::collections::HashSet::new();
        for tool in all() {
            assert!(seen.insert(tool.name), "duplicate tool {}", tool.name);
            assert!(
                tool.name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c == '_'),
                "{} is not snake_case",
                tool.name
            );
            let schema = (tool.input_schema)();
            assert_eq!(schema["type"], "object", "{} schema", tool.name);
        }
    }

    #[test]
    fn a_read_scope_reaches_only_read_tools() {
        let scopes = ScopeSet::parse("mcp:read");
        for tool in all() {
            assert_eq!(
                scopes.grants(Domain::Mcp, tool.class.action()),
                tool.class == ToolClass::Read,
                "{}",
                tool.name
            );
        }
    }

    #[test]
    fn ticket_numbers_read_the_way_people_say_them() {
        let v = serde_json::json!({ "a": 432, "b": "#432", "c": " 432 ", "d": "x", "e": 0 });
        assert_eq!(args::ticket_number(&v, "a").unwrap(), 432);
        assert_eq!(args::ticket_number(&v, "b").unwrap(), 432);
        assert_eq!(args::ticket_number(&v, "c").unwrap(), 432);
        assert!(args::ticket_number(&v, "d").is_err());
        assert!(args::ticket_number(&v, "e").is_err());
        assert!(args::ticket_number(&v, "missing").is_err());
    }
}
