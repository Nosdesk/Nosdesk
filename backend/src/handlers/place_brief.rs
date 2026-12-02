//! A place's brief and timeline over REST (location 1.2, P8).
//!
//! - `GET /api/places/sites/{id}/brief` and
//!   `GET /api/places/locations/{id}/brief`: a place brief
//!   (`repository::place_brief`).
//! - `GET /api/tickets/{id}/place/brief`: the brief of a ticket's place,
//!   asked through the job; a ticket with no place answers with the
//!   `no_place` gap.
//! - `GET /api/places/sites/{id}/timeline` and
//!   `GET /api/places/locations/{id}/timeline`: a page of the place's
//!   timeline, newest first, with the asset timeline's envelope and cursor.
//!   Query parameters:
//!   - `sources`: a comma-separated subset of `move`, `record`, `ticket`,
//!     `marker`, `edit`, `standin`; all when absent;
//!   - `from`, `to`: entries on or after, on or before these days;
//!   - `before`: the `next_cursor` of the page before;
//!   - `limit`: 1 to 200, 100 by default.
//!
//! Staff only: anyone else is answered exactly as for a place that doesn't
//! exist, and the ticket's brief as for a ticket with no place. They are
//! Places routes (`middleware::token_scope`); a token narrowed to Places
//! reads tickets by id alone unless it may read tickets, assets by id alone
//! unless it may read assets, and edits (`edit`, from the audit log) only
//! when it may read the audit log, as the asset timeline does.

use std::collections::{HashMap, HashSet};

use actix_web::http::Method;
use actix_web::{web, HttpMessage, HttpRequest, HttpResponse};
use chrono::NaiveDate;
use serde::Deserialize;
use serde_json::{json, Value};
use tracing::error;

use crate::errors;
use crate::extractors::{AuthContext, TenantConn, TicketAccess};
use crate::handlers::asset_timeline::{check_window, move_json, reads_audit, reads_tickets};
use crate::handlers::places::{place_error, Location};
use crate::middleware::token_scope::claims_may_call;
use crate::models::Claims;
use crate::repository::asset_timeline::{AssetRef, EntryKey};
use crate::repository::place_brief::{self, Built, Gap, Where};
use crate::repository::place_timeline::{
    self, Entry, EntryData, Scope, Source, TimelineFilter, Viewer,
};
use crate::repository::places::{PlaceError, PlaceReader};
use crate::repository::ticket_visibility::VisibilityContext;
use crate::services::location::country_code;

const PAGE_DEFAULT: i64 = 100;
const PAGE_MAX: i64 = 200;

/// The routes under `/api/places`, registered by `handlers::places::config`.
pub fn config_places(cfg: &mut web::ServiceConfig) {
    cfg.route("/places/sites/{id:\\d+}/brief", web::get().to(site_brief))
        .route(
            "/places/sites/{id:\\d+}/timeline",
            web::get().to(site_timeline),
        )
        .route(
            "/places/locations/{id:\\d+}/brief",
            web::get().to(location_brief),
        )
        .route(
            "/places/locations/{id:\\d+}/timeline",
            web::get().to(location_timeline),
        );
}

/// The route under a ticket, registered by `handlers::ticket_places::config`.
pub fn config_ticket(cfg: &mut web::ServiceConfig) {
    cfg.route("/tickets/{id}/place/brief", web::get().to(ticket_brief));
}

/// Who reads, as the request carries them: their places and tickets, and
/// whether they read the audit log.
fn viewer(auth: &AuthContext, req: &HttpRequest) -> Viewer {
    Viewer {
        places: PlaceReader::from_auth(auth),
        tickets: VisibilityContext::from_auth(auth),
        edits: reads_audit(req),
    }
}

/// What the request's credential may read beyond places.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Credential {
    /// Tickets' numbers, titles, states and dates; else their ids alone.
    pub tickets: bool,
    /// Assets' names and records; else their ids alone.
    pub assets: bool,
}

impl Credential {
    fn of(req: &HttpRequest) -> Self {
        Self {
            tickets: reads_tickets(req),
            assets: req
                .extensions()
                .get::<Claims>()
                .is_some_and(|c| claims_may_call(c, &Method::GET, "/api/assets")),
        }
    }
}

fn asset_json(id: i32, asset: Option<&AssetRef>, credential: Credential) -> Value {
    match asset {
        Some(a) if credential.assets => json!({
            "id": id,
            "name": a.name,
            "asset_tag": a.asset_tag,
        }),
        _ => json!({ "id": id }),
    }
}

/// Timeline entries as the request's credential may read them: the envelope
/// of the asset timeline (`key`, `source`, `kind`, `day`, `at`,
/// `recorded_at`, `recorded_by`, `actor_uuid`, `asset_id`, `data`).
pub(crate) fn project(
    conn: &mut crate::db::DbConnection,
    entries: Vec<Entry>,
    credential: Credential,
) -> diesel::QueryResult<Vec<Value>> {
    let records: Vec<crate::models::AssetRecord> = entries
        .iter()
        .filter_map(|e| match &e.data {
            EntryData::Record { record, .. } if credential.assets => Some(record.clone()),
            _ => None,
        })
        .collect();
    let record_json: HashMap<i64, Value> = if records.is_empty() {
        HashMap::new()
    } else {
        crate::handlers::asset_records::records_json(conn, &records)?
            .into_iter()
            .filter_map(|v| v["id"].as_i64().map(|id| (id, v)))
            .collect()
    };
    let mut out = Vec::with_capacity(entries.len());
    for entry in entries {
        let k = entry.key;
        let source = entry.data.source();
        let (key, kind, asset_id, actor, recorded_by, timed, data) = match entry.data {
            EntryData::Move {
                mv,
                direction,
                asset,
            } => {
                let mut data = move_json(&mv);
                data["asset"] = asset_json(mv.asset_id, asset.as_ref(), credential);
                (
                    format!("move:{}", mv.id),
                    Some(direction.as_str()),
                    Some(mv.asset_id),
                    mv.recorded_by,
                    mv.recorded_by,
                    true,
                    data,
                )
            }
            EntryData::Record { record, asset } => {
                let mut data = if credential.assets {
                    record_json
                        .get(&i64::from(record.id))
                        .cloned()
                        .unwrap_or(Value::Null)
                } else {
                    json!({ "id": record.id, "asset_id": record.asset_id })
                };
                if let Value::Object(map) = &mut data {
                    map.insert(
                        "asset".into(),
                        asset_json(record.asset_id, asset.as_ref(), credential),
                    );
                }
                (
                    format!("record:{}", record.id),
                    None,
                    Some(record.asset_id),
                    record.performed_by_uuid,
                    record.recorded_by,
                    true,
                    data,
                )
            }
            EntryData::Ticket(t) => {
                let place = json!({
                    "site_id": t.link.as_ref().and_then(|l| l.site_id),
                    "location_id": t.link.as_ref().and_then(|l| l.location_id),
                    "label": t.link.as_ref().and_then(|l| l.label.clone()),
                });
                let data = if credential.tickets {
                    json!({
                        "id": t.id,
                        "number": t.number,
                        "title": t.title,
                        "state": t.state.map(|s| json!({
                            "id": s.id,
                            "name": s.name,
                            "category": s.category,
                        })),
                        "created_at": t.created_at,
                        "closed_at": t.closed_at,
                        "place": place,
                    })
                } else {
                    json!({ "id": t.id, "place": place })
                };
                (
                    format!("ticket:{}", t.id),
                    None,
                    None,
                    None,
                    None,
                    // The day orders the entry; the times are the ticket's.
                    credential.tickets,
                    data,
                )
            }
            EntryData::Marker { location_id, name } => (
                match location_id {
                    Some(id) => format!("marker:location:{id}"),
                    None => "marker:site".to_string(),
                },
                Some("added"),
                None,
                None,
                None,
                true,
                json!({ "location_id": location_id, "name": name }),
            ),
            EntryData::Standin {
                span,
                ended,
                original,
                standin,
            } => {
                let actor = if ended {
                    span.ended_by
                } else {
                    span.started_by
                };
                (
                    format!(
                        "standin:{}:{}",
                        span.id,
                        if ended { "ended" } else { "started" }
                    ),
                    Some(if ended { "ended" } else { "started" }),
                    Some(span.original_asset_id),
                    actor,
                    actor,
                    true,
                    crate::handlers::asset_standins::entry_data(
                        &span,
                        original.as_ref(),
                        standin.as_ref(),
                        None,
                        credential.assets,
                    ),
                )
            }
            EntryData::Edit(edit) => (
                format!("edit:{}", k.id),
                None,
                None,
                edit.actor_uuid,
                edit.actor_uuid,
                true,
                json!({ "location_id": edit.location_id, "changes": edit.changes }),
            ),
        };
        let mut row = json!({
            "key": key,
            "source": source.as_str(),
            "asset_id": asset_id,
            "day": k.day,
            "at": k.at.filter(|_| timed),
            "recorded_at": timed.then_some(k.recorded_at),
            "recorded_by": recorded_by,
            "actor_uuid": actor,
            "data": data,
        });
        if let (Some(kind), Value::Object(map)) = (kind, &mut row) {
            map.insert("kind".into(), json!(kind));
        }
        out.push(row);
    }
    Ok(out)
}

/// The sources a comma-separated list names; all when absent or blank.
fn parse_sources(raw: Option<&str>) -> Result<HashSet<Source>, String> {
    let Some(raw) = raw.map(str::trim).filter(|r| !r.is_empty()) else {
        return Ok(Source::ALL.into_iter().collect());
    };
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| Source::parse(s).ok_or_else(|| format!("unknown timeline source '{s}'")))
        .collect()
}

#[derive(Debug, Deserialize)]
pub struct TimelineQuery {
    pub sources: Option<String>,
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    pub before: Option<String>,
    pub limit: Option<i64>,
}

/// Why a timeline request failed.
enum Refusal {
    BadRequest(String),
    Place(PlaceError),
}

impl From<diesel::result::Error> for Refusal {
    fn from(e: diesel::result::Error) -> Self {
        Refusal::Place(PlaceError::Db(e))
    }
}

impl From<PlaceError> for Refusal {
    fn from(e: PlaceError) -> Self {
        Refusal::Place(e)
    }
}

async fn timeline(
    mut tc: TenantConn,
    auth: AuthContext,
    req: HttpRequest,
    scope: Scope,
    query: TimelineQuery,
) -> HttpResponse {
    let viewer = viewer(&auth, &req);
    // Staff only: anyone else reads the place as missing.
    if !viewer.staff() {
        return place_error(PlaceError::NotFound);
    }
    let credential = Credential::of(&req);
    let result = tc.run_result(|conn| {
        let sources = parse_sources(query.sources.as_deref()).map_err(Refusal::BadRequest)?;
        let after = match query.before.as_deref().filter(|c| !c.is_empty()) {
            Some(raw) => Some(EntryKey::decode(raw).ok_or_else(|| {
                Refusal::BadRequest("before isn't a cursor this timeline gave".into())
            })?),
            None => None,
        };
        check_window(query.from, query.to).map_err(Refusal::BadRequest)?;
        let limit = query.limit.unwrap_or(PAGE_DEFAULT).clamp(1, PAGE_MAX);
        let filter = TimelineFilter {
            sources,
            from: query.from,
            to: query.to,
        };
        let reads_edits = viewer.edits && filter.sources.contains(&Source::Edit);
        let page = place_timeline::page(conn, scope, &viewer, &filter, after, Some(limit))?;
        let entries = project(conn, page.entries, credential)?;
        let mut body = json!({
            "entries": entries,
            "next_cursor": page.next.as_ref().map(EntryKey::encode),
        });
        // How far back edits can go: the audit log's retention window.
        if reads_edits {
            body["edit_history_from"] = json!(crate::repository::audit_log::horizon());
        }
        Ok::<_, Refusal>(body)
    });
    match result {
        Ok(body) => HttpResponse::Ok().json(body),
        Err(Refusal::BadRequest(message)) => errors::bad_request(message),
        Err(Refusal::Place(e)) => place_error(e),
    }
}

/// `GET /api/places/sites/{id}/timeline`
pub async fn site_timeline(
    tc: TenantConn,
    auth: AuthContext,
    req: HttpRequest,
    path: web::Path<i32>,
    query: web::Query<TimelineQuery>,
) -> HttpResponse {
    let scope = Scope::Site(path.into_inner());
    timeline(tc, auth, req, scope, query.into_inner()).await
}

/// `GET /api/places/locations/{id}/timeline`
pub async fn location_timeline(
    tc: TenantConn,
    auth: AuthContext,
    req: HttpRequest,
    path: web::Path<i32>,
    query: web::Query<TimelineQuery>,
) -> HttpResponse {
    let scope = Scope::Location(path.into_inner());
    timeline(tc, auth, req, scope, query.into_inner()).await
}

/// Whether no address pack covers the country of a place with an address
/// and no pin, on a server with location on: it can't be placed until one
/// is loaded. A place whose country isn't named can't be told.
fn no_pack(location: &Location, place: &Where) -> bool {
    let Some(location) = location
        .as_ref()
        .filter(|l| l.is_enabled() && l.geocoder().is_on())
    else {
        return false;
    };
    if place.latitude.is_some() || place.address.is_none() {
        return false;
    }
    place
        .country
        .as_deref()
        .and_then(country_code)
        .is_some_and(|code| !location.geocoder().countries().contains(&code.as_str()))
}

/// A brief as the request's credential may read it.
fn brief_json(
    tc: &mut TenantConn,
    location: &Location,
    credential: Credential,
    read: impl FnOnce(&mut crate::db::DbConnection) -> Result<Built, PlaceError>,
) -> HttpResponse {
    let result = tc.run_result(|conn| {
        let Built { mut brief, recent } = read(conn)?;
        brief.before.recent = project(conn, recent, credential)?;
        Ok::<_, PlaceError>(brief)
    });
    match result {
        Ok(mut brief) => {
            if no_pack(location, &brief.place) {
                brief.add_gap(Gap::NoPack);
            }
            brief.keep_only(credential.tickets, credential.assets);
            HttpResponse::Ok().json(brief)
        }
        Err(PlaceError::Db(e)) => {
            error!(error = ?e, "reading a place brief failed");
            errors::internal("Failed to read the place")
        }
        Err(e) => place_error(e),
    }
}

/// `GET /api/places/sites/{id}/brief`
pub async fn site_brief(
    mut tc: TenantConn,
    auth: AuthContext,
    req: HttpRequest,
    location: Location,
    path: web::Path<i32>,
) -> HttpResponse {
    let viewer = viewer(&auth, &req);
    let scope = Scope::Site(path.into_inner());
    brief_json(&mut tc, &location, Credential::of(&req), |conn| {
        place_brief::of_place(conn, scope, &viewer)
    })
}

/// `GET /api/places/locations/{id}/brief`
pub async fn location_brief(
    mut tc: TenantConn,
    auth: AuthContext,
    req: HttpRequest,
    location: Location,
    path: web::Path<i32>,
) -> HttpResponse {
    let viewer = viewer(&auth, &req);
    let scope = Scope::Location(path.into_inner());
    brief_json(&mut tc, &location, Credential::of(&req), |conn| {
        place_brief::of_place(conn, scope, &viewer)
    })
}

/// `GET /api/tickets/{id}/place/brief`
pub async fn ticket_brief(
    mut tc: TenantConn,
    access: TicketAccess,
    req: HttpRequest,
    location: Location,
) -> HttpResponse {
    let viewer = viewer(&access.auth, &req);
    let ticket_id = access.ticket_id;
    brief_json(&mut tc, &location, Credential::of(&req), |conn| {
        place_brief::of_ticket(conn, ticket_id, &viewer)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sources_read_from_a_comma_separated_list() {
        assert_eq!(parse_sources(None).unwrap().len(), Source::ALL.len());
        assert_eq!(
            parse_sources(Some("move, ticket,")).unwrap(),
            HashSet::from([Source::Move, Source::Ticket])
        );
        assert_eq!(
            parse_sources(Some("move,standin")).unwrap(),
            HashSet::from([Source::Move, Source::Standin])
        );
        assert!(parse_sources(Some("move,teleport")).is_err());
    }
}
