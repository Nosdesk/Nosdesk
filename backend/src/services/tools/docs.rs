//! `get_documentation`: one documentation page, as the caller may open it.

use serde_json::{json, Value};

use super::{args, handler_json, Tool, ToolClass, ToolCtx, ToolError, ToolFuture};
use crate::handlers::documentation::PageKey;

/// Characters of page text returned.
const CONTENT_CHARS: usize = 20_000;

pub const GET_DOCUMENTATION: Tool = Tool {
    name: "get_documentation",
    title: "Read a documentation page",
    description: "Read a documentation page by its page_id (from search) or its slug. Returns \
        the title, the text and when it was last edited. Pages the token's user can't open \
        are not found.",
    class: ToolClass::Read,
    idempotent: true,
    input_schema,
    run,
};

fn input_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "page_id": { "type": "integer", "description": "page_id from a search hit." },
            "slug": { "type": "string", "description": "The page's slug, from its address." }
        },
        "additionalProperties": false
    })
}

fn run(ctx: &ToolCtx, args: Value) -> ToolFuture<'_> {
    Box::pin(async move {
        let key = match (args.get("page_id"), args::opt_str(&args, "slug")?) {
            (Some(Value::Number(n)), None) => PageKey::Id(
                n.as_i64()
                    .and_then(|n| i32::try_from(n).ok())
                    .ok_or_else(|| ToolError::invalid_input("page_id must be a page id"))?,
            ),
            (None | Some(Value::Null), Some(slug)) => PageKey::Slug(slug.to_string()),
            (None | Some(Value::Null), None) => {
                return Err(ToolError::invalid_input("Give page_id or slug"))
            }
            (Some(Value::Number(_)), Some(_)) => {
                return Err(ToolError::invalid_input("Give page_id or slug, not both"))
            }
            (Some(_), _) => return Err(ToolError::invalid_input("page_id must be a page id")),
        };
        let auth = ctx.auth().await?;
        let tc = ctx.tenant_conn().await?;
        let page = handler_json(
            ctx.req(),
            crate::handlers::documentation::page_response(tc, &auth, key, false),
        )
        .await?;
        let content = page["content"].as_str().unwrap_or_default().trim();
        let mut text: String = content.chars().take(CONTENT_CHARS).collect();
        if content.chars().count() > CONTENT_CHARS {
            text.push_str(" [truncated]");
        }
        Ok(json!({
            "page_id": page["id"],
            "slug": page["slug"],
            "title": page["title"],
            "content": text,
            "updated_at": page["updated_at"],
            "last_edited_by": page["last_edited_by"]["name"],
        }))
    })
}
