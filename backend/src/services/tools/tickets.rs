//! Ticket tools: read one, list mine, add an internal note, change fields,
//! open one. Each calls the handler the matching REST route runs.

use std::collections::HashMap;
use std::sync::Arc;

use actix_web::{web, FromRequest};
use serde_json::{json, Value};
use uuid::Uuid;

use super::{
    args, handler_json, handler_result_json, Tool, ToolClass, ToolCtx, ToolError, ToolFuture,
};
use crate::extractors::{ScopedStorage, TenantConn, TicketAccess};
use crate::models::{ContentFormat, TicketPriority, WorkflowState};
use crate::services::search::SearchService;

/// Comments `get_ticket` returns, newest last.
const COMMENT_LIMIT: usize = 20;
/// Characters of a comment's text `get_ticket` returns.
const COMMENT_CHARS: usize = 2_000;
/// Characters of a ticket's description `get_ticket` returns.
const DESCRIPTION_CHARS: usize = 4_000;
/// Longest note or description a write tool accepts.
const MAX_TEXT_CHARS: usize = 20_000;

const PRIORITIES: &[&str] = &["none", "low", "medium", "high", "urgent"];

pub const GET_TICKET: Tool = Tool {
    name: "get_ticket",
    title: "Read a ticket",
    description: "Read one ticket by its number: title, status, priority, requester, assignee, \
        dates, description and the latest comments. Use it when someone names a ticket \
        (\"what's happening with 432\") or after search finds one. Internal notes appear \
        only when the token's user is on the helpdesk team.",
    class: ToolClass::Read,
    idempotent: true,
    input_schema: ticket_number_schema,
    run: get_ticket,
};

pub const LIST_MY_TICKETS: Tool = Tool {
    name: "list_my_tickets",
    title: "List my tickets",
    description: "List the tickets assigned to the token's user (or, with relation \
        \"requested\", the ones they asked for), most urgent first. Use it for \"what's on my \
        plate\" or \"what should I do next\". Open tickets only unless open_only is false. \
        Pass next_cursor back to get the next page.",
    class: ToolClass::Read,
    idempotent: true,
    input_schema: list_schema,
    run: list_my_tickets,
};

pub const ADD_INTERNAL_NOTE: Tool = Tool {
    name: "add_internal_note",
    title: "Add an internal note",
    description: "Add an internal note to a ticket. Internal notes are seen only by the \
        helpdesk team and are never sent to the requester. Use it to record what was found \
        or done (\"note on 432 that the router was replaced\"). Markdown is accepted.",
    class: ToolClass::Write,
    idempotent: false,
    input_schema: note_schema,
    run: add_internal_note,
};

pub const UPDATE_TICKET: Tool = Tool {
    name: "update_ticket",
    title: "Change a ticket",
    description: "Change a ticket's status, priority or assignee; fields left out stay as they \
        are. status is one of the workspace's workflow state names (an unknown name lists \
        them). assignee is \"me\", a person's name or uuid, or an empty string to unassign. \
        Moving a ticket to a resolved or closed status tells its requester, as it does in \
        the app.",
    class: ToolClass::Notifying,
    idempotent: true,
    input_schema: update_schema,
    run: update_ticket,
};

pub const CREATE_TICKET: Tool = Tool {
    name: "create_ticket",
    title: "Open a ticket",
    description: "Open a new ticket. The token's user is the requester unless a helpdesk team \
        member names another person by uuid. The description is added as the first note \
        (internal for the helpdesk team). No acknowledgement email is sent.",
    class: ToolClass::Write,
    idempotent: false,
    input_schema: create_schema,
    run: create_ticket,
};

fn ticket_number_schema() -> Value {
    json!({
        "type": "object",
        "properties": { "ticket_number": ticket_number_property() },
        "required": ["ticket_number"],
        "additionalProperties": false
    })
}

fn ticket_number_property() -> Value {
    json!({
        "type": ["integer", "string"],
        "description": "The ticket's number, as people say it: 432 or \"#432\"."
    })
}

fn list_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "relation": {
                "type": "string",
                "enum": ["assigned", "requested"],
                "description": "Assigned to me (the default for the helpdesk team) or requested by me (the default for everyone else)."
            },
            "open_only": { "type": "boolean", "default": true },
            "limit": { "type": "integer", "minimum": 1, "maximum": 50, "default": 20 },
            "cursor": { "type": "string", "description": "next_cursor from the previous page." }
        },
        "additionalProperties": false
    })
}

fn note_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "ticket_number": ticket_number_property(),
            "text": { "type": "string", "description": "The note, in Markdown.", "maxLength": MAX_TEXT_CHARS }
        },
        "required": ["ticket_number", "text"],
        "additionalProperties": false
    })
}

fn update_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "ticket_number": ticket_number_property(),
            "status": { "type": "string", "description": "A workflow state name, such as \"In progress\"." },
            "priority": { "type": "string", "enum": PRIORITIES },
            "assignee": { "type": "string", "description": "\"me\", a person's name or uuid, or \"\" to unassign." }
        },
        "required": ["ticket_number"],
        "additionalProperties": false
    })
}

fn create_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "title": { "type": "string", "maxLength": 255 },
            "description": { "type": "string", "description": "Markdown.", "maxLength": MAX_TEXT_CHARS },
            "priority": { "type": "string", "enum": PRIORITIES },
            "requester_uuid": { "type": "string", "description": "Helpdesk team only: who the ticket is for." }
        },
        "required": ["title"],
        "additionalProperties": false
    })
}

/// The ticket numbered `number`, through the extractor's own gate.
async fn access(ctx: &ToolCtx, number: i32) -> Result<TicketAccess, ToolError> {
    match TicketAccess::for_number(ctx.req(), number).await {
        Ok(access) => Ok(access),
        // A refusal maps to its kind; a refusal that somehow reads as a
        // success is still no access.
        Err(e) => Err(handler_result_json(Err(e))
            .await
            .err()
            .unwrap_or_else(ToolError::unavailable)),
    }
}

/// The workspace's workflow states by id.
fn states(tc: &mut TenantConn) -> Result<HashMap<i32, WorkflowState>, ToolError> {
    tc.run(crate::repository::workflow_states::list_all)
        .map(|rows| rows.into_iter().map(|s| (s.id, s)).collect())
        .map_err(|_| ToolError::unavailable())
}

fn status_of(states: &HashMap<i32, WorkflowState>, id: Option<i64>) -> Value {
    match id
        .and_then(|id| i32::try_from(id).ok())
        .and_then(|id| states.get(&id))
    {
        Some(s) => json!({ "name": s.name, "category": s.category.as_str() }),
        None => Value::Null,
    }
}

fn person(user: &Value) -> Value {
    if user.is_null() {
        return Value::Null;
    }
    // An erased person's record has no name. Say so, or an empty name reads as
    // a ticket with nobody on it.
    if !user["erased_at"].is_null() {
        return json!({ "uuid": user["uuid"], "name": "Erased person", "erased": true });
    }
    json!({ "uuid": user["uuid"], "name": user["name"] })
}

/// `text`'s first `max` characters, marked when cut.
fn clip(text: &str, max: usize) -> String {
    let text = text.trim();
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max).collect();
    out.push_str(" [truncated]");
    out
}

fn plain(html: &str) -> String {
    crate::utils::content::html_to_plaintext(html)
}

/// The fields a ticket list row and a full ticket share.
fn summary(t: &Value, states: &HashMap<i32, WorkflowState>) -> Value {
    json!({
        "ticket_number": t["number"],
        "title": t["title"],
        "status": status_of(states, t["workflow_state_id"].as_i64()),
        "priority": t["priority"],
        "requester": person(&t["requester_user"]),
        "assignee": person(&t["assignee_user"]),
        "created_at": t["created"],
        "updated_at": t["modified"],
    })
}

fn get_ticket(ctx: &ToolCtx, args: Value) -> ToolFuture<'_> {
    Box::pin(async move {
        let number = args::ticket_number(&args, "ticket_number")?;
        let access = access(ctx, number).await?;
        let staff = access.auth.can_handle_tickets();
        let mut tc = ctx.tenant_conn().await?;
        let workspace_id = tc.workspace_id();
        let states = states(&mut tc)?;
        let body = handler_json(
            ctx.req(),
            crate::handlers::tickets::get_ticket(tc.clone(), access).await,
        )
        .await?;

        let mut out = summary(&body, &states);
        out["closed_at"] = body["closed_at"].clone();
        out["due_date"] = body["due_date"].clone();
        out["description"] = body["article_content"]
            .as_str()
            .map(|d| json!(clip(&plain(d), DESCRIPTION_CHARS)))
            .unwrap_or(Value::Null);
        // The handler answers newest first; an agent reads a conversation in
        // order, so the latest few come oldest first.
        let comments = body["comments"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default();
        let mut latest: Vec<Value> = comments
            .iter()
            .take(COMMENT_LIMIT)
            .map(|c| {
                json!({
                    "author": c["user"]["name"],
                    "created_at": c["created_at"],
                    "internal_note": c["is_internal"],
                    "text": clip(&plain(c["content"].as_str().unwrap_or_default()), COMMENT_CHARS),
                })
            })
            .collect();
        latest.reverse();
        out["comments"] = Value::Array(latest);
        out["comments_total"] = json!(comments.len());
        // Linked tickets by number, for the team; the requester's view of a
        // ticket doesn't list them.
        if staff {
            let linked: Vec<i32> = body["linked_tickets"]
                .as_array()
                .map(|ids| {
                    ids.iter()
                        .filter_map(|v| v.as_i64())
                        .filter_map(|v| i32::try_from(v).ok())
                        .collect()
                })
                .unwrap_or_default();
            if let (false, Some(ws)) = (linked.is_empty(), workspace_id) {
                let numbers = tc
                    .run(|conn| crate::repository::tickets::numbers_of(conn, ws, &linked))
                    .map_err(|_| ToolError::unavailable())?;
                let mut numbers: Vec<i32> = numbers.into_values().collect();
                numbers.sort_unstable();
                out["linked_tickets"] = json!(numbers);
            }
        }
        Ok(out)
    })
}

/// The page a list cursor names. Opaque to the agent: base64 of the page.
fn decode_cursor(cursor: &str) -> Result<i64, ToolError> {
    use base64::Engine as _;
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(cursor.as_bytes())
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .and_then(|s| s.strip_prefix("page:").and_then(|p| p.parse::<i64>().ok()))
        .filter(|p| *p >= 1)
        .ok_or_else(|| ToolError::invalid_input("cursor is not one this tool returned"))
}

fn encode_cursor(page: i64) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(format!("page:{page}"))
}

fn list_my_tickets(ctx: &ToolCtx, args: Value) -> ToolFuture<'_> {
    Box::pin(async move {
        let auth = ctx.auth().await?;
        let relation = match args::opt_str(&args, "relation")? {
            None if auth.can_handle_tickets() => "assigned",
            None => "requested",
            Some(r @ ("assigned" | "requested")) => r,
            Some(_) => {
                return Err(ToolError::invalid_input(
                    "relation is assigned or requested",
                ))
            }
        };
        let open_only = args::bool_or(&args, "open_only", true)?;
        let limit = args::int_in(&args, "limit", 20, 1, 50)?;
        let page = match args::opt_str(&args, "cursor")? {
            Some(c) => decode_cursor(c)?,
            None => 1,
        };

        let me = auth.user_uuid.to_string();
        let mut params = json!({
            "page": page,
            "pageSize": limit,
            "sortField": "priority",
            "sortDirection": "desc",
            "hideHeld": false,
        });
        params[if relation == "assigned" {
            "assignee"
        } else {
            "requester"
        }] = json!(me);
        if open_only {
            params["status"] = json!("open,in-progress");
        }
        let params = serde_json::from_value(params).map_err(|_| ToolError::unavailable())?;

        let mut tc = ctx.tenant_conn().await?;
        let states = states(&mut tc)?;
        let body = handler_json(
            ctx.req(),
            crate::handlers::tickets::get_paginated_tickets(tc, web::Query(params), auth).await,
        )
        .await?;
        let tickets: Vec<Value> = body["data"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
            .map(|t| summary(t, &states))
            .collect();
        let total_pages = body["totalPages"].as_i64().unwrap_or(1);
        let mut out = json!({ "tickets": tickets, "total": body["total"] });
        if page < total_pages {
            out["next_cursor"] = json!(encode_cursor(page + 1));
        }
        Ok(out)
    })
}

/// A note or description from the arguments, within bounds.
fn text_arg<'a>(args: &'a Value, key: &str, required: bool) -> Result<Option<&'a str>, ToolError> {
    let text = if required {
        Some(args::str(args, key)?)
    } else {
        args::opt_str(args, key)?
    };
    if text.is_some_and(|t| t.chars().count() > MAX_TEXT_CHARS) {
        return Err(ToolError::invalid_input(format!(
            "{key} is longer than {MAX_TEXT_CHARS} characters"
        )));
    }
    Ok(text)
}

/// Add a comment through the comment handler. `internal` is decided by the
/// calling tool, never by the agent's arguments.
async fn add_comment(
    ctx: &ToolCtx,
    access: TicketAccess,
    text: &str,
    internal: bool,
) -> Result<Value, ToolError> {
    let req = ctx.req();
    let body = crate::models::NewCommentWithAttachments {
        content: text.to_string(),
        attachments: Vec::new(),
        content_format: ContentFormat::Markdown,
        is_internal: internal,
        client_id: None,
    };
    let storage = ScopedStorage::extract(req)
        .await
        .map_err(|_| ToolError::unavailable())?;
    handler_json(
        req,
        crate::handlers::add_comment_to_ticket(
            access,
            web::Json(body),
            ctx.data::<crate::db::Pool>()?,
            ctx.tenant_conn().await?,
            storage,
            ctx.data::<Arc<SearchService>>()?,
            ctx.data::<Arc<crate::services::outbound_email::OutboundEmailResolver>>()?,
            req.clone(),
        )
        .await,
    )
    .await
}

fn add_internal_note(ctx: &ToolCtx, args: Value) -> ToolFuture<'_> {
    Box::pin(async move {
        let number = args::ticket_number(&args, "ticket_number")?;
        let text = text_arg(&args, "text", true)?.unwrap_or_default();
        let access = access(ctx, number).await?;
        let comment = add_comment(ctx, access, text, true).await?;
        Ok(json!({
            "ticket_number": number,
            "comment_id": comment["id"],
            "created_at": comment["created_at"],
            "internal_note": true,
        }))
    })
}

fn update_ticket(ctx: &ToolCtx, args: Value) -> ToolFuture<'_> {
    Box::pin(async move {
        let number = args::ticket_number(&args, "ticket_number")?;
        let status = args::opt_str(&args, "status")?;
        let priority = args::opt_str(&args, "priority")?;
        // An empty string unassigns, so read it untrimmed of meaning.
        let assignee = match args.get("assignee") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) => Some(s.trim()),
            Some(_) => return Err(ToolError::invalid_input("assignee must be a string")),
        };
        if status.is_none() && priority.is_none() && assignee.is_none() {
            return Err(ToolError::invalid_input(
                "Give at least one of status, priority or assignee",
            ));
        }

        let access = access(ctx, number).await?;
        let mut tc = ctx.tenant_conn().await?;
        let states = states(&mut tc)?;
        let mut body = serde_json::Map::new();
        let mut changed = Vec::new();
        if let Some(name) = status {
            let state = states
                .values()
                .filter(|s| s.archived_at.is_none())
                .find(|s| s.name.eq_ignore_ascii_case(name))
                .ok_or_else(|| {
                    let mut names: Vec<&WorkflowState> = states
                        .values()
                        .filter(|s| s.archived_at.is_none())
                        .collect();
                    names.sort_by_key(|s| (s.category.as_str(), s.position));
                    let names: Vec<&str> = names.iter().map(|s| s.name.as_str()).collect();
                    ToolError::invalid_input(format!(
                        "Unknown status \"{name}\". This workspace's statuses: {}",
                        names.join(", ")
                    ))
                })?;
            body.insert("workflow_state_id".into(), json!(state.id));
            changed.push("status");
        }
        if let Some(p) = priority {
            let p = TicketPriority::parse(p).ok_or_else(|| {
                ToolError::invalid_input("priority is none, low, medium, high or urgent")
            })?;
            body.insert("priority".into(), json!(p.as_str()));
            changed.push("priority");
        }
        if let Some(a) = assignee {
            let value = if a.eq_ignore_ascii_case("me") {
                access.auth.user_uuid.to_string()
            } else {
                a.to_string()
            };
            body.insert("assignee".into(), json!(value));
            changed.push("assignee");
        }

        let auth = access.auth.clone();
        let result = crate::handlers::tickets::update_ticket_partial(
            tc,
            ctx.data::<Arc<SearchService>>()?,
            auth,
            access,
            web::Json(Value::Object(body)),
            ctx.req().clone(),
        )
        .await;
        let ticket = handler_result_json(result).await?;
        let mut out = summary(&ticket, &states);
        out["changed"] = json!(changed);
        Ok(out)
    })
}

fn create_ticket(ctx: &ToolCtx, args: Value) -> ToolFuture<'_> {
    Box::pin(async move {
        let title = args::str(&args, "title")?;
        if title.chars().count() > 255 {
            return Err(ToolError::invalid_input(
                "title is longer than 255 characters",
            ));
        }
        let description = text_arg(&args, "description", false)?;
        let priority = match args::opt_str(&args, "priority")? {
            Some(p) => TicketPriority::parse(p).ok_or_else(|| {
                ToolError::invalid_input("priority is none, low, medium, high or urgent")
            })?,
            None => TicketPriority::default(),
        };
        let auth = ctx.auth().await?;
        let requester = match args::opt_str(&args, "requester_uuid")? {
            None => auth.user_uuid,
            Some(raw) => {
                if !auth.can_handle_tickets() {
                    return Err(ToolError::not_permitted(
                        "Only the helpdesk team can open a ticket for someone else",
                    ));
                }
                Uuid::parse_str(raw)
                    .map_err(|_| ToolError::invalid_input("requester_uuid must be a uuid"))?
            }
        };
        let staff = auth.can_handle_tickets();

        let mut tc = ctx.tenant_conn().await?;
        let default_state = tc
            .run(crate::repository::workflow_states::default_state)
            .map_err(|_| ToolError::unavailable())?;
        // A ticket logged through MCP isn't a customer writing in, so it
        // sends no acknowledgement.
        let new_ticket: crate::models::NewTicket = serde_json::from_value(json!({
            "title": title,
            "workflow_state_id": default_state.id,
            "priority": priority.as_str(),
            "requester_uuid": requester,
            "acknowledge": false,
        }))
        .map_err(|_| ToolError::unavailable())?;
        let result = crate::handlers::tickets::create_ticket(
            tc,
            ctx.data::<Arc<SearchService>>()?,
            auth,
            web::Json(new_ticket),
            ctx.req().clone(),
        )
        .await;
        let ticket = handler_result_json(result).await?;
        let number = ticket["number"]
            .as_i64()
            .and_then(|n| i32::try_from(n).ok())
            .ok_or_else(ToolError::unavailable)?;

        let mut out = json!({
            "ticket_number": number,
            "title": ticket["title"],
            "priority": ticket["priority"],
        });
        // The ticket and its first comment commit separately. Once the ticket
        // exists the call reports it, so an agent that retries doesn't open a
        // second one; a description that didn't save is said so plainly.
        if let Some(text) = description {
            let saved = match access(ctx, number).await {
                Ok(access) => add_comment(ctx, access, text, staff).await,
                Err(e) => Err(e),
            };
            out["description_saved"] = json!(saved.is_ok());
            if saved.is_err() {
                out["warning"] = json!(format!(
                    "Ticket #{number} was created, but its description wasn't saved. \
                     Add it with add_internal_note; don't create the ticket again."
                ));
            }
        }
        Ok(out)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cursor_round_trips_and_a_forged_one_is_refused() {
        assert_eq!(decode_cursor(&encode_cursor(3)).unwrap(), 3);
        assert!(decode_cursor("bm9wZQ").is_err());
        assert!(decode_cursor(&encode_cursor(0)).is_err());
    }

    #[test]
    fn long_text_is_clipped_and_marked() {
        assert_eq!(clip("  short ", 10), "short");
        let long = "x".repeat(30);
        assert_eq!(clip(&long, 10), format!("{} [truncated]", "x".repeat(10)));
    }
}
