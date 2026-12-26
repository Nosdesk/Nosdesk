//! Clients over REST (location 1.2, P14): the organisations a workspace
//! serves, and who and what belongs to each.
//!
//! - `GET /api/clients` (`include_archived`): staff get every client, a
//!   requester their own, name and code only.
//! - `POST /api/clients`; `GET|PATCH /api/clients/{id}`;
//!   `POST /api/clients/{id}/archive|restore`.
//! - `GET /api/clients/{id}/domains`; `PUT /api/clients/{id}/domains`
//!   (`{"domains": [..], "preview": true}` says who would join or leave and
//!   writes nothing).
//! - `GET /api/clients/{id}/brief`: the client at a glance, staff only.
//! - `PUT /api/users/{uuid}/client` (`{"client_id": 3}` or `null`): a
//!   person's client, set by hand.
//! - `PUT /api/users/{uuid}/work-site` (`{"site_id": 4, "location_id": 9}`,
//!   or `{"site_id": null}`): where a person works, set by hand.
//! - `PUT /api/assets/{id}/client`: whose equipment an asset is.
//!
//! Every route reads through `repository::places::clients` with the caller's
//! `PlaceReader`. A client the caller can't see answers exactly as one that
//! doesn't exist. Writes are staff's: a requester writes nothing here.

use std::sync::Arc;

use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::errors;
use crate::extractors::{AuthContext, TenantConn};
use crate::models::ClientSource;
use crate::repository::places::clients::{self, ClientEdit, ClientInput};
use crate::repository::places::{work_sites, PlaceError, PlaceReader};
use crate::services::search::{indexing_tasks, SearchService};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/clients", web::get().to(list_clients))
        .route("/clients", web::post().to(create_client))
        .route("/clients/{id:\\d+}", web::get().to(get_client))
        .route("/clients/{id:\\d+}", web::patch().to(update_client))
        .route("/clients/{id:\\d+}/archive", web::post().to(archive_client))
        .route("/clients/{id:\\d+}/restore", web::post().to(restore_client))
        .route("/clients/{id:\\d+}/domains", web::get().to(get_domains))
        .route("/clients/{id:\\d+}/domains", web::put().to(put_domains))
        .route("/clients/{id:\\d+}/brief", web::get().to(client_brief))
        .route("/users/{uuid}/client", web::put().to(set_person_client))
        .route(
            "/users/{uuid}/work-site",
            web::put().to(set_person_work_site),
        )
        .route("/assets/{id:\\d+}/client", web::put().to(set_asset_client));
}

/// The one answer for a client that doesn't exist or that the caller can't
/// see.
fn not_found() -> HttpResponse {
    errors::not_found_msg("Client not found")
}

/// The status and body for each refusal, in a client's words.
fn client_error(e: PlaceError) -> HttpResponse {
    match e {
        PlaceError::NotFound => not_found(),
        PlaceError::NameTaken => errors::with_fields(
            actix_web::http::StatusCode::CONFLICT,
            "NAME_TAKEN",
            "Another client already has that name",
            json!({}),
        ),
        PlaceError::CodeTaken => errors::with_fields(
            actix_web::http::StatusCode::CONFLICT,
            "CODE_TAKEN",
            "Another client already has that code",
            json!({}),
        ),
        PlaceError::ExternalRefTaken => errors::with_fields(
            actix_web::http::StatusCode::CONFLICT,
            "EXTERNAL_REF_TAKEN",
            "Another client already has that external reference",
            json!({}),
        ),
        other => crate::handlers::places::place_error(other),
    }
}

type Search = Option<web::Data<Arc<SearchService>>>;

/// After a write to a client commits: its search document, and its sites',
/// which carry its name.
fn reindex(search: &Search, id: i32) {
    if let Some(search) = search {
        indexing_tasks::spawn_reindex_client(search.get_ref().clone(), id);
    }
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    #[serde(default)]
    pub include_archived: bool,
}

/// `GET /api/clients`
pub async fn list_clients(
    mut tc: TenantConn,
    auth: AuthContext,
    query: web::Query<ListQuery>,
) -> HttpResponse {
    let reader = PlaceReader::from_auth(&auth);
    match tc.run(|conn| clients::list(conn, &reader, query.include_archived)) {
        Ok(rows) => HttpResponse::Ok().json(json!({
            "clients": rows.iter().map(|c| clients::json_for(c, &reader)).collect::<Vec<_>>(),
        })),
        Err(e) => client_error(e.into()),
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateClientBody {
    pub name: String,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub external_ref: Option<String>,
}

/// `POST /api/clients`: 201 with the client.
pub async fn create_client(
    req: HttpRequest,
    mut tc: TenantConn,
    auth: AuthContext,
    search: Search,
    body: web::Json<CreateClientBody>,
) -> HttpResponse {
    let b = body.into_inner();
    let input = ClientInput {
        name: b.name,
        code: b.code,
        notes: b.notes,
        external_ref: b.external_ref,
        source: Some(crate::handlers::places::source_of(&req)),
        import_job_id: None,
        created_by: Some(auth.user_uuid),
    };
    let reader = PlaceReader::from_auth(&auth);
    match tc.run_result(|conn| clients::create(conn, &reader, input)) {
        Ok(client) => {
            reindex(&search, client.id);
            HttpResponse::Created().json(clients::rest_json(&client))
        }
        Err(e) => client_error(e),
    }
}

/// `GET /api/clients/{id}`
pub async fn get_client(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<i32>,
) -> HttpResponse {
    let id = path.into_inner();
    let reader = PlaceReader::from_auth(&auth);
    match tc.run(|conn| clients::get(conn, &reader, id)) {
        Ok(Some(client)) => HttpResponse::Ok().json(clients::json_for(&client, &reader)),
        Ok(None) => not_found(),
        Err(e) => client_error(e.into()),
    }
}

/// An edit: a field left out keeps its value, and `null` clears one that
/// may be empty.
#[derive(Debug, Deserialize)]
pub struct UpdateClientBody {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub code: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub notes: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub external_ref: Option<Option<String>>,
}

/// `PATCH /api/clients/{id}`
pub async fn update_client(
    mut tc: TenantConn,
    auth: AuthContext,
    search: Search,
    path: web::Path<i32>,
    body: web::Json<UpdateClientBody>,
) -> HttpResponse {
    let id = path.into_inner();
    let b = body.into_inner();
    let edit = ClientEdit {
        name: b.name,
        code: b.code,
        notes: b.notes,
        external_ref: b.external_ref,
    };
    let reader = PlaceReader::from_auth(&auth);
    match tc.run_result(|conn| clients::update(conn, &reader, id, edit)) {
        Ok(client) => {
            reindex(&search, client.id);
            HttpResponse::Ok().json(clients::rest_json(&client))
        }
        Err(e) => client_error(e),
    }
}

/// `POST /api/clients/{id}/archive`
pub async fn archive_client(
    mut tc: TenantConn,
    auth: AuthContext,
    search: Search,
    path: web::Path<i32>,
) -> HttpResponse {
    let id = path.into_inner();
    let reader = PlaceReader::from_auth(&auth);
    match tc.run_result(|conn| clients::archive(conn, &reader, id)) {
        Ok(client) => {
            reindex(&search, client.id);
            HttpResponse::Ok().json(clients::rest_json(&client))
        }
        Err(e) => client_error(e),
    }
}

/// `POST /api/clients/{id}/restore`
pub async fn restore_client(
    mut tc: TenantConn,
    auth: AuthContext,
    search: Search,
    path: web::Path<i32>,
) -> HttpResponse {
    let id = path.into_inner();
    let reader = PlaceReader::from_auth(&auth);
    match tc.run_result(|conn| clients::restore(conn, &reader, id)) {
        Ok(client) => {
            reindex(&search, client.id);
            HttpResponse::Ok().json(clients::rest_json(&client))
        }
        Err(e) => client_error(e),
    }
}

/// `GET /api/clients/{id}/domains`
pub async fn get_domains(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<i32>,
) -> HttpResponse {
    let id = path.into_inner();
    let reader = PlaceReader::from_auth(&auth);
    match tc.run_result(|conn| clients::domains(conn, &reader, id)) {
        Ok(rows) => HttpResponse::Ok().json(json!({ "domains": rows })),
        Err(e) => client_error(e),
    }
}

#[derive(Debug, Deserialize)]
pub struct DomainsBody {
    pub domains: Vec<String>,
    /// Say what the change would do, and write nothing.
    #[serde(default)]
    pub preview: bool,
}

/// `PUT /api/clients/{id}/domains`: the client's domains become these. The
/// answer says, per domain, who joins (their address is trusted here and
/// they have no client), who waits for trust, and who stays in another
/// client; and how many people a removed domain had brought in, who leave.
pub async fn put_domains(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<i32>,
    body: web::Json<DomainsBody>,
) -> HttpResponse {
    let id = path.into_inner();
    let b = body.into_inner();
    let reader = PlaceReader::from_auth(&auth);
    let by = Some(auth.user_uuid);
    match tc
        .run_result(|conn| clients::replace_domains(conn, &reader, id, &b.domains, by, b.preview))
    {
        Ok(change) => HttpResponse::Ok().json(change),
        Err(e) => client_error(e),
    }
}

/// `GET /api/clients/{id}/brief`
pub async fn client_brief(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<i32>,
) -> HttpResponse {
    let id = path.into_inner();
    let reader = PlaceReader::from_auth(&auth);
    match tc.run_result(|conn| clients::brief(conn, &reader, id)) {
        Ok(brief) => HttpResponse::Ok().json(brief),
        Err(e) => client_error(e),
    }
}

#[derive(Debug, Deserialize)]
pub struct SetClientBody {
    /// A live client, or `null` for none.
    pub client_id: Option<i32>,
}

/// `PUT /api/users/{uuid}/client`: a person's client here, set by hand.
/// Staff only, and only for someone whose contact details they may edit
/// (`handlers::user_contact::guard_contact_access`): an agent a requester,
/// an admin anyone of the workspace's. Never the person themselves.
pub async fn set_person_client(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<Uuid>,
    body: web::Json<SetClientBody>,
) -> HttpResponse {
    let person = path.into_inner();
    if !auth.can_handle_tickets() {
        return not_found();
    }
    if let Some(refused) =
        crate::handlers::user_contact::guard_contact_access(&auth, &mut tc, person)
    {
        return refused;
    }
    let client_id = body.client_id;
    let reader = PlaceReader::from_auth(&auth);
    match tc.run_result(|conn| {
        clients::set_person_client(conn, &reader, person, client_id, ClientSource::Manual)?;
        Ok::<_, PlaceError>(clients::client_of(conn, &reader, person)?)
    }) {
        Ok(now) => HttpResponse::Ok().json(json!({
            "user_uuid": person,
            "client_id": now.map(|(id, _)| id),
            "client_source": now.map(|(_, source)| source),
        })),
        Err(e) => client_error(e),
    }
}

#[derive(Debug, Deserialize)]
pub struct SetWorkSiteBody {
    /// A live site, or `null` for none.
    pub site_id: Option<i32>,
    /// A live location inside the site, or `null` for the site itself.
    #[serde(default)]
    pub location_id: Option<i32>,
}

/// `PUT /api/users/{uuid}/work-site`: where a person works here, a site and
/// optionally a location inside it, set by hand or cleared. Staff only, and
/// only for someone whose contact details they may edit, as their client:
/// an agent a requester's, an admin anyone's of the workspace. A requester
/// is answered as a place that doesn't exist. The site must fit the person
/// (`repository::places::work_sites::check`): no home, and only their
/// client's sites or sites with no client.
pub async fn set_person_work_site(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<Uuid>,
    body: web::Json<SetWorkSiteBody>,
) -> HttpResponse {
    let person = path.into_inner();
    if !auth.can_handle_tickets() {
        return crate::handlers::places::not_found();
    }
    if let Some(refused) =
        crate::handlers::user_contact::guard_contact_access(&auth, &mut tc, person)
    {
        return refused;
    }
    let SetWorkSiteBody {
        site_id,
        location_id,
    } = body.into_inner();
    let reader = PlaceReader::from_auth(&auth);
    match tc.run_result(|conn| work_sites::set(conn, &reader, person, site_id, location_id)) {
        Ok((now, _)) => HttpResponse::Ok().json(json!({
            "user_uuid": person,
            "site_id": now.site_id,
            "location_id": now.location_id,
        })),
        Err(e) => crate::handlers::places::place_error(e),
    }
}

/// `PUT /api/assets/{id}/client`: whose equipment an asset is. Staff only.
pub async fn set_asset_client(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<i32>,
    body: web::Json<SetClientBody>,
) -> HttpResponse {
    let id = path.into_inner();
    let client_id = body.client_id;
    let reader = PlaceReader::from_auth(&auth);
    match tc.run_result(|conn| clients::set_asset_client(conn, &reader, id, client_id)) {
        Ok(asset) => HttpResponse::Ok().json(json!({
            "id": asset.id,
            "client_id": asset.client_id,
        })),
        Err(PlaceError::NotFound) if reader.sees_everything() => {
            errors::not_found_msg("Asset not found")
        }
        Err(e) => client_error(e),
    }
}
