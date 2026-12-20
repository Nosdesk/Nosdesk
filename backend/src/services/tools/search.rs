//! `search`: tickets, their comments and documentation pages, as the caller
//! would find them in the app's search.

use std::sync::Arc;

use actix_web::{web, FromRequest};
use serde_json::{json, Value};

use super::{args, handler_result_json, Tool, ToolClass, ToolCtx, ToolError, ToolFuture};
use crate::extractors::WorkspaceContext;
use crate::services::search::{SearchQuery, SearchService};

/// Hit kinds MCP returns. Assets, people and projects are left out of v1.
const KINDS: &[&str] = &["ticket", "comment", "documentation"];

pub const SEARCH: Tool = Tool {
    name: "search",
    title: "Search tickets and documentation",
    description: "Search tickets, ticket comments and documentation pages by free text. \
        Use this for \"find...\", \"is there a ticket about...\", \"where's the doc on...\". \
        A ticket number such as 432 or #432 finds that ticket. Results respect what the \
        token's user can see. Each ticket or comment hit has a ticket_number for get_ticket; \
        each documentation hit has a page_id for get_documentation.",
    class: ToolClass::Read,
    idempotent: true,
    input_schema,
    run,
};

fn input_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "query": { "type": "string", "description": "What to search for.", "maxLength": 500 },
            "kinds": {
                "type": "array",
                "items": { "type": "string", "enum": KINDS },
                "description": "Limit the search to these kinds. All three when omitted."
            },
            "limit": { "type": "integer", "minimum": 1, "maximum": 25, "default": 10 }
        },
        "required": ["query"],
        "additionalProperties": false
    })
}

fn run(ctx: &ToolCtx, args: Value) -> ToolFuture<'_> {
    Box::pin(async move {
        let query = args::str(&args, "query")?.to_string();
        let limit = args::int_in(&args, "limit", 10, 1, 25)? as usize;
        let kinds = match args.get("kinds") {
            None | Some(Value::Null) => KINDS.to_vec(),
            Some(Value::Array(items)) => {
                let mut kinds = Vec::new();
                for item in items {
                    match item.as_str().and_then(|k| KINDS.iter().find(|x| **x == k)) {
                        Some(k) => kinds.push(*k),
                        None => {
                            return Err(ToolError::invalid_input(
                                "kinds may hold ticket, comment and documentation",
                            ))
                        }
                    }
                }
                if kinds.is_empty() {
                    KINDS.to_vec()
                } else {
                    kinds
                }
            }
            Some(_) => return Err(ToolError::invalid_input("kinds must be a list")),
        };

        let req = ctx.req();
        let ws = WorkspaceContext::extract(req)
            .await
            .map_err(|_| ToolError::unavailable())?;
        let result = crate::handlers::search::search(
            web::Query(SearchQuery {
                q: query,
                limit,
                types: Some(kinds.join(",")),
                sort: None,
                author: None,
            }),
            ctx.data::<Arc<SearchService>>()?,
            ctx.data::<crate::db::Pool>()?,
            ctx.auth().await?,
            ws,
            req.clone(),
        )
        .await;
        let body = handler_result_json(result).await?;
        Ok(project(&body, &kinds))
    })
}

/// The compact shape an agent reads.
fn project(body: &Value, kinds: &[&str]) -> Value {
    let results: Vec<Value> = body["results"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter(|r| kinds.contains(&r["entity_type"].as_str().unwrap_or_default()))
        .map(|r| {
            let kind = r["entity_type"].as_str().unwrap_or_default();
            let mut hit = json!({
                "kind": kind,
                "title": r["title"],
                "snippet": r["preview"],
                "updated_at": r["updated_at"],
            });
            match kind {
                "documentation" => hit["page_id"] = r["entity_id"].clone(),
                _ => {
                    if let Some(number) = r["url"].as_str().and_then(ticket_number_in_route) {
                        hit["ticket_number"] = json!(number);
                    }
                    if r["is_internal"] == Value::Bool(true) {
                        hit["internal_note"] = json!(true);
                    }
                }
            }
            hit
        })
        .collect();
    json!({ "results": results })
}

/// `432` from `/tickets/432`; not from `/tickets/id/12`, which names an id.
fn ticket_number_in_route(url: &str) -> Option<i32> {
    url.strip_prefix("/tickets/")?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hit_carries_the_ticket_number_not_its_id() {
        assert_eq!(ticket_number_in_route("/tickets/432"), Some(432));
        assert_eq!(ticket_number_in_route("/tickets/id/12"), None);
        let body = json!({ "results": [
            { "entity_type": "comment", "title": "t", "preview": "p", "url": "/tickets/7", "is_internal": true, "entity_id": 99 },
            { "entity_type": "documentation", "title": "d", "preview": "", "url": "/docs/x", "entity_id": 5 },
            { "entity_type": "device", "title": "laptop", "preview": "", "url": "/assets/1", "entity_id": 1 }
        ]});
        let out = project(&body, KINDS);
        let results = out["results"].as_array().unwrap();
        assert_eq!(results.len(), 2, "devices are left out");
        assert_eq!(results[0]["ticket_number"], 7);
        assert_eq!(results[0]["internal_note"], true);
        assert!(results[0].get("entity_id").is_none());
        assert_eq!(results[1]["page_id"], 5);
    }
}
