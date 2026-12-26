//! Search API handlers

use actix_web::{web, HttpMessage, HttpRequest, HttpResponse, Responder};
use serde_json::json;
use std::sync::Arc;
use tracing::{debug, error, info, warn};

use crate::db::Pool;
use crate::errors::{self, ApiError};
use crate::extractors::AuthContext;
use crate::extractors::WorkspaceContext;
use crate::handlers::helpers;
use crate::models::Claims;
use crate::repository::search_query_log;
use crate::services::search::{EntityType, SearchQuery, SearchService};
use crate::utils::i18n;
use crate::utils::locale::request_locale;
use crate::utils::rbac::is_platform_admin;

/// The ticket a ticket, comment or attachment hit belongs to. The index
/// links each to `/tickets/{id}`.
fn hit_ticket_id(r: &crate::services::search::types::SearchResult) -> Option<i32> {
    match r.entity_type.as_str() {
        "ticket" => i32::try_from(r.entity_id).ok(),
        "comment" | "attachment" => crate::utils::ticket_link::ticket_id_in_index_route(&r.url),
        _ => None,
    }
}

/// Whether a hit is a place: a site, a location inside one, or a client.
fn is_place_hit(r: &crate::services::search::types::SearchResult) -> bool {
    matches!(r.entity_type.as_str(), "site" | "site_location" | "client")
}

/// Whether the request's credential may read places. Sessions and
/// unnarrowed tokens may; an API token narrowed to other scopes may not, so
/// an `analytics:read` token, which can search, gets no place hit.
fn reads_places(req: &HttpRequest) -> bool {
    req.extensions().get::<Claims>().is_some_and(|c| {
        crate::middleware::token_scope::claims_may_call(
            c,
            &actix_web::http::Method::GET,
            "/api/places/sites",
        )
    })
}

/// Whether a search names a place kind in `types`. Places are opt-in: a
/// search that doesn't name one (no `types`, or only other kinds, or none
/// that parse) gets no place document. Shipped apps bundle a palette that
/// sends no `types` and has no row for a place, so a place hit would take a
/// slot from their tickets and list a row they can't open.
fn asks_for_places(query: &SearchQuery) -> bool {
    query.entity_types().is_some_and(|types| {
        types.iter().any(|t| {
            matches!(
                t,
                EntityType::Site | EntityType::SiteLocation | EntityType::Client
            )
        })
    })
}

/// The reader place hits are filtered with: the caller's `PlaceReader`, when
/// the search asks for places, on a credential that may read them, and the
/// reader sees any place or client at all. `None` for anyone else (a search
/// that doesn't ask, a requester with no client, an `analytics:read`
/// token), whose query then leaves place documents out.
fn place_reader(
    req: &HttpRequest,
    auth: &AuthContext,
    query: &SearchQuery,
    pool: &web::Data<Pool>,
    workspace_id: i32,
) -> Result<Option<crate::repository::places::PlaceReader>, ApiError> {
    use crate::repository::places::{access, PlaceReader};
    if !asks_for_places(query) || !reads_places(req) {
        return Ok(None);
    }
    let reader = PlaceReader::from_auth(auth);
    if reader.sees_everything() {
        return Ok(Some(reader));
    }
    let mut conn = helpers::db_conn(pool)?;
    helpers::pin_workspace(&mut conn, workspace_id);
    let sees = access::sees_any_place(&mut conn, &reader).map_err(|e| {
        error!(error = ?e, "search place reader failed");
        ApiError::Internal("Search failed".into())
    })?;
    Ok(sees.then_some(reader))
}

/// Keep the place hits `reader` may be given, by the place rule
/// (`repository::places::search::visible`): none without a reader, and only
/// live places, since the index on this machine can hold one another machine
/// has archived. Answers how many hits were dropped.
fn filter_place_hits(
    pool: &web::Data<Pool>,
    workspace_id: i32,
    reader: Option<&crate::repository::places::PlaceReader>,
    results: &mut Vec<crate::services::search::types::SearchResult>,
) -> Result<usize, ApiError> {
    use crate::repository::places::search;

    let ids = |kind: &str| -> Vec<i32> {
        results
            .iter()
            .filter(|r| r.entity_type == kind)
            .filter_map(|r| i32::try_from(r.entity_id).ok())
            .collect()
    };
    let (site_ids, location_ids, client_ids) = (ids("site"), ids("site_location"), ids("client"));
    if site_ids.is_empty() && location_ids.is_empty() && client_ids.is_empty() {
        return Ok(0);
    }
    let visible = match reader {
        Some(reader) => {
            let mut conn = helpers::db_conn(pool)?;
            helpers::pin_workspace(&mut conn, workspace_id);
            search::visible(&mut conn, reader, &site_ids, &location_ids, &client_ids).map_err(
                |e| {
                    error!(error = ?e, "search place filter failed");
                    ApiError::Internal("Search failed".into())
                },
            )?
        }
        None => search::Visible::default(),
    };
    let before = results.len();
    results.retain(|r| {
        let id = i32::try_from(r.entity_id).ok();
        match r.entity_type.as_str() {
            "site" => id.is_some_and(|id| visible.sites.contains(&id)),
            "site_location" => id.is_some_and(|id| visible.locations.contains(&id)),
            "client" => id.is_some_and(|id| visible.clients.contains(&id)),
            _ => true,
        }
    });
    Ok(before - results.len())
}

/// The ticket a query names by number ("83" or "#83"), as a search hit, when
/// the caller can see it. Not for a search narrowed to other entity types or
/// to one author.
fn ticket_number_hit(
    pool: &web::Data<Pool>,
    auth: &AuthContext,
    workspace_id: i32,
    query: &SearchQuery,
) -> Result<Option<crate::services::search::types::SearchResult>, ApiError> {
    use crate::repository::ticket_visibility::{self, VisibilityContext};

    if query.author.is_some()
        || query
            .entity_types()
            .is_some_and(|types| !types.contains(&EntityType::Ticket))
    {
        return Ok(None);
    }
    let Ok(number) = query.q.trim().trim_start_matches('#').parse::<i32>() else {
        return Ok(None);
    };
    let mut conn = helpers::db_conn(pool)?;
    helpers::pin_workspace(&mut conn, workspace_id);
    let lookup = (|| {
        let Some(id) = crate::repository::tickets::id_for_number(&mut conn, workspace_id, number)?
        else {
            return Ok(None);
        };
        let vis = VisibilityContext::from_auth(auth);
        if !ticket_visibility::can_view_ticket(&mut conn, &vis, id)? {
            return Ok(None);
        }
        crate::repository::tickets::get_ticket_by_id(&mut conn, id).map(Some)
    })();
    let ticket = lookup.map_err(|e: diesel::result::Error| {
        error!(error = ?e, "search ticket number lookup failed");
        ApiError::Internal("Search failed".into())
    })?;
    Ok(
        ticket.map(|t| crate::services::search::types::SearchResult {
            id: format!("ticket-{}", t.id),
            entity_type: "ticket".to_string(),
            entity_id: i64::from(t.id),
            title: t.title,
            preview: String::new(),
            // Rewritten to the number with the other hits below.
            url: crate::utils::ticket_link::ticket_route_by_id(t.id),
            score: f32::MAX,
            updated_at: Some(t.updated_at.and_utc().to_rfc3339()),
            is_internal: None,
        }),
    )
}

/// Search routes, mounted inside the authenticated `/api` scope in main.rs.
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/search", web::get().to(search))
        .route("/search/rebuild", web::post().to(rebuild_index))
        .route("/search/stats", web::get().to(get_stats));
}

/// Search across all indexed entities. Places (`site`, `site_location`) are
/// opt-in: they come back only when `types` names one.
///
/// GET /api/search?q=<query>&limit=20&types=ticket,documentation
pub async fn search(
    query: web::Query<SearchQuery>,
    search_service: web::Data<Arc<SearchService>>,
    pool: web::Data<Pool>,
    auth: AuthContext,
    ws: WorkspaceContext,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    // Verify authentication
    let claims = match req.extensions().get::<Claims>() {
        Some(claims) => claims.clone(),
        None => return Err(ApiError::Unauthorized("Authentication required".into())),
    };

    debug!(
        user = %claims.sub,
        query = %query.q,
        limit = query.limit,
        types = ?query.types,
        "Search request"
    );

    // Validate query
    let query_str = query.q.trim();
    if query_str.is_empty() {
        return Err(ApiError::BadRequest("Search query cannot be empty".into()));
    }

    if query_str.len() > 500 {
        return Err(ApiError::BadRequest(
            "Search query too long (max 500 characters)".into(),
        ));
    }

    let query = query.into_inner();
    // Log only when documentation was in scope. Ticket-only or
    // device-only searches don't carry KB-demand signal. Every request is
    // logged with who ran it; the failed-search detector reads a person's
    // search-as-you-type requests as one search (see search_query_log).
    let log_doc_search = match query.entity_types() {
        Some(types) => types.iter().any(|t| matches!(t, EntityType::Documentation)),
        None => true, // unscoped search includes docs
    };
    let logged_query = query.q.clone();

    // Internal-note hits are gated by role. Admin and Technician
    // need them for triage / search-as-you-think workflows; end-
    // users must never see them via full-text search. Unknown /
    // future roles default to staff-equivalent here because the
    // migration adds them to the privileged tier; revisit if
    // non-staff roles expand.
    let is_end_user = !auth.can_handle_tickets();
    let include_internal = !is_end_user;

    // Place documents are searched only when the search asks for them and
    // the caller can be given one; otherwise they are left out of the query,
    // so they take none of the result slots.
    let place_reader = place_reader(&req, &auth, &query, &pool, ws.workspace_id)?;
    let exclude: &[EntityType] = match place_reader {
        Some(_) => &[],
        None => &[
            EntityType::Site,
            EntityType::SiteLocation,
            EntityType::Client,
        ],
    };

    match search_service.search_excluding(&query, include_internal, ws.workspace_id as i64, exclude)
    {
        Ok(mut response) => {
            // A ticket's number finds the ticket. The index holds titles and
            // text, not numbers, and "#83" is how people name one.
            if let Some(hit) = ticket_number_hit(&pool, &auth, ws.workspace_id, &query)? {
                let already = response
                    .results
                    .iter()
                    .position(|r| r.entity_type == "ticket" && r.entity_id == hit.entity_id);
                match already {
                    Some(i) => {
                        response.results.remove(i);
                    }
                    None => response.total += 1,
                }
                response.results.insert(0, hit);
            }

            // Places (a site, a location inside one, a client) reach every
            // caller, staff included, only through the place rule, only when
            // asked for and only on a credential that may read places. The
            // total counts only what is left. A requester finds only their
            // own client's.
            let dropped = filter_place_hits(
                &pool,
                ws.workspace_id,
                place_reader.as_ref(),
                &mut response.results,
            )?;
            response.total = response.total.saturating_sub(dropped);

            // AUD-011: end-users must not learn about tickets they
            // can't read via search. Staff bypass this filter (their
            // visibility predicate matches every ticket). Comment
            // hits are filtered by the parent ticket id parsed out
            // of the result URL (`/tickets/{id}`).
            if is_end_user {
                use crate::repository::ticket_visibility::{self, VisibilityContext};

                // Assets, people and projects are staff views. The total
                // counts only what is left, so it tells nothing of them (an
                // asset's document holds its records' references). Places
                // passed the place rule above.
                response.results.retain(|r| {
                    is_place_hit(r)
                        || matches!(
                            r.entity_type.as_str(),
                            "ticket" | "comment" | "attachment" | "documentation"
                        )
                });
                response.total = response.results.len();

                let vis_opt = Some(VisibilityContext::from_auth(&auth));
                let candidate_ids: Vec<i32> =
                    response.results.iter().filter_map(hit_ticket_id).collect();

                if let (Some(vis), false) = (vis_opt, candidate_ids.is_empty()) {
                    let mut conn = helpers::db_conn(&pool)?;
                    // Pin the request's workspace: the visibility query
                    // runs under RLS, and an unpinned connection (the
                    // pool scrubs the GUC on checkout) resolves ZERO
                    // tickets — which silently dropped every ticket and
                    // comment hit for end-users.
                    helpers::pin_workspace(&mut conn, ws.workspace_id);
                    match ticket_visibility::visible_ticket_ids(&mut conn, &vis, &candidate_ids) {
                        Ok(visible) => {
                            response.results.retain(|r| match r.entity_type.as_str() {
                                "ticket" | "comment" | "attachment" => {
                                    hit_ticket_id(r).is_some_and(|id| visible.contains(&id))
                                }
                                // Documentation is filtered below for everyone.
                                "documentation" => true,
                                // Places passed the place rule above.
                                "site" | "site_location" | "client" => true,
                                // Assets, people and projects are staff views.
                                _ => false,
                            });
                            response.total = response.results.len();
                        }
                        Err(e) => {
                            error!(error = ?e, "search visibility filter failed");
                            return Err(ApiError::Internal("Search failed".into()));
                        }
                    }
                }
            }

            // Documentation hits follow page access (group, user and collection
            // visibility), as opening the page does. Workspace admins open every
            // page, but not one in Trash or deleted: the index on this machine
            // can still hold a page another machine took out of its own.
            let doc_ids: Vec<i32> = response
                .results
                .iter()
                .filter(|r| r.entity_type == "documentation")
                .filter_map(|r| i32::try_from(r.entity_id).ok())
                .collect();
            if !doc_ids.is_empty() {
                let mut conn = helpers::db_conn(&pool)?;
                helpers::pin_workspace(&mut conn, ws.workspace_id);
                let allowed = if auth.is_workspace_admin() {
                    crate::repository::documentation::live_page_ids(&mut conn, &doc_ids)
                } else {
                    let audience = crate::repository::PageAudience::from_auth(&auth);
                    audience.hidden_pages(&mut conn, &doc_ids).map(|hidden| {
                        doc_ids
                            .iter()
                            .copied()
                            .filter(|id| !hidden.contains(id))
                            .collect::<std::collections::HashSet<i32>>()
                    })
                };
                let allowed = match allowed {
                    Ok(allowed) => allowed,
                    Err(e) => {
                        error!(error = ?e, "search documentation filter failed");
                        return Err(ApiError::Internal("Search failed".into()));
                    }
                };
                let before = response.results.len();
                response.results.retain(|r| {
                    r.entity_type != "documentation"
                        || i32::try_from(r.entity_id).is_ok_and(|id| allowed.contains(&id))
                });
                if auth.is_workspace_admin() {
                    let dropped = before - response.results.len();
                    response.total = response.total.saturating_sub(dropped);
                }
            }
            // The index's total counts documentation hits past this page too,
            // including pages the caller can't open; count only what they get.
            if log_doc_search && !auth.is_workspace_admin() {
                response.total = response.results.len();
            }

            // The index links a hit to its ticket by id; people know the
            // ticket by its number, so the link carries that.
            let hit_tickets: Vec<i32> = response.results.iter().filter_map(hit_ticket_id).collect();
            if !hit_tickets.is_empty() {
                let mut conn = helpers::db_conn(&pool)?;
                helpers::pin_workspace(&mut conn, ws.workspace_id);
                let numbers = crate::repository::tickets::numbers_of(
                    &mut conn,
                    ws.workspace_id,
                    &hit_tickets,
                )
                .map_err(|e| {
                    error!(error = ?e, "search ticket numbers failed");
                    ApiError::Internal("Search failed".into())
                })?;
                // A ticket the lookup misses (deleted, still indexed) links
                // by id, through the route that looks its number up.
                for r in &mut response.results {
                    if let Some(id) = hit_ticket_id(r) {
                        r.url = crate::utils::ticket_link::ticket_route_for(
                            id,
                            numbers.get(&id).copied(),
                        );
                    }
                }
            }

            debug!(
                query = %response.query,
                results = response.results.len(),
                total = response.total,
                took_ms = response.took_ms,
                "Search completed"
            );

            if log_doc_search {
                let doc_hits = response
                    .results
                    .iter()
                    .filter(|r| r.entity_type == "documentation")
                    .count() as i32;
                let pool = pool.clone();
                let workspace_id = ws.workspace_id;
                let searcher = auth.user_uuid;
                // Off the response path: a slow log write must not
                // delay the search response. Errors are logged but
                // don't propagate.
                actix_web::rt::spawn(async move {
                    let mut conn = match pool.get() {
                        Ok(c) => c,
                        Err(e) => {
                            warn!(error = ?e, "Search log: db pool acquire failed");
                            return;
                        }
                    };
                    // The spawn has no RequestContext so no ambient
                    // workspace pin. search_query_log is RLS-enabled
                    // (Phase 3c.2 sync/audit/system migration) and its
                    // workspace_id column defaults from the GUC, so the
                    // actor must carry the request's workspace — without
                    // it every write dies on the NOT NULL default.
                    // Elevate to nosdesk_admin for the write itself.
                    let bypass_actor =
                        crate::sync::actor::ActorContext::system("background:search_query_log")
                            .with_workspace(workspace_id);
                    // elevated-in-workspace: a spawned task writes the request workspace's search
                    // log row; the actor pins that workspace.
                    let result = crate::sync::session::with_actor_bypass_context(
                        &mut conn,
                        &bypass_actor,
                        |conn| {
                            search_query_log::log_query(
                                conn,
                                Some(searcher),
                                &logged_query,
                                doc_hits,
                            )
                        },
                    );
                    if let Err(e) = result {
                        warn!(error = ?e, "Search log write failed");
                    }
                });
            }

            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            error!(error = ?e, "Search failed");
            Ok(errors::internal_with_code(
                i18n::tr(&request_locale(&req), "backend-error-search-failed"),
                "backend-error-search-failed",
            ))
        }
    }
}

/// Which part of the index a rebuild covers.
#[derive(Debug, serde::Deserialize)]
pub struct RebuildScope {
    /// Rebuild only this workspace's documents, leaving the others alone.
    pub workspace_id: Option<i32>,
}

/// Rebuild the search index (admin only)
///
/// POST /api/search/rebuild, or `?workspace_id=N` for one workspace.
pub async fn rebuild_index(
    pool: web::Data<crate::db::Pool>,
    search_service: web::Data<Arc<SearchService>>,
    scope: web::Query<RebuildScope>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    // Verify authentication and admin role
    let claims = match req.extensions().get::<Claims>() {
        Some(claims) => claims.clone(),
        None => return Err(ApiError::Unauthorized("Authentication required".into())),
    };

    if !is_platform_admin(&claims) {
        warn!(user = %claims.sub, "Non-admin user attempted to rebuild search index");
        return Err(ApiError::Forbidden("Admin access required".into()));
    }

    if let Some(workspace_id) = scope.workspace_id {
        return rebuild_workspace(search_service.get_ref().clone(), workspace_id, &req).await;
    }

    // Check if already rebuilding
    if search_service.is_rebuilding() {
        return Err(ApiError::Conflict(
            "Index rebuild already in progress".into(),
        ));
    }

    info!(user = %claims.sub, "Starting search index rebuild");

    // The index holds every workspace on this machine, and the content tables
    // are row-secured, so the rebuild reads elevated, as the startup build does.
    // cross-tenant: a full reindex spans every tenant (platform admin only).
    let rebuilt = crate::sync::session::background_run(&pool, "platform:search_rebuild", |conn| {
        search_service
            .rebuild_index(conn)
            .map_err(|e| diesel::result::Error::QueryBuilderError(e.to_string().into()))
    });
    match rebuilt {
        Ok(stats) => {
            info!(
                tickets = stats.tickets,
                comments = stats.comments,
                documentation = stats.documentation,
                attachments = stats.attachments,
                devices = stats.devices,
                users = stats.users,
                projects = stats.projects,
                indexed_sites = stats.sites,
                indexed_site_locations = stats.site_locations,
                total = stats.total(),
                "Search index rebuilt"
            );

            // Commit the changes
            if let Err(e) = search_service.commit() {
                warn!(error = ?e, "Failed to commit index changes");
            }

            Ok(HttpResponse::Ok().json(json!({
                "success": true,
                "message": "Index rebuilt successfully",
                "stats": {
                    "tickets": stats.tickets,
                    "comments": stats.comments,
                    "documentation": stats.documentation,
                    "attachments": stats.attachments,
                    "devices": stats.devices,
                    "users": stats.users,
                    "projects": stats.projects,
                    "sites": stats.sites,
                    "site_locations": stats.site_locations,
                    "total": stats.total()
                }
            })))
        }
        Err(e) => {
            error!(error = ?e, "Index rebuild failed");
            Ok(errors::internal_with_code(
                i18n::tr(&request_locale(&req), "backend-error-search-rebuild-failed"),
                "backend-error-search-rebuild-failed",
            ))
        }
    }
}

/// Rebuild one workspace's documents (`SearchService::reindex_workspace`).
/// Answers when the pass has committed, or 202 when a reindex of the
/// workspace was already pending or running and covers this request.
async fn rebuild_workspace(
    search_service: Arc<SearchService>,
    workspace_id: i32,
    req: &HttpRequest,
) -> Result<HttpResponse, ApiError> {
    use crate::services::search::indexing_tasks::{spawn_reindex_workspace, WorkspaceReindex};

    let handle = match spawn_reindex_workspace(search_service, workspace_id) {
        WorkspaceReindex::Started(handle) => handle,
        WorkspaceReindex::Joined => {
            return Ok(HttpResponse::Accepted().json(json!({
                "success": true,
                "message": "A reindex of this workspace is already under way",
                "workspace_id": workspace_id,
            })))
        }
    };
    match handle.await {
        Ok(Ok(stats)) => {
            let indexed = &stats.indexed;
            Ok(HttpResponse::Ok().json(json!({
                "success": true,
                "message": "Workspace reindexed",
                "workspace_id": workspace_id,
                "stats": {
                    "tickets": indexed.tickets,
                    "comments": indexed.comments,
                    "documentation": indexed.documentation,
                    "attachments": indexed.attachments,
                    "devices": indexed.devices,
                    "users": indexed.users,
                    "projects": indexed.projects,
                    "sites": indexed.sites,
                    "site_locations": indexed.site_locations,
                    "total": indexed.total(),
                    "removed": stats.removed,
                }
            })))
        }
        Ok(Err(e)) => {
            error!(workspace_id, error = ?e, "Workspace reindex failed");
            Ok(errors::internal_with_code(
                i18n::tr(&request_locale(req), "backend-error-search-rebuild-failed"),
                "backend-error-search-rebuild-failed",
            ))
        }
        Err(e) => {
            error!(workspace_id, error = ?e, "Workspace reindex task failed");
            Ok(errors::internal_with_code(
                i18n::tr(&request_locale(req), "backend-error-search-rebuild-failed"),
                "backend-error-search-rebuild-failed",
            ))
        }
    }
}

/// Get search index statistics (admin only)
///
/// GET /api/search/stats
pub async fn get_stats(
    search_service: web::Data<Arc<SearchService>>,
    req: HttpRequest,
) -> impl Responder {
    // Verify authentication and admin role
    let claims = match req.extensions().get::<Claims>() {
        Some(claims) => claims.clone(),
        None => return errors::unauthorized("Authentication required"),
    };

    if !is_platform_admin(&claims) {
        return errors::forbidden("Admin access required");
    }

    match search_service.get_stats() {
        Ok(stats) => HttpResponse::Ok().json(stats),
        Err(e) => {
            error!(error = ?e, "Failed to get index stats");
            errors::internal("Failed to get index statistics")
        }
    }
}
