//! Aggregate registry.
//!
//! Single source of truth for the schema version of each aggregate's
//! event payload. The version stamps every `sync_actions` row so
//! consumers can switch on `schema_version` when the payload shape
//! evolves. Bumping a version is a code change here plus a
//! consumer-side switch arm; no migration required.
//!
//! Stays in sync with `backend/sync-models/<name>.json` via
//! `tests/it/sync_model_registry.rs`, which fails the build if a
//! manifest's `schema_version` drifts from the registry. A future
//! `build.rs` pass will generate this file from the manifests
//! directly; until then the registry test is the SOT-drift guard.

use crate::models::SyncAggregate;

pub fn schema_version_for(aggregate: SyncAggregate) -> i16 {
    match aggregate {
        SyncAggregate::Ticket => 2,
        SyncAggregate::Project => 1,
        SyncAggregate::ProjectTicket => 1,
        SyncAggregate::WorkflowState => 1,
        SyncAggregate::Comment => 1,
        SyncAggregate::Attachment => 2,
        SyncAggregate::Assignment => 1,
        SyncAggregate::GroupMembership => 1,
        SyncAggregate::Plugin => 1,
        SyncAggregate::Cycle => 1,
        SyncAggregate::CycleTicket => 1,
        SyncAggregate::User => 2,
        SyncAggregate::Asset => 1,
        SyncAggregate::AssetMedia => 2,
        SyncAggregate::AssetLifecycleEvent => 1,
        SyncAggregate::Webhook => 1,
        SyncAggregate::Channel => 1,
        SyncAggregate::KnowledgeGap => 1,
        SyncAggregate::DocumentationPage => 1,
        SyncAggregate::DocumentationCollection => 2,
        SyncAggregate::Data => 1,
        SyncAggregate::Notification => 1,
        SyncAggregate::TicketAsset => 1,
        SyncAggregate::LinkedTicket => 1,
        SyncAggregate::TicketReference => 1,
        SyncAggregate::AssetUsage => 1,
        SyncAggregate::AssetAudit => 1,
        SyncAggregate::AssetLoan => 1,
        SyncAggregate::AssetRecord => 1,
        SyncAggregate::AssetMove => 1,
        SyncAggregate::AssetStandin => 1,
        SyncAggregate::Site => 1,
        SyncAggregate::SiteLocation => 1,
        SyncAggregate::SiteContact => 1,
        SyncAggregate::TicketPlace => 1,
        SyncAggregate::Client => 1,
    }
}
