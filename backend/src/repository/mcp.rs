//! The MCP endpoint's audit trail: one tier-1 meta event per tool call.

use diesel::QueryResult;
use serde_json::json;
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::{SyncAggregate, SyncOp};
use crate::sync::{emit, groups};

/// One MCP tool call, as the audit feed shows it.
pub struct ToolCallRecord<'a> {
    pub tool: &'a str,
    pub token_uuid: Uuid,
    /// `ok`, or the error kind the agent was given.
    pub outcome: &'a str,
    pub duration_ms: u64,
    /// The ticket or page the call named, when it named one.
    pub ticket_number: Option<i32>,
    pub page_id: Option<i64>,
}

/// Record `call` as `data.mcp.tool_called` under the caller, in the pinned
/// workspace, read through the admin audit log. Holds no argument text:
/// a search query or a note body would make the audit trail a copy of the
/// content.
pub fn record_tool_call(conn: &mut DbConnection, call: &ToolCallRecord<'_>) -> QueryResult<()> {
    emit::record(
        conn,
        emit::SyncEmit {
            aggregate: SyncAggregate::Data,
            aggregate_id: "mcp".to_string(),
            op: SyncOp::Insert,
            event_type: "data.mcp.tool_called",
            data: json!({
                "tool": call.tool,
                "token_uuid": call.token_uuid,
                "outcome": call.outcome,
                "duration_ms": call.duration_ms,
                "ticket_number": call.ticket_number,
                "page_id": call.page_id,
            }),
            // In the ledger and the audit feed, but in no client's sync feed and
            // no webhook: an agent can make a call every half second.
            groups: groups::nobody(),
            causation_id: None,
        },
    )?;
    Ok(())
}
