//! Stand-ins over REST (location 1.2, P9, #736):
//!
//! - `POST /api/assets/{id}/standins`: something stands in for asset `id`
//!   while it is away. The body names an asset (`asset_id`) or describes an
//!   item in a line (`description`), and the parts of decision A12:
//!   `set_status` (default true), `copy_assignment` and `lend_to_holder`
//!   (default false). Also `started_at` (now when left out), `ticket_id`,
//!   `record_id` and `notes`. The stand-in always goes to the original's
//!   place.
//! - `POST /api/assets/standins/{sid}/end`: the span ends. `reason` is
//!   `returned` (the default) or `cancelled`; `return_original`,
//!   `return_standin` and `restore_status` default to true; `ended_at` is
//!   now when left out. A linked loan is returned.
//! - `GET /api/assets/standins`: the swap history, newest first, by
//!   `active`, `site_id` and `asset_id`, at most `limit` (1 to 500).
//!
//! A transition starts and ends stand-ins too (`standin`, `return_to_usual`
//! and `end_standin` on its body), and R9's carry-over ends one that became
//! the replacement. Staff only: anyone else is answered as for a route that
//! isn't there.

use std::collections::HashMap;

use actix_web::http::StatusCode;
use actix_web::{web, HttpMessage, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use tracing::error;

use crate::errors;
use crate::extractors::{AuthContext, TenantConn};
use crate::handlers::asset_records::{require_staff, respond};
use crate::middleware::api_token::ApiTokenRequest;
use crate::models::{AssetStandin, MoveSource, StandinEndReason};
use crate::repository::asset_lifecycle::{StandinEnd, StandinStart, TransitionError};
use crate::repository::asset_standins::{
    self as repo, EndInput, Ended, Item, ListFilter, StandinError, StartInput, Started,
};
use crate::repository::asset_timeline::AssetRef;
use crate::repository::places::{access, PlaceReader};
use crate::repository::{asset_records as records_repo, ticket_visibility};

/// What stands in, and the parts of a start, as a body names them. Shared
/// by the start route and a transition's `standin`.
#[derive(Debug, Default, Deserialize)]
pub struct StandinBody {
    /// One of the workspace's assets.
    #[serde(default)]
    pub asset_id: Option<i32>,
    /// Or an item that isn't one, in a line.
    #[serde(default)]
    pub description: Option<String>,
    /// Move a stand-in asset in stock into service. True when left out.
    #[serde(default)]
    pub set_status: Option<bool>,
    #[serde(default)]
    pub copy_assignment: bool,
    #[serde(default)]
    pub lend_to_holder: bool,
    #[serde(default)]
    pub notes: Option<String>,
}

impl StandinBody {
    /// The item the body names, or why it names none.
    pub fn item(&self) -> Result<Item, &'static str> {
        match (self.asset_id, self.description.as_deref()) {
            (Some(id), None) => Ok(Item::Asset(id)),
            (None, Some(line)) => Ok(Item::Described(line.to_string())),
            _ => Err("Name the stand-in as asset_id or description, one of the two"),
        }
    }

    /// The stand-in a transition starts.
    pub fn transition_part(&self) -> Result<StandinStart, &'static str> {
        Ok(StandinStart {
            set_status: self.set_status.unwrap_or(true),
            copy_assignment: self.copy_assignment,
            lend_to_holder: self.lend_to_holder,
            notes: self.notes.clone(),
            ..StandinStart::new(self.item()?)
        })
    }
}

/// How a transition ends its asset's stand-in, as its body names it.
#[derive(Debug, Default, Deserialize)]
pub struct EndStandinBody {
    #[serde(default)]
    pub return_standin: Option<bool>,
    #[serde(default)]
    pub restore_status: Option<bool>,
}

impl EndStandinBody {
    pub fn transition_part(&self) -> StandinEnd {
        let ticked = StandinEnd::default();
        StandinEnd {
            return_standin: self.return_standin.unwrap_or(ticked.return_standin),
            restore_status: self.restore_status.unwrap_or(ticked.restore_status),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct StartBody {
    #[serde(flatten)]
    pub standin: StandinBody,
    #[serde(default)]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub ticket_id: Option<i32>,
    #[serde(default)]
    pub record_id: Option<i32>,
}

#[derive(Debug, Default, Deserialize)]
pub struct EndBody {
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub ended_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub return_original: Option<bool>,
    #[serde(default)]
    pub return_standin: Option<bool>,
    #[serde(default)]
    pub restore_status: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    #[serde(default)]
    pub active: Option<bool>,
    #[serde(default)]
    pub site_id: Option<i32>,
    #[serde(default)]
    pub asset_id: Option<i32>,
    #[serde(default)]
    pub limit: Option<i64>,
}

/// What wrote a span over HTTP: an API token, or someone in the app.
fn source_of(req: &HttpRequest) -> MoveSource {
    if req.extensions().get::<ApiTokenRequest>().is_some() {
        MoveSource::Api
    } else {
        MoveSource::Manual
    }
}

/// An asset a span names, as the reader may see it.
fn asset_ref_json(id: i32, named: &HashMap<i32, AssetRef>) -> Value {
    match named.get(&id) {
        Some(a) => json!({ "id": id, "name": a.name, "asset_tag": a.asset_tag }),
        None => json!({ "id": id }),
    }
}

/// A span as the routes give it: the row, both assets by name, the place by
/// its name path at the start, and how many days it has run.
pub(crate) fn standin_json(s: &AssetStandin, named: &HashMap<i32, AssetRef>) -> Value {
    json!({
        "id": s.id,
        "original": asset_ref_json(s.original_asset_id, named),
        "standin": s.standin_asset_id.map(|id| asset_ref_json(id, named)),
        "standin_label": s.standin_label,
        "described": s.is_described(),
        "place": s.site_id.map(|site_id| json!({
            "site_id": site_id,
            "location_id": s.location_id,
            "label": s.place_label,
        })),
        "started_at": s.started_at,
        "ended_at": s.ended_at,
        "end_reason": s.end_reason,
        "live": s.is_live(),
        "days": repo::days(s, Utc::now()),
        "standin_status_before": s.standin_status_before,
        "standin_status_id_before": s.standin_status_id_before,
        "record_id": s.record_id,
        "ticket_id": s.ticket_id,
        "loan_id": s.loan_id,
        "notes": s.notes,
        "source": s.source,
        "started_by": s.started_by,
        "ended_by": s.ended_by,
        "recorded_at": s.recorded_at,
    })
}

/// A stand-in timeline entry's data, on an asset's timeline or a place's:
/// the span, which side the timeline's asset is on (`role`, on an asset's
/// timeline), both assets, where, and the span's dates. With `names` false
/// (a credential that can't read assets) the assets are ids alone and an
/// asset stand-in's name is left out; a described item's line stays, as it
/// names no asset.
pub(crate) fn entry_data(
    span: &AssetStandin,
    original: Option<&AssetRef>,
    standin: Option<&AssetRef>,
    role: Option<&'static str>,
    names: bool,
) -> Value {
    let asset = |id: i32, named: Option<&AssetRef>| match named {
        Some(a) if names => json!({ "id": id, "name": a.name, "asset_tag": a.asset_tag }),
        _ => json!({ "id": id }),
    };
    let mut data = json!({
        "id": span.id,
        "original": asset(span.original_asset_id, original),
        "standin": span.standin_asset_id.map(|id| asset(id, standin)),
        "standin_label": (names || span.is_described()).then(|| span.standin_label.clone()),
        "described": span.is_described(),
        "place": span.site_id.map(|site_id| json!({
            "site_id": site_id,
            "location_id": span.location_id,
            "label": span.place_label,
        })),
        "started_at": span.started_at,
        "ended_at": span.ended_at,
        "end_reason": span.end_reason,
        "days": repo::days(span, Utc::now()),
        "ticket_id": span.ticket_id,
        "record_id": span.record_id,
        "loan_id": span.loan_id,
    });
    if let (Some(role), Value::Object(map)) = (role, &mut data) {
        map.insert("role".into(), json!(role));
    }
    data
}

fn unprocessable(code: &str, message: &str) -> HttpResponse {
    errors::with_fields(StatusCode::UNPROCESSABLE_ENTITY, code, message, json!({}))
}

fn conflict(code: &str, message: &str) -> HttpResponse {
    errors::with_fields(StatusCode::CONFLICT, code, message, json!({}))
}

/// The status and body for each refused start or end.
pub(crate) fn standin_error(e: StandinError) -> HttpResponse {
    match e {
        StandinError::OriginalNotFound => errors::not_found_msg("Asset not found"),
        StandinError::NotFound => errors::not_found_msg("Stand-in not found"),
        StandinError::StandinAssetNotFound => unprocessable(
            "STANDIN_ASSET_NOT_FOUND",
            "The asset named to stand in doesn't exist",
        ),
        StandinError::NoneLive => {
            conflict("NO_LIVE_STANDIN", "Nothing is standing in for this asset")
        }
        StandinError::SameAsset => {
            unprocessable("STANDIN_SAME_ASSET", "An asset can't stand in for itself")
        }
        StandinError::StandinUnavailable { status } => errors::with_fields(
            StatusCode::CONFLICT,
            "STANDIN_UNAVAILABLE",
            format!("An asset that is {status} can't stand in"),
            json!({ "status": status }),
        ),
        StandinError::OriginalHasStandin => conflict(
            "ORIGINAL_HAS_STANDIN",
            "Something is already standing in for this asset",
        ),
        StandinError::StandinBusy => conflict(
            "STANDIN_BUSY",
            "That asset is already standing in for another",
        ),
        StandinError::LabelInvalid => unprocessable(
            "STANDIN_LABEL_INVALID",
            "Describe the stand-in in 1 to 255 characters",
        ),
        StandinError::NotesTooLong => {
            unprocessable("NOTE_TOO_LONG", "The note is longer than 10,000 characters")
        }
        StandinError::TooEarly => {
            unprocessable("STANDIN_TOO_EARLY", "A stand-in can't be before 1900")
        }
        StandinError::InFuture => unprocessable(
            "STANDIN_IN_FUTURE",
            "A stand-in can't be more than a day ahead",
        ),
        StandinError::EndBeforeStart => unprocessable(
            "STANDIN_END_BEFORE_START",
            "A stand-in can't end before it started",
        ),
        StandinError::AlreadyEnded => conflict("STANDIN_ENDED", "The stand-in has already ended"),
        StandinError::NoHolder => unprocessable(
            "NO_HOLDER",
            "The asset has no holder to lend the stand-in to",
        ),
        StandinError::NotAnAsset => unprocessable(
            "STANDIN_NOT_AN_ASSET",
            "A described item can't be lent or take an assignment",
        ),
        StandinError::ReasonNotAllowed => {
            errors::bad_request("reason must be returned or cancelled")
        }
        StandinError::Loan(e) => crate::handlers::asset_loans::map_loan_err(0, e),
        StandinError::Status(e) => match *e {
            TransitionError::Refused(r) => crate::handlers::asset_lifecycle::refusal_response(r),
            other => {
                error!(error = ?other, "a stand-in's status change was refused");
                errors::internal("Failed to change the stand-in's status")
            }
        },
        StandinError::Move(e) => crate::handlers::asset_places::move_error(e),
        StandinError::Db(e) => {
            error!(error = ?e, "stand-in write failed");
            errors::internal("Failed to record the stand-in")
        }
    }
}

/// Why a start or end route answered without writing.
enum Refused {
    TicketNotFound(i32),
    RecordNotFound(i32),
    Standin(StandinError),
}

impl From<StandinError> for Refused {
    fn from(e: StandinError) -> Self {
        Refused::Standin(e)
    }
}

impl From<diesel::result::Error> for Refused {
    fn from(e: diesel::result::Error) -> Self {
        Refused::Standin(StandinError::Db(e))
    }
}

fn answer(result: Result<HttpResponse, Refused>) -> HttpResponse {
    match result {
        Ok(r) => r,
        Err(Refused::TicketNotFound(id)) => errors::with_fields(
            StatusCode::UNPROCESSABLE_ENTITY,
            "TICKET_NOT_FOUND",
            "No such ticket",
            json!({ "ticket_id": id }),
        ),
        Err(Refused::RecordNotFound(id)) => errors::with_fields(
            StatusCode::UNPROCESSABLE_ENTITY,
            "RECORD_NOT_FOUND",
            "The record isn't one of this asset's",
            json!({ "record_id": id }),
        ),
        Err(Refused::Standin(e)) => standin_error(e),
    }
}

fn started_json(conn: &mut crate::db::DbConnection, started: &Started) -> Result<Value, Refused> {
    let named = repo::named_assets(conn, std::slice::from_ref(&started.standin))?;
    Ok(json!({
        "standin": standin_json(&started.standin, &named),
        "move": started.moved.as_ref().map(crate::handlers::asset_timeline::move_json),
        "status_changed": started.status_changed,
        "assignment": started.assignment,
    }))
}

fn ended_json(conn: &mut crate::db::DbConnection, ended: &Ended) -> Result<Value, Refused> {
    let named = repo::named_assets(conn, std::slice::from_ref(&ended.standin))?;
    let mv = |m: &Option<crate::models::AssetMove>| {
        m.as_ref().map(crate::handlers::asset_timeline::move_json)
    };
    Ok(json!({
        "standin": standin_json(&ended.standin, &named),
        "original_returned": mv(&ended.original_returned),
        "standin_returned": mv(&ended.standin_returned),
        "status_restored": ended.status_restored,
        "loan_returned": ended.loan_returned,
    }))
}

/// `POST /api/assets/{id}/standins`: 201 with the span and what the start
/// did.
pub async fn start(
    mut tc: TenantConn,
    auth: AuthContext,
    req: HttpRequest,
    path: web::Path<i32>,
    body: web::Json<StartBody>,
) -> HttpResponse {
    if let Err(r) = require_staff(&auth) {
        return respond(r);
    }
    let original = path.into_inner();
    let body = body.into_inner();
    let item = match body.standin.item() {
        Ok(item) => item,
        Err(message) => return errors::bad_request(message),
    };
    let reader = PlaceReader::from_auth(&auth);
    let source = source_of(&req);
    answer(tc.run_result(|conn| -> Result<HttpResponse, Refused> {
        if let Some(id) = body.ticket_id {
            let ctx = ticket_visibility::VisibilityContext::from_auth(&auth);
            if !ticket_visibility::visible_ticket_ids(conn, &ctx, &[id])?.contains(&id) {
                return Err(Refused::TicketNotFound(id));
            }
        }
        if let Some(id) = body.record_id {
            if records_repo::get(conn, id)?.is_none_or(|r| r.asset_id != original) {
                return Err(Refused::RecordNotFound(id));
            }
        }
        let started = repo::start(
            conn,
            &reader,
            StartInput {
                started_at: body.started_at,
                set_status: body.standin.set_status.unwrap_or(true),
                copy_assignment: body.standin.copy_assignment,
                lend_to_holder: body.standin.lend_to_holder,
                ticket_id: body.ticket_id,
                record_id: body.record_id,
                notes: body.standin.notes.clone(),
                source,
                started_by: Some(auth.user_uuid),
                ..StartInput::new(original, item.clone())
            },
        )?;
        Ok(HttpResponse::Created().json(started_json(conn, &started)?))
    }))
}

/// `POST /api/assets/standins/{sid}/end`: 200 with the span and what the
/// end did.
pub async fn end(
    mut tc: TenantConn,
    auth: AuthContext,
    req: HttpRequest,
    path: web::Path<i32>,
    body: Option<web::Json<EndBody>>,
) -> HttpResponse {
    if let Err(r) = require_staff(&auth) {
        return respond(r);
    }
    let id = path.into_inner();
    let body = body.map(web::Json::into_inner).unwrap_or_default();
    let reason = match body.reason.as_deref() {
        None => StandinEndReason::Returned,
        Some(raw) => match StandinEndReason::parse(raw) {
            Some(r) if r != StandinEndReason::BecameReplacement => r,
            _ => return errors::bad_request("reason must be returned or cancelled"),
        },
    };
    let ticked = EndInput::new(reason);
    let input = EndInput {
        ended_at: body.ended_at,
        return_original: body.return_original.unwrap_or(ticked.return_original),
        return_standin: body.return_standin.unwrap_or(ticked.return_standin),
        restore_status: body.restore_status.unwrap_or(ticked.restore_status),
        source: source_of(&req),
        ended_by: Some(auth.user_uuid),
        ..ticked
    };
    let reader = PlaceReader::from_auth(&auth);
    answer(tc.run_result(|conn| -> Result<HttpResponse, Refused> {
        let ended = repo::end(conn, &reader, id, input.clone())?;
        Ok(HttpResponse::Ok().json(ended_json(conn, &ended)?))
    }))
}

/// `GET /api/assets/standins`.
pub async fn list(
    mut tc: TenantConn,
    auth: AuthContext,
    query: web::Query<ListQuery>,
) -> HttpResponse {
    if let Err(r) = require_staff(&auth) {
        return respond(r);
    }
    let reader = PlaceReader::from_auth(&auth);
    let filter = ListFilter {
        active: query.active,
        site_id: query.site_id,
        asset_id: query.asset_id,
    };
    let limit = query.limit.unwrap_or(100);
    match tc.run(|conn| {
        let sight = access::site_sight(conn, &reader)?;
        let rows = repo::list(conn, &sight, &filter, limit)?;
        let named = repo::named_assets(conn, &rows)?;
        Ok::<_, diesel::result::Error>(
            rows.iter()
                .map(|s| standin_json(s, &named))
                .collect::<Vec<_>>(),
        )
    }) {
        Ok(rows) => HttpResponse::Ok().json(json!({ "standins": rows })),
        Err(e) => {
            error!(error = ?e, "failed to list stand-ins");
            errors::internal("Failed to list stand-ins")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_names_an_asset_or_a_described_item() {
        let asset = StandinBody {
            asset_id: Some(4),
            ..Default::default()
        };
        assert_eq!(asset.item(), Ok(Item::Asset(4)));
        let described = StandinBody {
            description: Some("Rental from Videocraft".into()),
            ..Default::default()
        };
        assert_eq!(
            described.item(),
            Ok(Item::Described("Rental from Videocraft".into()))
        );
        assert!(StandinBody::default().item().is_err());
        let both = StandinBody {
            asset_id: Some(4),
            description: Some("x".into()),
            ..Default::default()
        };
        assert!(both.item().is_err());
        assert!(described.transition_part().unwrap().set_status);
        assert!(!described.transition_part().unwrap().copy_assignment);
    }

    #[test]
    fn ending_ticks_every_part_unless_told() {
        let end = EndStandinBody::default().transition_part();
        assert!(end.return_standin && end.restore_status);
        let end = EndStandinBody {
            return_standin: Some(false),
            ..Default::default()
        }
        .transition_part();
        assert!(!end.return_standin && end.restore_status);
    }
}
