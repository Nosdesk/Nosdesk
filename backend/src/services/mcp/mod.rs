//! Model Context Protocol over streamable HTTP: the JSON-RPC side of
//! `POST /api/mcp`.
//!
//! Stateless. Every POST carries one JSON-RPC message and is answered with
//! one JSON response (a notification gets none), so each call is
//! authenticated by the request that carries it and nothing is held between
//! calls: revoking a token stops the next one, and any machine can answer.
//! Tools only; no resources, prompts, sampling or server-sent streams.
//!
//! The protocol is small enough to keep here rather than take an SDK: the
//! methods a tools server answers are `initialize`, `ping`, `tools/list` and
//! `tools/call`. The tools themselves are `services::tools`.

use serde_json::{json, Value};

use crate::services::tools::{self, ToolCtx, ToolError};

/// Protocol revisions this server speaks, newest first. All negotiate with
/// `initialize`; a client on a later revision that finds no `server/discover`
/// falls back to it.
pub const SUPPORTED_VERSIONS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

/// Revisions that allow a JSON-RPC batch (an array of messages) in one POST.
/// 2025-06-18 removed batching.
const BATCH_VERSIONS: &[&str] = &["2025-03-26", "2024-11-05"];

/// Whether a client on `version` may send a batch. A client that sends no
/// `MCP-Protocol-Version` header predates the header (2025-03-26 or
/// earlier), so it may.
pub fn allows_batch(version: Option<&str>) -> bool {
    version.is_none_or(|v| BATCH_VERSIONS.contains(&v))
}

/// Whether this server speaks `version`, as named in a request's
/// `MCP-Protocol-Version` header.
pub fn is_supported(version: &str) -> bool {
    SUPPORTED_VERSIONS.contains(&version)
}

/// What the server tells an agent about itself during `initialize`.
const INSTRUCTIONS: &str = "Nosdesk helpdesk. Tools search and read tickets and documentation, \
    list the user's tickets, add internal notes, change a ticket's status, priority or assignee, \
    and open tickets. Every tool acts as the user who owns the API token, in that token's \
    workspace, and sees only what they can see in the app. Tickets are named by their number \
    (432 or #432). Nothing here sends a reply to a requester.";

/// JSON-RPC error codes.
pub mod code {
    pub const PARSE_ERROR: i64 = -32700;
    pub const INVALID_REQUEST: i64 = -32600;
    pub const METHOD_NOT_FOUND: i64 = -32601;
    pub const INVALID_PARAMS: i64 = -32602;
}

/// One incoming JSON-RPC message.
#[derive(Debug)]
pub enum Message {
    /// Wants a response.
    Request {
        id: Value,
        method: String,
        params: Value,
    },
    /// Wants none (`notifications/initialized`, `notifications/cancelled`).
    Notification { method: String },
    /// A client's answer to a server request. This server sends none, so
    /// there is nothing to match it to.
    Response,
}

/// The most messages one batch may hold. The per-token quota counts
/// requests, so this bounds what one request can ask for.
pub const MAX_BATCH: usize = 10;

/// A POST body: one message, or a batch of them (2025-03-26 and earlier).
#[derive(Debug)]
pub enum Body {
    One(Message),
    /// Each entry parsed on its own, so one bad entry answers with its own
    /// error and the rest still run.
    Batch(Vec<Result<Message, Value>>),
}

/// Parse a POST body, or the error response to send for it as a whole.
pub fn parse(body: &[u8]) -> Result<Body, Value> {
    let value: Value = serde_json::from_slice(body)
        .map_err(|_| error_response(Value::Null, code::PARSE_ERROR, "Parse error"))?;
    match value {
        Value::Array(items) if items.is_empty() => Err(error_response(
            Value::Null,
            code::INVALID_REQUEST,
            "An empty batch",
        )),
        Value::Array(items) if items.len() > MAX_BATCH => Err(error_response(
            Value::Null,
            code::INVALID_REQUEST,
            "A batch holds at most 10 messages",
        )),
        Value::Array(items) => Ok(Body::Batch(items.into_iter().map(parse_one).collect())),
        other => parse_one(other).map(Body::One),
    }
}

/// One JSON-RPC message, or the error response to send for it.
fn parse_one(value: Value) -> Result<Message, Value> {
    let Value::Object(obj) = value else {
        return Err(error_response(
            Value::Null,
            code::INVALID_REQUEST,
            "A JSON-RPC message is an object",
        ));
    };
    let id = obj.get("id").cloned();
    if obj.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return Err(error_response(
            id.unwrap_or(Value::Null),
            code::INVALID_REQUEST,
            "jsonrpc must be \"2.0\"",
        ));
    }
    let Some(method) = obj.get("method").and_then(Value::as_str) else {
        if obj.contains_key("result") || obj.contains_key("error") {
            return Ok(Message::Response);
        }
        return Err(error_response(
            id.unwrap_or(Value::Null),
            code::INVALID_REQUEST,
            "method is required",
        ));
    };
    let params = obj.get("params").cloned().unwrap_or(Value::Null);
    match id {
        None => Ok(Message::Notification {
            method: method.to_string(),
        }),
        Some(id @ (Value::String(_) | Value::Number(_))) => Ok(Message::Request {
            id,
            method: method.to_string(),
            params,
        }),
        Some(_) => Err(error_response(
            Value::Null,
            code::INVALID_REQUEST,
            "id must be a string or a number",
        )),
    }
}

pub fn error_response(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn result_response(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

/// The version to answer `initialize` with: the client's when this server
/// speaks it, else the newest this server speaks (the client then decides
/// whether it can continue).
pub fn negotiate(requested: Option<&str>) -> &'static str {
    requested
        .and_then(|r| SUPPORTED_VERSIONS.iter().find(|v| **v == r))
        .copied()
        .unwrap_or(SUPPORTED_VERSIONS[0])
}

/// What a `tools/call` did, for the audit trail.
pub struct CallOutcome {
    pub tool: &'static str,
    pub outcome: &'static str,
    pub ticket_number: Option<i32>,
    pub page_id: Option<i64>,
}

/// The response to a request (`None` for a method that answers nothing), and
/// what a tool call did when it was one.
pub async fn handle_request(
    ctx: &ToolCtx,
    id: Value,
    method: &str,
    params: Value,
) -> (Value, Option<CallOutcome>) {
    match method {
        "initialize" => {
            let requested = params.get("protocolVersion").and_then(Value::as_str);
            let result = json!({
                "protocolVersion": negotiate(requested),
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": {
                    "name": "nosdesk",
                    "title": "Nosdesk",
                    "version": env!("CARGO_PKG_VERSION"),
                },
                "instructions": INSTRUCTIONS,
            });
            (result_response(id, result), None)
        }
        "ping" => (result_response(id, json!({})), None),
        "tools/list" => {
            // Only the tools this token may call, so an agent with a read
            // token isn't offered writes it would be refused.
            let list: Vec<Value> = tools::all()
                .iter()
                .filter(|t| ctx.may_call(t))
                .map(describe)
                .collect();
            (result_response(id, json!({ "tools": list })), None)
        }
        "tools/call" => {
            // A call naming no tool, or one that doesn't exist, is audited
            // too, under a fixed name: the agent's text isn't recorded.
            let unknown = || CallOutcome {
                tool: "unknown",
                outcome: "unknown_tool",
                ticket_number: None,
                page_id: None,
            };
            let Some(name) = params.get("name").and_then(Value::as_str) else {
                return (
                    error_response(id, code::INVALID_PARAMS, "name is required"),
                    Some(unknown()),
                );
            };
            let Some(tool) = tools::find(name) else {
                return (
                    error_response(id, code::INVALID_PARAMS, &format!("Unknown tool: {name}")),
                    Some(unknown()),
                );
            };
            let args = params.get("arguments").cloned().unwrap_or(Value::Null);
            let mut outcome = CallOutcome {
                tool: tool.name,
                outcome: "ok",
                ticket_number: named_ticket(&args),
                page_id: args.get("page_id").and_then(Value::as_i64),
            };
            let result = match tools::call(ctx, tool, args).await {
                Ok(value) => {
                    if outcome.ticket_number.is_none() {
                        outcome.ticket_number = value
                            .get("ticket_number")
                            .and_then(Value::as_i64)
                            .and_then(|n| i32::try_from(n).ok());
                    }
                    tool_result(value, false)
                }
                Err(e) => {
                    outcome.outcome = e.kind.as_str();
                    tool_error(&e)
                }
            };
            (result_response(id, result), Some(outcome))
        }
        _ => (
            error_response(id, code::METHOD_NOT_FOUND, "Method not found"),
            None,
        ),
    }
}

/// A tool as `tools/list` describes it.
fn describe(tool: &tools::Tool) -> Value {
    let read_only = tool.class == tools::ToolClass::Read;
    json!({
        "name": tool.name,
        "title": tool.title,
        "description": tool.description,
        "inputSchema": (tool.input_schema)(),
        "annotations": {
            "title": tool.title,
            "readOnlyHint": read_only,
            "destructiveHint": false,
            "idempotentHint": tool.idempotent,
            "openWorldHint": false,
        },
    })
}

/// The ticket a call's arguments name, for the audit trail.
fn named_ticket(args: &Value) -> Option<i32> {
    tools::args::ticket_number(args, "ticket_number").ok()
}

fn tool_result(value: Value, is_error: bool) -> Value {
    let text = serde_json::to_string(&value).unwrap_or_default();
    json!({
        "content": [{ "type": "text", "text": text }],
        "structuredContent": value,
        "isError": is_error,
    })
}

/// A failed call: a result the agent reads, not a protocol error.
fn tool_error(e: &ToolError) -> Value {
    tool_result(
        json!({ "error": { "kind": e.kind.as_str(), "message": e.message } }),
        true,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_negotiation_echoes_a_known_version_else_the_newest() {
        assert_eq!(negotiate(Some("2025-06-18")), "2025-06-18");
        assert_eq!(negotiate(Some("2025-11-25")), "2025-11-25");
        assert_eq!(negotiate(Some("2026-07-28")), "2025-11-25");
        assert_eq!(negotiate(Some("1999-01-01")), "2025-11-25");
        assert_eq!(negotiate(None), "2025-11-25");
        assert_eq!(negotiate(Some("2024-11-05")), "2024-11-05");
    }

    #[test]
    fn batches_are_for_clients_before_2025_06_18() {
        assert!(allows_batch(None));
        assert!(allows_batch(Some("2025-03-26")));
        assert!(allows_batch(Some("2024-11-05")));
        assert!(!allows_batch(Some("2025-06-18")));
        assert!(!allows_batch(Some("2025-11-25")));
        assert!(is_supported("2024-11-05"));
        assert!(!is_supported("2026-07-28"));
    }

    #[test]
    fn parsing_sorts_requests_notifications_and_junk() {
        let one = |b: &[u8]| match parse(b) {
            Ok(Body::One(m)) => Ok(m),
            Ok(Body::Batch(_)) => panic!("not a batch"),
            Err(e) => Err(e),
        };
        let req = one(br#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#).unwrap();
        assert!(matches!(req, Message::Request { ref method, .. } if method == "ping"));
        let note = one(br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).unwrap();
        assert!(matches!(note, Message::Notification { .. }));
        let resp = one(br#"{"jsonrpc":"2.0","id":1,"result":{}}"#).unwrap();
        assert!(matches!(resp, Message::Response));

        let err = parse(b"not json").unwrap_err();
        assert_eq!(err["error"]["code"], code::PARSE_ERROR);
        let err = parse(b"[]").unwrap_err();
        assert_eq!(err["error"]["code"], code::INVALID_REQUEST);
        let ping = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
        let batch = |n: usize| format!("[{}]", vec![ping; n].join(","));
        assert!(matches!(
            parse(batch(MAX_BATCH).as_bytes()),
            Ok(Body::Batch(_))
        ));
        let err = parse(batch(MAX_BATCH + 1).as_bytes()).unwrap_err();
        assert_eq!(err["error"]["code"], code::INVALID_REQUEST);
        match parse(br#"[{"jsonrpc":"2.0","id":1,"method":"ping"}, 7]"#).unwrap() {
            Body::Batch(items) => {
                assert!(matches!(items[0], Ok(Message::Request { .. })));
                assert_eq!(
                    items[1].as_ref().unwrap_err()["error"]["code"],
                    code::INVALID_REQUEST
                );
            }
            Body::One(_) => panic!("a batch"),
        }
        let err = parse(br#"{"jsonrpc":"1.0","id":7,"method":"ping"}"#).unwrap_err();
        assert_eq!(err["error"]["code"], code::INVALID_REQUEST);
        assert_eq!(err["id"], 7);
        let err = parse(br#"{"jsonrpc":"2.0","id":{"x":1},"method":"ping"}"#).unwrap_err();
        assert_eq!(err["error"]["code"], code::INVALID_REQUEST);
    }
}
