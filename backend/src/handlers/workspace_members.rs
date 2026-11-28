//! Tenant-facing workspace member management.
//!
//! Mounted under `/api/workspace/members` (note: singular, no id in the
//! path). Every operation acts on the request's resolved
//! [`WorkspaceContext`] workspace, never an id from the path or body, so
//! a workspace admin can only ever manage their OWN workspace — there is
//! no id to point at someone else's. This is the deliberate difference
//! from the operator console at `/api/admin/workspaces/{id}/members`
//! (platform-admin, cross-tenant): re-gating those `{id}` routes on
//! workspace role would be unsafe, because `require_workspace_role`
//! resolves the caller's role in the CONTEXT workspace, not the path id.
//!
//! Authorization is tiered above the repository's last-owner guard:
//! owners may manage every role (including other owners); admins may only
//! manage agents and members, and may only assign agent/member. So an
//! admin can neither touch another admin/owner nor escalate anyone (or
//! themselves) to admin/owner. Inviting brand-new people is a separate
//! path (`POST /api/users`, already workspace-admin gated).
//!
//! Writes run under a BYPASSRLS actor context (like the operator
//! handlers). `workspace_members` has row-level security keyed on the
//! pinned workspace, so safety comes from the gate plus pinning every
//! write to `WorkspaceContext.workspace_id`.

use std::sync::Arc;

use actix_web::{web, HttpRequest, HttpResponse};
use serde::{Deserialize, Serialize};
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::db::Pool;
use crate::errors::{self, ApiError};
use crate::extractors::WorkspaceContext;
use crate::models::{Claims, WorkspaceMember, WorkspaceRole};
use crate::repository::workspaces::{self, UpdateMembershipRoleResult};
use crate::services::search::{indexing_tasks, SearchService};
use crate::sync::actor::ActorContext;
use crate::sync::session::with_actor_bypass_context;
use crate::utils::rbac;

#[derive(Debug, Serialize)]
struct MemberView {
    user_uuid: Uuid,
    role: String,
    invited_at: chrono::DateTime<chrono::Utc>,
    accepted_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl From<WorkspaceMember> for MemberView {
    fn from(m: WorkspaceMember) -> Self {
        Self {
            user_uuid: m.user_uuid,
            role: m.role,
            invited_at: m.invited_at,
            accepted_at: m.accepted_at,
        }
    }
}

/// Tiered authorization: which target roles a caller may act on. Owners
/// manage everyone; admins manage only roles strictly below admin
/// (agent, member). The last-owner guard in the repository still applies
/// on top of this for owners.
pub fn can_manage(caller: WorkspaceRole, target_current: WorkspaceRole) -> bool {
    match caller {
        WorkspaceRole::Owner => true,
        WorkspaceRole::Admin => target_current < WorkspaceRole::Admin,
        _ => false,
    }
}

/// Which roles a caller may assign. Same tier: an admin can only set
/// agent/member, never grant admin/owner (no self- or peer-escalation).
pub fn can_assign(caller: WorkspaceRole, new_role: WorkspaceRole) -> bool {
    match caller {
        WorkspaceRole::Owner => true,
        WorkspaceRole::Admin => new_role < WorkspaceRole::Admin,
        _ => false,
    }
}

fn parse_role(role: &str) -> Option<WorkspaceRole> {
    match role {
        "owner" => Some(WorkspaceRole::Owner),
        "admin" => Some(WorkspaceRole::Admin),
        "agent" => Some(WorkspaceRole::Agent),
        "member" => Some(WorkspaceRole::Member),
        _ => None,
    }
}

/// Refusal for a role the caller's tier can't assign or manage. The user
/// importer and the add-user API give the same answer.
pub const FORBIDDEN_TIER_MESSAGE: &str =
    "You can only manage members and agents; managing admins or owners requires the owner role";

/// Refusal for demoting a workspace's only owner.
pub const LAST_OWNER_MESSAGE: &str = "cannot demote the only owner; promote another member first";

/// Refusal when a promotion would exceed the workspace's seat limit.
pub const SEAT_LIMIT_MESSAGE: &str =
    "This workspace has reached its seat limit. Contact support to add more seats.";

/// 403 with [`FORBIDDEN_TIER_MESSAGE`], also returned by the add-user API.
pub fn forbidden_tier() -> HttpResponse {
    errors::forbidden(FORBIDDEN_TIER_MESSAGE)
}

/// Actor context for a membership write, attributed to the calling
/// admin + their workspace. The `tr_audit_workspace_members` trigger
/// reads `app.actor_uuid` from this, so the audit_log row records WHO
/// changed the membership. Post-auth `claims.sub` is always a valid
/// uuid; the fallback keeps the workspace pinned if it somehow isn't.
fn caller_actor(claims: &Claims, workspace_id: i32) -> ActorContext {
    match Uuid::parse_str(&claims.sub) {
        Ok(uuid) => ActorContext::user_at_workspace(uuid, workspace_id),
        Err(_) => ActorContext::system("workspace:members").with_workspace(workspace_id),
    }
}

/// `GET /api/workspace/members` — list members of the caller's workspace.
pub async fn list_members(
    req: HttpRequest,
    pool: web::Data<Pool>,
    ctx: WorkspaceContext,
) -> Result<HttpResponse, ApiError> {
    rbac::require_workspace_role(&req, WorkspaceRole::Admin)?;
    let mut conn = match pool.get() {
        Ok(c) => c,
        Err(e) => {
            error!(error = ?e, "workspace members: pool exhausted");
            return Err(ApiError::Internal("Database connection failed".into()));
        }
    };
    let actor = ActorContext::system("workspace:members:list").with_workspace(ctx.workspace_id);
    // elevated-in-workspace: shares the operator console's membership functions; every read here
    // names ctx.workspace_id, behind the admin gate above.
    let result = with_actor_bypass_context::<_, diesel::result::Error>(&mut conn, &actor, |conn| {
        workspaces::list_workspace_members(conn, ctx.workspace_id)
    });
    match result {
        Ok(rows) => {
            let body: Vec<MemberView> = rows.into_iter().map(Into::into).collect();
            Ok(HttpResponse::Ok().json(body))
        }
        Err(e) => {
            error!(error = ?e, workspace_id = ctx.workspace_id, "workspace members list failed");
            Err(ApiError::Internal("Failed to list members".into()))
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdateRoleRequest {
    pub role: String,
}

/// Outcome of a manage operation, carried out of the bypass transaction
/// so the HTTP mapping happens outside the closure (which can only
/// return `diesel::Error`).
enum ManageOutcome {
    NotFound,
    Forbidden,
    LastOwner,
    UpdatedRole(WorkspaceMember),
    Removed,
    /// The target is a control-plane-owned staff seat in hosted mode; the
    /// product must not mutate it locally. Hand off to the control plane.
    ExternallyManaged,
}

/// `PATCH /api/workspace/members/{user_uuid}` — change a member's role.
pub async fn update_member_role(
    req: HttpRequest,
    pool: web::Data<Pool>,
    ctx: WorkspaceContext,
    path: web::Path<Uuid>,
    body: web::Json<UpdateRoleRequest>,
) -> Result<HttpResponse, ApiError> {
    let (caller, caller_role) = rbac::require_workspace_role_detailed(&req, WorkspaceRole::Admin)?;
    let target = path.into_inner();
    let Some(new_role) = parse_role(&body.into_inner().role) else {
        return Err(ApiError::BadRequest(
            "role must be one of: owner, admin, agent, member".into(),
        ));
    };

    // Reject an assignment the caller's tier can't grant before touching
    // the DB (also re-checked against the target's current role inside
    // the transaction so the two checks can't race).
    if !can_assign(caller_role, new_role) {
        return Ok(forbidden_tier());
    }

    let mut conn = match pool.get() {
        Ok(c) => c,
        Err(e) => {
            error!(error = ?e, "workspace members: pool exhausted");
            return Err(ApiError::Internal("Database connection failed".into()));
        }
    };
    let actor = caller_actor(&caller, ctx.workspace_id);
    // elevated-in-workspace: shares the operator console's membership functions; every read and
    // write here names ctx.workspace_id, behind the gates above.
    let outcome =
        with_actor_bypass_context::<_, diesel::result::Error>(&mut conn, &actor, |conn| {
            let Some(existing) = workspaces::membership(conn, ctx.workspace_id, target)? else {
                return Ok(ManageOutcome::NotFound);
            };
            if !can_manage(caller_role, WorkspaceRole::from_db(&existing.role)) {
                return Ok(ManageOutcome::Forbidden);
            }
            // Product-authority write: the repo refuses a staff seat (or a
            // promotion into one) in hosted, so the product can't desync the
            // projection.
            match workspaces::update_membership_role(
                conn,
                ctx.workspace_id,
                target,
                new_role.as_str(),
                workspaces::SeatWriteAuthority::Product,
            )? {
                UpdateMembershipRoleResult::Updated(m) => {
                    // A staff seat granted is an account event: the person's
                    // address becomes their held sign-in identifier, or the
                    // change fails as "address in use" (D2).
                    if !workspaces::admits_agent_surface(&existing.role) {
                        crate::repository::addresses::claim_staff_seat(conn, target, &m.role)?;
                    }
                    Ok(ManageOutcome::UpdatedRole(m))
                }
                UpdateMembershipRoleResult::NotFound => Ok(ManageOutcome::NotFound),
                UpdateMembershipRoleResult::LastOwner => Ok(ManageOutcome::LastOwner),
                UpdateMembershipRoleResult::ExternallyManaged => {
                    Ok(ManageOutcome::ExternallyManaged)
                }
            }
        });

    match outcome {
        Ok(ManageOutcome::UpdatedRole(m)) => {
            info!(workspace_id = ctx.workspace_id, %target, role = %new_role.as_str(), "workspace member role updated");
            Ok(HttpResponse::Ok().json(MemberView::from(m)))
        }
        Ok(ManageOutcome::Forbidden) => Ok(forbidden_tier()),
        Ok(ManageOutcome::NotFound) => Err(ApiError::NotFoundMsg(format!(
            "user {target} is not a member of this workspace"
        ))),
        Ok(ManageOutcome::LastOwner) => {
            Ok(errors::conflict_with_code(LAST_OWNER_MESSAGE, "last_owner"))
        }
        Ok(ManageOutcome::ExternallyManaged) => Ok(errors::externally_managed()),
        Ok(ManageOutcome::Removed) => {
            // Unreachable in the update path.
            Err(ApiError::Internal("Inconsistent membership state".into()))
        }
        Err(e) if workspaces::is_seat_limit_violation(&e) => {
            warn!(workspace_id = ctx.workspace_id, %target, "promotion blocked by workspace seat limit");
            Ok(errors::forbidden_with_code(
                SEAT_LIMIT_MESSAGE,
                "seat_limit_reached",
            ))
        }
        Err(e) => {
            error!(error = ?e, workspace_id = ctx.workspace_id, %target, "workspace member role update failed");
            Err(ApiError::Internal("Failed to update member role".into()))
        }
    }
}

/// `DELETE /api/workspace/members/{user_uuid}` — remove a member.
pub async fn remove_member(
    req: HttpRequest,
    pool: web::Data<Pool>,
    ctx: WorkspaceContext,
    path: web::Path<Uuid>,
    // Best-effort search reindex so the removed workspace tag drops off
    // the user's search doc; optional so tests need not wire it.
    search_service: Option<web::Data<Arc<SearchService>>>,
) -> Result<HttpResponse, ApiError> {
    let (caller, caller_role) = rbac::require_workspace_role_detailed(&req, WorkspaceRole::Admin)?;
    let target = path.into_inner();

    let mut conn = match pool.get() {
        Ok(c) => c,
        Err(e) => {
            error!(error = ?e, "workspace members: pool exhausted");
            return Err(ApiError::Internal("Database connection failed".into()));
        }
    };
    let actor = caller_actor(&caller, ctx.workspace_id);
    // elevated-in-workspace: shares the operator console's membership functions; every read and
    // write here names ctx.workspace_id, behind the gates above.
    let outcome =
        with_actor_bypass_context::<_, diesel::result::Error>(&mut conn, &actor, |conn| {
            let Some(existing) = workspaces::membership(conn, ctx.workspace_id, target)? else {
                return Ok(ManageOutcome::NotFound);
            };
            if !can_manage(caller_role, WorkspaceRole::from_db(&existing.role)) {
                return Ok(ManageOutcome::Forbidden);
            }
            // Product-authority write: the repo refuses a staff seat in hosted
            // (the CP revokes seats through its own path). Since the row exists
            // (checked above), NotRemoved here means the last-owner guard fired.
            match workspaces::remove_membership(
                conn,
                ctx.workspace_id,
                target,
                workspaces::SeatWriteAuthority::Product,
            )? {
                workspaces::RemoveMembershipOutcome::Removed => Ok(ManageOutcome::Removed),
                workspaces::RemoveMembershipOutcome::NotRemoved => Ok(ManageOutcome::LastOwner),
                workspaces::RemoveMembershipOutcome::ExternallyManaged => {
                    Ok(ManageOutcome::ExternallyManaged)
                }
            }
        });

    match outcome {
        Ok(ManageOutcome::Removed) => {
            info!(workspace_id = ctx.workspace_id, %target, "workspace member removed");
            if let Some(search_service) = &search_service {
                indexing_tasks::spawn_reindex_user(search_service.get_ref().clone(), target);
            }
            Ok(HttpResponse::NoContent().finish())
        }
        Ok(ManageOutcome::Forbidden) => Ok(forbidden_tier()),
        Ok(ManageOutcome::NotFound) => Err(ApiError::NotFoundMsg(format!(
            "user {target} is not a member of this workspace"
        ))),
        Ok(ManageOutcome::LastOwner) => Ok(errors::conflict_with_code(
            "cannot remove the only owner; promote another member first",
            "last_owner",
        )),
        Ok(ManageOutcome::ExternallyManaged) => Ok(errors::externally_managed()),
        Ok(ManageOutcome::UpdatedRole(_)) => {
            // Unreachable in the remove path.
            Err(ApiError::Internal("Inconsistent membership state".into()))
        }
        Err(e) => {
            error!(error = ?e, workspace_id = ctx.workspace_id, %target, "workspace member removal failed");
            Err(ApiError::Internal("Failed to remove member".into()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use WorkspaceRole::{Admin, Agent, Member, Owner};

    #[test]
    fn owner_can_manage_every_role() {
        for target in [Owner, Admin, Agent, Member] {
            assert!(can_manage(Owner, target), "owner should manage {target:?}");
        }
    }

    #[test]
    fn owner_can_assign_every_role() {
        for role in [Owner, Admin, Agent, Member] {
            assert!(can_assign(Owner, role), "owner should assign {role:?}");
        }
    }

    #[test]
    fn admin_manages_only_agents_and_members() {
        assert!(can_manage(Admin, Agent));
        assert!(can_manage(Admin, Member));
        // An admin cannot act on peers or owners — no admin-vs-admin
        // lockout, no touching the owner.
        assert!(!can_manage(Admin, Admin));
        assert!(!can_manage(Admin, Owner));
    }

    #[test]
    fn admin_assigns_only_agent_or_member() {
        assert!(can_assign(Admin, Agent));
        assert!(can_assign(Admin, Member));
        // No self- or peer-escalation: an admin can't grant admin/owner.
        assert!(!can_assign(Admin, Admin));
        assert!(!can_assign(Admin, Owner));
    }

    #[test]
    fn sub_admin_roles_can_manage_nobody() {
        // These never pass the require_workspace_role(Admin) gate, but the
        // tier function still fails closed for them.
        for caller in [Agent, Member] {
            for target in [Owner, Admin, Agent, Member] {
                assert!(!can_manage(caller, target));
                assert!(!can_assign(caller, target));
            }
        }
    }

    #[test]
    fn parse_role_round_trips_known_values_and_rejects_others() {
        assert_eq!(parse_role("owner"), Some(Owner));
        assert_eq!(parse_role("admin"), Some(Admin));
        assert_eq!(parse_role("agent"), Some(Agent));
        assert_eq!(parse_role("member"), Some(Member));
        assert_eq!(parse_role("superuser"), None);
        assert_eq!(parse_role(""), None);
    }
}
