//! Sync engine HTTP protocol.
//!
//! Three endpoints power the local-first client runtime:
//!
//! - `GET  /api/sync/bootstrap` — initial NDJSON snapshot of every
//!   aggregate the caller's allowed groups grant access to.
//! - `POST /api/sync/push` — applies an array of optimistic
//!   transactions and returns per-tx outcomes.
//! - `GET  /api/sync/delta` — incremental fetch from a `sync_id`
//!   cursor, used both for warm-start catch-up and SSE-disconnect
//!   recovery.
//!
//! The matching SSE topic (`sync` event type on the existing
//! `/api/events` stream) carries the same shape as `delta` but
//! pushed instead of pulled. See `services::sync_outbox` for the
//! post-commit broadcaster.

pub mod bootstrap;
pub mod delta;
pub mod push;
pub mod schema;

/// Workspace capability flags surfaced to the client (feature chrome gates,
/// e.g. hide all SLA UI until a policy exists). Sent in the bootstrap
/// `__meta__` header and on every delta response, so a client that skips the
/// snapshot on a warm launch (delta catch-up) still converges on the current
/// flags, and a flag flipped by an admin reaches running clients within one
/// poll interval rather than at their next full bootstrap.
#[derive(Debug, serde::Serialize)]
pub struct CapabilityFlags {
    /// SLA runs here and has a policy to time tickets by. Derived from the
    /// workspace's shape, so a client that predates `features` still hides
    /// SLA chrome when an admin turns SLA off.
    pub sla_enabled: bool,
    /// Some request type needs approval (show approval chrome).
    pub approvals_enabled: bool,
    /// Requests waiting for approval are held out of the working queues.
    pub approvals_held: bool,
    /// The viewer sees the workspace's assets: staff always, a requester
    /// unless the workspace shows requesters none (or their client's, and
    /// they are in none). A client that sees this change re-reads its
    /// snapshot, which drops or brings back the assets.
    pub assets_visible: bool,
    /// Which assets the viewer gets, as one word: `all`, `none`, or
    /// `client:` and the ids of the clients whose assets they get
    /// (`AssetSight::scope`). A client that sees it change re-reads its
    /// snapshot, so a switch between `all` and `client`, or a requester
    /// moved to another client, drops the assets they no longer get.
    pub assets_scope: String,
    /// The rule `assets_visible` and `assets_scope` come from, for the
    /// bootstrap's asset rows.
    #[serde(skip)]
    pub asset_sight: crate::repository::assets::AssetSight,
    /// The workspace's shape: every switchable feature and its state
    /// (`repository::workspace_features::resolve`).
    pub features: crate::models::FeatureMap,
    /// The viewer sees a live site: the Sites tree, site pages and sites in
    /// pickers appear. Asked of the viewer's `PlaceReader`, so it never
    /// counts a place the viewer doesn't receive.
    pub has_sites: bool,
    /// The viewer sees a live location inside a live site: "Where at ..."
    /// in pickers and the Inside tree appear.
    pub has_site_locations: bool,
    /// The viewer sees a ticket's place: the Jobs segment and place counts
    /// appear.
    pub has_ticket_places: bool,
    /// The viewer sees a live client: client labels and the client level of
    /// the tree appear. A requester sees their own.
    pub has_clients: bool,
    /// The viewer sees a stand-in, live or ended: the Stand-ins chip on
    /// timelines appears.
    pub has_standins: bool,
}

pub fn capability_flags(
    conn: &mut crate::db::DbConnection,
    viewer: &crate::sync::visibility::SyncViewer,
) -> CapabilityFlags {
    use diesel::dsl::count_star;
    use diesel::prelude::*;
    // The pinned workspace's shape. A failed read is the defaults with SLA
    // off, as the engine reads it (`sla_running` errs to off), so the chrome
    // never shows SLA the engine isn't running.
    let features = crate::sync::session::current_workspace_id(conn)
        .ok()
        .flatten()
        .and_then(|ws| crate::repository::workspace_features::resolve(conn, ws).ok())
        .unwrap_or_else(|| {
            crate::models::FeatureMap::from_rows([(
                crate::models::Feature::Sla.key(),
                crate::models::FeatureState::Off.as_str(),
            )])
        });
    // A count (rather than "any non-archived") is fine for v1: a workspace
    // either has SLA policies or it doesn't.
    let n: i64 = crate::schema::sla_policies::table
        .select(count_star())
        .first(conn)
        .unwrap_or(0);
    let approvals_enabled: bool = diesel::select(diesel::dsl::exists(
        crate::schema::ticket_categories::table
            .filter(crate::schema::ticket_categories::approval_required.eq(true)),
    ))
    .get_result(conn)
    .unwrap_or(false);
    // The server's one definition, so the client holds back what routing,
    // rules, the SLA counts and the triage page hold back.
    let approvals_held =
        crate::repository::ticket_approvals::holds_waiting_requests(conn).unwrap_or(false);
    // Which assets the viewer gets (`repository::assets::asset_sight`). A
    // failed read shows a requester none.
    let asset_sight = crate::repository::assets::asset_sight(conn, &viewer.places())
        .unwrap_or_else(|_| crate::repository::assets::AssetSight::none());
    let assets_visible = !asset_sight.sees_none();
    // Levels of the places tree appear from data the viewer receives. A
    // failed read shows none.
    let places = viewer.places();
    let has_sites = crate::repository::places::sites::has_sites(conn, &places).unwrap_or(false);
    let has_site_locations = has_sites
        && crate::repository::places::sites::has_site_locations(conn, &places).unwrap_or(false);
    let has_ticket_places =
        crate::repository::places::ticket_places::has_ticket_places(conn, &places).unwrap_or(false);
    let has_clients =
        crate::repository::places::clients::has_clients(conn, &places).unwrap_or(false);
    let has_standins =
        crate::repository::asset_standins::has_standins(conn, &places).unwrap_or(false);
    CapabilityFlags {
        sla_enabled: features.is_running(crate::models::Feature::Sla) && n > 0,
        approvals_enabled,
        approvals_held,
        assets_visible,
        assets_scope: asset_sight.scope(),
        asset_sight,
        features,
        has_sites,
        has_site_locations,
        has_ticket_places,
        has_clients,
        has_standins,
    }
}

/// `SYNC_SNAPSHOT_MAX_AGE_SECS` when unset: a day.
const DEFAULT_SNAPSHOT_MAX_AGE_SECS: u64 = 86_400;

/// How old a client's snapshot of a group may grow, in seconds, before the
/// client takes a fresh snapshot instead of catching up by delta. A fresh
/// snapshot drops whatever the client holds that the group no longer has, so
/// this bounds how long a missed removal can linger. `0` turns it off.
///
/// Set by `SYNC_SNAPSHOT_MAX_AGE_SECS` (default a day) and sent in the
/// bootstrap `__meta__` and on every delta, so the server owns the number.
/// The client times the age on its own clock from when it took the snapshot,
/// so clock skew between the two doesn't matter.
pub fn snapshot_max_age_secs() -> u64 {
    static SECS: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *SECS.get_or_init(|| {
        parse_snapshot_max_age(std::env::var("SYNC_SNAPSHOT_MAX_AGE_SECS").ok().as_deref())
    })
}

/// `SYNC_SNAPSHOT_MAX_AGE_SECS` as seconds. Unset or blank is the default; a
/// value that isn't a whole number of seconds is ignored with a warning,
/// rather than read as `0`, which would turn the fresh snapshots off.
fn parse_snapshot_max_age(raw: Option<&str>) -> u64 {
    let Some(raw) = raw.map(str::trim).filter(|r| !r.is_empty()) else {
        return DEFAULT_SNAPSHOT_MAX_AGE_SECS;
    };
    raw.parse::<u64>().unwrap_or_else(|_| {
        tracing::warn!(
            "sync: SYNC_SNAPSHOT_MAX_AGE_SECS isn't a whole number of seconds; using {DEFAULT_SNAPSHOT_MAX_AGE_SECS}"
        );
        DEFAULT_SNAPSHOT_MAX_AGE_SECS
    })
}

/// Sync-engine routes, mounted inside the authenticated `/api` scope in main.rs.
pub fn config(cfg: &mut actix_web::web::ServiceConfig) {
    use actix_web::web;
    cfg.route("/sync/bootstrap", web::get().to(bootstrap::bootstrap))
        .route("/sync/delta", web::get().to(delta::delta))
        .route("/sync/push", web::post().to(push::push))
        .route("/sync/schema", web::get().to(schema::schema));
}

#[cfg(test)]
mod tests;
