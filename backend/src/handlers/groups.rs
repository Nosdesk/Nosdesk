use actix_web::{web, HttpMessage, HttpRequest, HttpResponse, Responder};
use diesel::result::Error;
use serde::Deserialize;
use uuid::Uuid;

use crate::errors::{self, ApiError};
use crate::extractors::TenantConn;
use crate::models::{Claims, GroupUpdate, NewGroup, WorkspaceRole};
use crate::repository;
use crate::utils::rbac::require_workspace_role;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route(
        "/groups/details/{uuid}",
        web::get().to(crate::handlers::groups::get_group_details),
    )
    // ===== GROUP MANAGEMENT (Admin Only) =====
    .route(
        "/groups",
        web::get().to(crate::handlers::groups::get_all_groups),
    )
    .route(
        "/groups",
        web::post().to(crate::handlers::groups::create_group),
    )
    .route(
        "/groups/{id}",
        web::get().to(crate::handlers::groups::get_group),
    )
    .route(
        "/groups/{id}",
        web::put().to(crate::handlers::groups::update_group),
    )
    .route(
        "/groups/{id}",
        web::delete().to(crate::handlers::groups::delete_group),
    )
    .route(
        "/groups/{id}/members",
        web::put().to(crate::handlers::groups::set_group_members),
    )
    .route(
        "/groups/{id}/assets",
        web::put().to(crate::handlers::groups::set_group_devices),
    )
    .route(
        "/groups/{id}/includes",
        web::get().to(crate::handlers::groups::get_group_includes),
    )
    .route(
        "/groups/{id}/includes",
        web::put().to(crate::handlers::groups::set_group_includes),
    )
    .route(
        "/groups/{id}/unmanage",
        web::post().to(crate::handlers::groups::unmanage_group),
    )
    .route(
        "/users/{uuid}/groups",
        web::get().to(crate::handlers::groups::get_user_groups),
    )
    .route(
        "/users/{uuid}/groups",
        web::put().to(crate::handlers::groups::set_user_groups),
    );
}

// ============================================================================
// Group Detail Endpoint (All authenticated users)
// ============================================================================

/// Get group details by UUID (accessible to all authenticated users)
pub async fn get_group_details(
    req: HttpRequest,
    mut tc: TenantConn,
    auth: crate::extractors::AuthContext,
    path: web::Path<String>,
) -> impl Responder {
    // Verify user is authenticated (but not admin required)
    let _claims = match req.extensions().get::<Claims>() {
        Some(claims) => claims.clone(),
        None => return errors::unauthorized("Authentication required"),
    };

    let group_uuid = match Uuid::parse_str(&path.into_inner()) {
        Ok(uuid) => uuid,
        Err(_) => return errors::bad_request("Invalid group UUID"),
    };

    match tc.run(|conn| {
        let mut details = repository::groups::get_group_details(conn, &group_uuid)?;
        crate::handlers::assets::asset_sight_for(conn, &auth)
            .retain(&mut details.devices, |a| a.client_id);
        crate::handlers::assets::strip_staff_asset_fields(conn, &mut details.devices, &auth);
        // A group's members reach a caller only as people they may know of
        // (`directory::roster`): everyone for staff.
        let viewer = crate::repository::ticket_visibility::VisibilityContext::from_auth(&auth);
        let known = crate::repository::directory::roster_here(conn, &viewer)?;
        details.members.retain(|m| known.admits(&m.uuid));
        Ok(details)
    }) {
        Ok(details) => HttpResponse::Ok().json(details),
        Err(e) => match e {
            Error::NotFound => errors::not_found_msg("Group not found"),
            _ => errors::internal("Failed to get group details"),
        },
    }
}

// ============================================================================
// Group CRUD Endpoints (Admin Only)
// ============================================================================

/// Get all groups with member counts
pub async fn get_all_groups(
    req: HttpRequest,
    mut tc: TenantConn,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;

    match tc.run(repository::groups::get_groups_with_member_counts) {
        Ok(groups) => Ok(HttpResponse::Ok().json(groups)),
        Err(_) => Err(ApiError::Internal("Failed to get groups".into())),
    }
}

/// Get a single group by ID with members
pub async fn get_group(
    req: HttpRequest,
    mut tc: TenantConn,
    path: web::Path<i32>,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;

    let group_id = path.into_inner();

    match tc.run(|conn| repository::groups::get_group_with_members(conn, group_id)) {
        Ok(group) => Ok(HttpResponse::Ok().json(group)),
        Err(e) => match e {
            Error::NotFound => Err(ApiError::NotFoundMsg("Group not found".into())),
            _ => Err(ApiError::Internal("Failed to get group".into())),
        },
    }
}

/// Request body for creating a group
#[derive(Debug, Deserialize)]
pub struct CreateGroupRequest {
    pub name: String,
    pub description: Option<String>,
    pub color: Option<String>,
}

/// Create a new group (admin only)
pub async fn create_group(
    req: HttpRequest,
    mut tc: TenantConn,
    body: web::Json<CreateGroupRequest>,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;

    let claims = match req.extensions().get::<Claims>() {
        Some(c) => c.clone(),
        None => return Err(ApiError::Unauthorized("Authentication required".into())),
    };
    let user_uuid = match Uuid::parse_str(&claims.sub) {
        Ok(u) => u,
        Err(_) => return Err(ApiError::Internal("Invalid user UUID".into())),
    };

    let created_by = Some(user_uuid);

    let new_group = NewGroup {
        name: body.name.clone(),
        description: body.description.clone(),
        color: body.color.clone(),
        created_by,
    };

    match tc.run(|conn| repository::groups::create_group(conn, new_group)) {
        Ok(group) => Ok(HttpResponse::Created().json(group)),
        Err(_) => Err(ApiError::Internal("Failed to create group".into())),
    }
}

/// Update an existing group (admin only)
pub async fn update_group(
    req: HttpRequest,
    mut tc: TenantConn,
    path: web::Path<i32>,
    body: web::Json<GroupUpdate>,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;

    let group_id = path.into_inner();
    let update = body.into_inner();

    match tc.run(|conn| repository::groups::update_group(conn, group_id, update)) {
        Ok(group) => Ok(HttpResponse::Ok().json(group)),
        Err(e) => match e {
            Error::NotFound => Err(ApiError::NotFoundMsg("Group not found".into())),
            _ => Err(ApiError::Internal("Failed to update group".into())),
        },
    }
}

/// Delete a group (admin only)
pub async fn delete_group(
    req: HttpRequest,
    mut tc: TenantConn,
    path: web::Path<i32>,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;

    let group_id = path.into_inner();

    match tc.run(|conn| repository::groups::delete_group(conn, group_id)) {
        Ok(0) => Err(ApiError::NotFoundMsg("Group not found".into())),
        Ok(_) => Ok(HttpResponse::NoContent().finish()),
        Err(_) => Err(ApiError::Internal("Failed to delete group".into())),
    }
}

/// Outcome enum for unmanage_group so HttpResponse branches stay outside the txn closure.
enum UnmanageOutcome {
    Updated(crate::models::Group),
    NotFound,
    NotExternallyManaged,
}

/// Unmanage a group (remove external source to make it fully editable) - admin only
pub async fn unmanage_group(
    req: HttpRequest,
    mut tc: TenantConn,
    path: web::Path<i32>,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;

    let group_id = path.into_inner();

    let outcome = tc.run(|conn| {
        let group = match repository::groups::get_group_by_id(conn, group_id) {
            Ok(g) => g,
            Err(Error::NotFound) => return Ok(UnmanageOutcome::NotFound),
            Err(e) => return Err(e),
        };

        if group.external_source.is_none() {
            return Ok(UnmanageOutcome::NotExternallyManaged);
        }

        let updated = repository::groups::unmanage_group(conn, group_id)?;
        Ok::<_, diesel::result::Error>(UnmanageOutcome::Updated(updated))
    });

    match outcome {
        Ok(UnmanageOutcome::Updated(g)) => Ok(HttpResponse::Ok().json(g)),
        Ok(UnmanageOutcome::NotFound) => Err(ApiError::NotFoundMsg("Group not found".into())),
        Ok(UnmanageOutcome::NotExternallyManaged) => Err(ApiError::BadRequest("Group is not externally managed: This group is already manually managed and doesn't need to be unmanaged.".into())),
        Err(_) => Err(ApiError::Internal("Failed to unmanage group".into())),
    }
}

// ============================================================================
// Group Membership Endpoints
// ============================================================================

/// Request body for setting group members
#[derive(Debug, Deserialize)]
pub struct SetGroupMembersRequest {
    pub member_uuids: Vec<Uuid>,
}

/// Outcome of set_group_members so HttpResponse branches stay outside the txn closure.
enum SetMembersOutcome {
    Ok(crate::models::GroupWithMembers),
    NotFound,
    ExternallyManaged,
    UnknownUser,
}

/// Set members of a group (replaces existing members)
/// Note: Externally synced groups (e.g., from Microsoft) cannot have their membership modified
pub async fn set_group_members(
    req: HttpRequest,
    mut tc: TenantConn,
    path: web::Path<i32>,
    body: web::Json<SetGroupMembersRequest>,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;

    let claims = match req.extensions().get::<Claims>() {
        Some(c) => c.clone(),
        None => return Err(ApiError::Unauthorized("Authentication required".into())),
    };
    let user_uuid = match Uuid::parse_str(&claims.sub) {
        Ok(u) => u,
        Err(_) => return Err(ApiError::Internal("Invalid user UUID".into())),
    };

    let created_by = Some(user_uuid);
    let group_id = path.into_inner();
    let member_uuids = body.member_uuids.clone();

    let outcome = tc.run(|conn| {
        let group = match repository::groups::get_group_by_id(conn, group_id) {
            Ok(g) => g,
            Err(Error::NotFound) => return Ok(SetMembersOutcome::NotFound),
            Err(e) => return Err(e),
        };

        if group.external_source.is_some() {
            return Ok(SetMembersOutcome::ExternallyManaged);
        }
        // Members hold a seat here: accounts are shared across workspaces, so
        // a uuid alone could name anyone in the deployment.
        for member in &member_uuids {
            if !crate::repository::directory::is_active_member_here(conn, *member)? {
                return Ok(SetMembersOutcome::UnknownUser);
            }
        }

        repository::groups::set_group_members(conn, group_id, member_uuids, created_by)?;
        let updated = repository::groups::get_group_with_members(conn, group_id)?;
        Ok::<_, diesel::result::Error>(SetMembersOutcome::Ok(updated))
    });

    match outcome {
        Ok(SetMembersOutcome::Ok(g)) => Ok(HttpResponse::Ok().json(g)),
        Ok(SetMembersOutcome::NotFound) => Err(ApiError::NotFoundMsg("Group not found".into())),
        Ok(SetMembersOutcome::ExternallyManaged) => Err(ApiError::BadRequest("Cannot modify membership: This group is synced from an external source. Membership is managed externally and updated during sync.".into())),
        Ok(SetMembersOutcome::UnknownUser) => Err(ApiError::BadRequest("Unknown user".into())),
        Err(_) => Err(ApiError::Internal("Failed to set group members".into())),
    }
}

/// Get groups for a specific user: themselves, or an admin of this workspace.
/// Groups are per workspace, so the read is the workspace's own.
pub async fn get_user_groups(
    req: HttpRequest,
    mut tc: TenantConn,
    path: web::Path<String>,
) -> impl Responder {
    let user_uuid_str = path.into_inner();

    let user_uuid = match Uuid::parse_str(&user_uuid_str) {
        Ok(uuid) => uuid,
        Err(_) => return errors::bad_request("Invalid user UUID"),
    };

    // Allow self-access or admin access
    let claims = match req.extensions().get::<Claims>() {
        Some(claims) => claims.clone(),
        None => return errors::unauthorized("Authentication required"),
    };

    if claims.sub != user_uuid_str && require_workspace_role(&req, WorkspaceRole::Admin).is_err() {
        return errors::forbidden("Not authorized to access this resource");
    }

    match tc.run(|conn| repository::groups::get_groups_for_user(conn, &user_uuid)) {
        Ok(groups) => HttpResponse::Ok().json(groups),
        Err(_) => errors::internal("Failed to get user groups"),
    }
}

/// Request body for setting user's groups
#[derive(Debug, Deserialize)]
pub struct SetUserGroupsRequest {
    pub group_ids: Vec<i32>,
}

/// Set groups for a specific user (replaces existing memberships)
pub async fn set_user_groups(
    req: HttpRequest,
    mut tc: TenantConn,
    path: web::Path<String>,
    body: web::Json<SetUserGroupsRequest>,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;

    let claims = match req.extensions().get::<Claims>() {
        Some(c) => c.clone(),
        None => return Err(ApiError::Unauthorized("Authentication required".into())),
    };
    let actor_uuid = match Uuid::parse_str(&claims.sub) {
        Ok(u) => u,
        Err(_) => return Err(ApiError::Internal("Invalid user UUID".into())),
    };

    let created_by = Some(actor_uuid);
    let user_uuid = match Uuid::parse_str(&path.into_inner()) {
        Ok(uuid) => uuid,
        Err(_) => return Err(ApiError::BadRequest("Invalid user UUID".into())),
    };

    let group_ids = body.group_ids.clone();

    let result = tc.run(|conn| {
        // Joining a group takes a seat here; clearing a former member's
        // groups doesn't.
        if !group_ids.is_empty()
            && !crate::repository::directory::is_active_member_here(conn, user_uuid)?
        {
            return Ok(None);
        }
        repository::groups::set_user_groups(conn, user_uuid, group_ids, created_by)?;
        let updated = repository::groups::get_groups_for_user(conn, &user_uuid)?;
        Ok::<_, diesel::result::Error>(Some(updated))
    });

    match result {
        Ok(Some(groups)) => Ok(HttpResponse::Ok().json(groups)),
        Ok(None) => Err(ApiError::BadRequest("Unknown user".into())),
        Err(_) => Err(ApiError::Internal("Failed to set user groups".into())),
    }
}

// ============================================================================
// Group Includes (Composite Groups) Endpoints
// ============================================================================

/// Get included (child) groups for a parent group
pub async fn get_group_includes(
    req: HttpRequest,
    mut tc: TenantConn,
    path: web::Path<i32>,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;

    let group_id = path.into_inner();

    match tc.run(|conn| repository::groups::get_included_groups(conn, group_id)) {
        Ok(groups) => Ok(HttpResponse::Ok().json(groups)),
        Err(e) => match e {
            Error::NotFound => Err(ApiError::NotFoundMsg("Group not found".into())),
            _ => Err(ApiError::Internal("Failed to get group includes".into())),
        },
    }
}

/// Request body for setting group includes
#[derive(Debug, Deserialize)]
pub struct SetGroupIncludesRequest {
    pub child_group_ids: Vec<i32>,
}

/// Outcome of set_group_includes so HttpResponse branches stay outside the txn closure.
enum SetIncludesOutcome {
    Ok(crate::models::GroupDetails),
    NotFound,
    CheckViolation(String),
}

/// Set included groups for a parent group (replaces existing includes)
pub async fn set_group_includes(
    req: HttpRequest,
    mut tc: TenantConn,
    path: web::Path<i32>,
    body: web::Json<SetGroupIncludesRequest>,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;

    let claims = match req.extensions().get::<Claims>() {
        Some(c) => c.clone(),
        None => return Err(ApiError::Unauthorized("Authentication required".into())),
    };
    let user_uuid = match Uuid::parse_str(&claims.sub) {
        Ok(u) => u,
        Err(_) => return Err(ApiError::Internal("Invalid user UUID".into())),
    };

    let created_by = Some(user_uuid);
    let group_id = path.into_inner();
    let child_group_ids = body.child_group_ids.clone();

    let outcome = tc.run(|conn| {
        let group = match repository::groups::get_group_by_id(conn, group_id) {
            Ok(g) => g,
            Err(Error::NotFound) => return Ok(SetIncludesOutcome::NotFound),
            Err(e) => return Err(e),
        };

        match repository::groups::set_group_includes(conn, group_id, child_group_ids, created_by) {
            Ok(_) => {}
            Err(Error::DatabaseError(diesel::result::DatabaseErrorKind::CheckViolation, info)) => {
                return Ok(SetIncludesOutcome::CheckViolation(
                    info.message().to_string(),
                ));
            }
            Err(e) => return Err(e),
        }

        let details = repository::groups::get_group_details(conn, &group.uuid)?;
        Ok::<_, diesel::result::Error>(SetIncludesOutcome::Ok(details))
    });

    match outcome {
        Ok(SetIncludesOutcome::Ok(d)) => Ok(HttpResponse::Ok().json(d)),
        Ok(SetIncludesOutcome::NotFound) => Err(ApiError::NotFoundMsg("Group not found".into())),
        Ok(SetIncludesOutcome::CheckViolation(msg)) => Ok(errors::bad_request_with_code(
            msg,
            "backend-error-validation",
        )),
        Err(_) => Err(ApiError::Internal("Failed to set group includes".into())),
    }
}

// ============================================================================
// Asset-Group Membership Endpoints
// ============================================================================

/// Request body for setting group devices
#[derive(Debug, Deserialize)]
pub struct SetGroupDevicesRequest {
    pub device_ids: Vec<i32>,
}

/// Outcome of set_group_devices so HttpResponse branches stay outside the txn closure.
enum SetDevicesOutcome {
    Ok(crate::models::GroupDetails),
    NotFound,
    ExternallyManaged,
}

/// Set devices of a group (replaces existing manually-added devices, preserves synced ones)
/// Note: Externally synced groups (e.g., from Microsoft) cannot have their device membership modified
pub async fn set_group_devices(
    req: HttpRequest,
    mut tc: TenantConn,
    path: web::Path<i32>,
    body: web::Json<SetGroupDevicesRequest>,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;

    let claims = match req.extensions().get::<Claims>() {
        Some(c) => c.clone(),
        None => return Err(ApiError::Unauthorized("Authentication required".into())),
    };
    let user_uuid = match Uuid::parse_str(&claims.sub) {
        Ok(u) => u,
        Err(_) => return Err(ApiError::Internal("Invalid user UUID".into())),
    };

    let created_by = Some(user_uuid);
    let group_id = path.into_inner();
    let device_ids = body.device_ids.clone();

    let outcome = tc.run(|conn| {
        let group = match repository::groups::get_group_by_id(conn, group_id) {
            Ok(g) => g,
            Err(Error::NotFound) => return Ok(SetDevicesOutcome::NotFound),
            Err(e) => return Err(e),
        };

        if group.external_source.is_some() {
            return Ok(SetDevicesOutcome::ExternallyManaged);
        }

        repository::groups::set_group_devices(conn, group_id, device_ids, created_by)?;
        let details = repository::groups::get_group_details(conn, &group.uuid)?;
        Ok::<_, diesel::result::Error>(SetDevicesOutcome::Ok(details))
    });

    match outcome {
        Ok(SetDevicesOutcome::Ok(d)) => Ok(HttpResponse::Ok().json(d)),
        Ok(SetDevicesOutcome::NotFound) => Err(ApiError::NotFoundMsg("Group not found".into())),
        Ok(SetDevicesOutcome::ExternallyManaged) => Err(ApiError::BadRequest("Cannot modify membership: This group is synced from an external source. Asset membership is managed externally and updated during sync.".into())),
        Err(_) => Err(ApiError::Internal("Failed to set group devices".into())),
    }
}

#[cfg(test)]
mod tests {
    //! Permission-boundary tests. Group membership drives visibility
    //! of restricted categories + documentation, so unauthorised
    //! changes to groups would silently widen access elsewhere.
    use super::*;
    use crate::test_helpers::{claims_for, setup_test_pool};
    use actix_web::test as actix_test;
    use actix_web::{http::StatusCode, web, App, HttpMessage};

    fn test_app(
        pool: crate::db::Pool,
    ) -> App<
        impl actix_web::dev::ServiceFactory<
            actix_web::dev::ServiceRequest,
            Config = (),
            Response = actix_web::dev::ServiceResponse<impl actix_web::body::MessageBody>,
            Error = actix_web::Error,
            InitError = (),
        >,
    > {
        App::new()
            .app_data(web::Data::new(pool))
            .route("/admin/groups", web::get().to(get_all_groups))
            .route("/admin/groups/{id}", web::delete().to(delete_group))
    }

    #[actix_web::test]
    async fn list_requires_authentication() {
        let pool = setup_test_pool();
        let app = actix_test::init_service(test_app(pool)).await;
        let req = actix_test::TestRequest::get()
            .uri("/admin/groups")
            .to_request();
        let resp = actix_test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    }

    #[actix_web::test]
    async fn list_rejects_user_role() {
        let pool = setup_test_pool();
        let claims = claims_for(&pool, "user");
        let app = actix_test::init_service(test_app(pool.clone())).await;
        let req = actix_test::TestRequest::get()
            .uri("/admin/groups")
            .to_request();
        req.extensions_mut().insert(claims);
        let resp = actix_test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);
    }

    #[actix_web::test]
    async fn delete_rejects_user_role() {
        let pool = setup_test_pool();
        let claims = claims_for(&pool, "user");
        let app = actix_test::init_service(test_app(pool.clone())).await;
        let req = actix_test::TestRequest::delete()
            .uri("/admin/groups/1")
            .to_request();
        req.extensions_mut().insert(claims);
        let resp = actix_test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);
    }
}
