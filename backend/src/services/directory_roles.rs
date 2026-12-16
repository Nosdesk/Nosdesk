//! Directory group -> workspace-role mapping, shared by LDAP and Microsoft Graph.
//!
//! OPT-IN: a no-op unless role mappings are configured. When they are, the
//! directory is AUTHORITATIVE for role: each governed user's role becomes the
//! highest mapped role among their groups, or `member` if none match. A user
//! removed from a mapped group is downgraded on the next sync.
//!
//! Guard rails, so a misconfigured mapping can't lock anyone out:
//!   * only users WITH an identity from that directory are governed, so a
//!     locally-created admin is never touched;
//!   * an `owner` is never altered, and the directory never grants owner;
//!   * `update_membership_role`'s own last-owner guard is a second backstop.
//!
//! Runs after a COMPLETE group sync, so a failed or partial sync can't apply
//! roles from stale memberships. A group that is deleted or renamed in the
//! directory stops granting its role on the next sync.
//!
//! A rule names a group by its key in that directory: LDAP by common name
//! (case-insensitive), Microsoft Graph by Entra object ID (immutable). Membership
//! is flat, so nested groups are not expanded: map leaf groups.

use serde_json::Value;
use tracing::{info, warn};

use crate::db::DbConnection;
use crate::models::{Group, WorkspaceRole};
use crate::repository::workspaces::UpdateMembershipRoleResult;
use crate::repository::{groups as groups_repo, user_auth_identities, workspaces};

/// Which directory a mapping reads. Its tag names the identities and groups
/// the directory sync writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectorySource {
    Ldap,
    Microsoft,
}

impl DirectorySource {
    /// The tag on the directory's identities (`provider_type`) and groups
    /// (`external_source`).
    pub fn tag(self) -> &'static str {
        match self {
            Self::Ldap => "ldap",
            Self::Microsoft => "microsoft",
        }
    }

    /// The field of a rule that names a group in this directory.
    fn rule_field(self) -> &'static str {
        match self {
            Self::Ldap => "group",
            Self::Microsoft => "group_id",
        }
    }

    /// The directory's key for a synced group, matched against rules.
    fn group_key(self, group: &Group) -> Option<&str> {
        match self {
            Self::Ldap => Some(group.name.as_str()),
            Self::Microsoft => group.external_id.as_deref(),
        }
    }
}

#[derive(Debug, Default, Clone, serde::Serialize)]
pub struct RoleMapStats {
    /// Directory users evaluated.
    pub evaluated: usize,
    /// Roles actually changed.
    pub changed: usize,
    /// Users skipped because they're an owner.
    pub skipped_owner: usize,
    /// Per-user failures (e.g. seat limit reached on a promotion).
    pub errors: usize,
}

struct RoleRule {
    /// Lowercased group key (see `DirectorySource::rule_field`).
    key: String,
    role: WorkspaceRole,
}

/// Parses a rule list. `None` when no usable rule is present, so the mapping is off.
fn parse_rules(source: DirectorySource, rules: &Value) -> Option<Vec<RoleRule>> {
    let parsed: Vec<RoleRule> = rules
        .as_array()?
        .iter()
        .filter_map(|m| {
            let key = m.get(source.rule_field())?.as_str()?.trim().to_lowercase();
            let role = WorkspaceRole::from_db(m.get("role")?.as_str()?);
            // The directory never mints owners. validate_role_mappings rejects
            // this at write; drop it here too, for a row written directly.
            if role == WorkspaceRole::Owner {
                warn!(key, "directory role mapping: ignoring an 'owner' rule");
                return None;
            }
            (!key.is_empty()).then_some(RoleRule { key, role })
        })
        .collect();
    (!parsed.is_empty()).then_some(parsed)
}

/// The role for a user given their group keys: the highest mapped role among
/// matches (case-insensitive), else `member`.
fn role_for(rules: &[RoleRule], group_keys: &[String]) -> WorkspaceRole {
    let lower: Vec<String> = group_keys.iter().map(|k| k.to_lowercase()).collect();
    rules
        .iter()
        .filter(|r| lower.contains(&r.key))
        .map(|r| r.role)
        .max()
        .unwrap_or(WorkspaceRole::Member)
}

/// Checks a mapping list before it is saved: each rule names a group, and the
/// role is member, agent or admin. The directory never grants owner.
pub fn validate_role_mappings(source: DirectorySource, rules: &Value) -> Result<(), String> {
    let Some(list) = rules.as_array() else {
        return Err("role_mappings must be a list".into());
    };
    let field = source.rule_field();
    for rule in list {
        let key = rule.get(field).and_then(Value::as_str).unwrap_or("");
        if key.trim().is_empty() {
            return Err(format!("each role mapping needs a {field}"));
        }
        let role = rule.get("role").and_then(Value::as_str).unwrap_or("");
        if !matches!(role, "member" | "agent" | "admin") {
            return Err(format!(
                "role_mappings role must be one of member/agent/admin (the directory cannot \
                 mint owners), got '{role}'"
            ));
        }
    }
    Ok(())
}

/// Applies the mapping to every governed user in the workspace. No-op when no
/// usable rule is set. `conn` MUST be pinned to the workspace.
pub fn apply_role_mappings(
    conn: &mut DbConnection,
    source: DirectorySource,
    rules: &Value,
    workspace_id: i32,
) -> diesel::QueryResult<RoleMapStats> {
    let Some(rules) = parse_rules(source, rules) else {
        return Ok(RoleMapStats::default());
    };

    let mut stats = RoleMapStats::default();
    for user_uuid in user_auth_identities::directory_user_uuids(conn, workspace_id, source.tag())? {
        stats.evaluated += 1;

        let current = workspaces::get_membership_role(conn, workspace_id, user_uuid)?;
        // Owner is a deliberate, manual role: never directory-managed.
        if current.as_deref() == Some("owner") {
            stats.skipped_owner += 1;
            continue;
        }

        // Only LIVE groups from this directory count, so a group deleted or
        // renamed in the directory stops granting its role.
        let group_keys: Vec<String> =
            match groups_repo::get_synced_groups_for_user(conn, &user_uuid, source.tag()) {
                Ok(groups) => groups
                    .iter()
                    .filter_map(|g| source.group_key(g).map(str::to_string))
                    .collect(),
                Err(e) => {
                    warn!(error = %e, %user_uuid, "directory role mapping: load groups failed");
                    stats.errors += 1;
                    continue;
                }
            };
        let target = role_for(&rules, &group_keys);
        if current.as_deref() == Some(target.as_str()) {
            continue; // already correct; skip the write (no audit churn)
        }

        match workspaces::update_membership_role(
            conn,
            workspace_id,
            user_uuid,
            target.as_str(),
            // Unattended: a directory sync has nobody to answer "address in
            // use". In hosted a staff seat is control-plane-owned, so the gate
            // refuses the write (defense in depth; both directories are
            // self-hosted only).
            workspaces::SeatWriteAuthority::Unattended,
        ) {
            Ok(UpdateMembershipRoleResult::Updated(_)) => {
                info!(%user_uuid, role = target.as_str(), source = source.tag(), "directory role mapping applied");
                stats.changed += 1;
            }
            Ok(UpdateMembershipRoleResult::ExternallyManaged) => {
                tracing::debug!(%user_uuid, role = target.as_str(), "directory role mapping: staff seat is control-plane-managed in hosted, skipping");
            }
            // Not a member (shouldn't happen for a synced user) / would orphan
            // the last owner: leave it, don't fail the run.
            Ok(_) => {}
            Err(e) if workspaces::is_seat_limit_violation(&e) => {
                warn!(%user_uuid, role = target.as_str(), "directory role mapping: seat limit reached, role not raised");
                stats.errors += 1;
            }
            Err(e) => {
                warn!(error = %e, %user_uuid, "directory role mapping: update failed");
                stats.errors += 1;
            }
        }
    }
    Ok(stats)
}

/// How a mapping would move one user's role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RoleChange {
    Promoted,
    Demoted,
    Unchanged,
}

/// Compares a user's current role with the role the mapping would give them.
/// A user with no membership is left alone, as in `apply_role_mappings`.
fn classify_change(current: Option<&str>, target: WorkspaceRole) -> RoleChange {
    let Some(current) = current else {
        return RoleChange::Unchanged;
    };
    match WorkspaceRole::from_db(current).cmp(&target) {
        std::cmp::Ordering::Less => RoleChange::Promoted,
        std::cmp::Ordering::Greater => RoleChange::Demoted,
        std::cmp::Ordering::Equal => RoleChange::Unchanged,
    }
}

/// Governed users per role once the mapping is applied. Owners are not counted:
/// the directory never changes them.
#[derive(Debug, Default, Clone, serde::Serialize)]
pub struct RoleCounts {
    pub admin: usize,
    pub agent: usize,
    pub member: usize,
}

/// What the saved mapping would do if a sync ran now. Nothing is written.
#[derive(Debug, Default, Clone, serde::Serialize)]
pub struct RolePreviewStats {
    /// Directory users evaluated.
    pub evaluated: usize,
    pub promoted: usize,
    pub demoted: usize,
    pub unchanged: usize,
    /// Users skipped because they're an owner.
    pub skipped_owner: usize,
    /// Roles the evaluated, non-owner users would hold after the sync.
    pub resulting: RoleCounts,
    /// Directory users in each rule's group, keyed by the lowercased group key
    /// (the rule's `group_id` for Microsoft Graph).
    pub group_members: std::collections::HashMap<String, usize>,
}

/// Dry run of `apply_role_mappings`: the same users, groups and role logic, with
/// no writes. `None` when no usable rule is set, so the mapping is off.
/// `conn` MUST be pinned to the workspace.
pub fn preview_role_mappings(
    conn: &mut DbConnection,
    source: DirectorySource,
    rules: &Value,
    workspace_id: i32,
) -> diesel::QueryResult<Option<RolePreviewStats>> {
    let Some(rules) = parse_rules(source, rules) else {
        return Ok(None);
    };

    let mut stats = RolePreviewStats::default();
    for rule in &rules {
        stats.group_members.entry(rule.key.clone()).or_insert(0);
    }
    for user_uuid in user_auth_identities::directory_user_uuids(conn, workspace_id, source.tag())? {
        stats.evaluated += 1;

        let current = workspaces::get_membership_role(conn, workspace_id, user_uuid)?;
        let group_keys: Vec<String> =
            groups_repo::get_synced_groups_for_user(conn, &user_uuid, source.tag())?
                .iter()
                .filter_map(|g| source.group_key(g).map(str::to_string))
                .collect();
        let lower: Vec<String> = group_keys.iter().map(|k| k.to_lowercase()).collect();
        for count in stats
            .group_members
            .iter_mut()
            .filter(|(key, _)| lower.contains(key))
            .map(|(_, count)| count)
        {
            *count += 1;
        }

        if current.as_deref() == Some("owner") {
            stats.skipped_owner += 1;
            continue;
        }
        let target = role_for(&rules, &group_keys);
        match target {
            WorkspaceRole::Admin => stats.resulting.admin += 1,
            WorkspaceRole::Agent => stats.resulting.agent += 1,
            _ => stats.resulting.member += 1,
        }
        match classify_change(current.as_deref(), target) {
            RoleChange::Promoted => stats.promoted += 1,
            RoleChange::Demoted => stats.demoted += 1,
            RoleChange::Unchanged => stats.unchanged += 1,
        }
    }
    Ok(Some(stats))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_higher_target_is_a_promotion_and_a_lower_one_a_demotion() {
        assert_eq!(
            classify_change(Some("member"), WorkspaceRole::Agent),
            RoleChange::Promoted
        );
        assert_eq!(
            classify_change(Some("agent"), WorkspaceRole::Admin),
            RoleChange::Promoted
        );
        assert_eq!(
            classify_change(Some("admin"), WorkspaceRole::Member),
            RoleChange::Demoted
        );
        assert_eq!(
            classify_change(Some("agent"), WorkspaceRole::Agent),
            RoleChange::Unchanged
        );
    }

    #[test]
    fn a_user_without_a_membership_is_left_alone() {
        assert_eq!(
            classify_change(None, WorkspaceRole::Admin),
            RoleChange::Unchanged
        );
    }

    fn rules(source: DirectorySource, v: Value) -> Vec<RoleRule> {
        parse_rules(source, &v).expect("configured")
    }

    #[test]
    fn empty_or_unusable_rules_are_off() {
        assert!(parse_rules(DirectorySource::Ldap, &json!([])).is_none());
        assert!(parse_rules(
            DirectorySource::Ldap,
            &json!([{ "group": "", "role": "admin" }])
        )
        .is_none());
        assert!(parse_rules(DirectorySource::Ldap, &json!({ "group": "X" })).is_none());
    }

    #[test]
    fn highest_matching_role_wins() {
        let r = rules(
            DirectorySource::Ldap,
            json!([
                { "group": "Agents", "role": "agent" },
                { "group": "Helpdesk-Admins", "role": "admin" },
            ]),
        );
        assert_eq!(
            role_for(&r, &["Agents".into(), "Helpdesk-Admins".into()]),
            WorkspaceRole::Admin
        );
        assert_eq!(role_for(&r, &["agents".into()]), WorkspaceRole::Agent);
        assert_eq!(role_for(&r, &["Random".into()]), WorkspaceRole::Member);
    }

    #[test]
    fn graph_rules_match_the_object_id() {
        let r = rules(
            DirectorySource::Microsoft,
            json!([{ "group_id": "8F3C-AAA", "group_name": "Helpdesk", "role": "admin" }]),
        );
        assert_eq!(role_for(&r, &["8f3c-aaa".into()]), WorkspaceRole::Admin);
        // A group with the same display name but another ID does not match.
        assert_eq!(role_for(&r, &["Helpdesk".into()]), WorkspaceRole::Member);
    }

    #[test]
    fn owner_rules_are_ignored() {
        let r = rules(
            DirectorySource::Ldap,
            json!([
                { "group": "Admins", "role": "admin" },
                { "group": "Bosses", "role": "owner" },
            ]),
        );
        assert_eq!(role_for(&r, &["Bosses".into()]), WorkspaceRole::Member);
        assert_eq!(role_for(&r, &["Admins".into()]), WorkspaceRole::Admin);
    }

    #[test]
    fn validation_rejects_owner_and_missing_keys() {
        let ok = json!([{ "group": "Admins", "role": "admin" }]);
        assert!(validate_role_mappings(DirectorySource::Ldap, &ok).is_ok());
        let owner = json!([{ "group": "Bosses", "role": "owner" }]);
        assert!(validate_role_mappings(DirectorySource::Ldap, &owner).is_err());
        let no_key = json!([{ "group_id": "x", "role": "admin" }]);
        assert!(validate_role_mappings(DirectorySource::Ldap, &no_key).is_err());
        let graph = json!([{ "group_id": "x", "role": "agent" }]);
        assert!(validate_role_mappings(DirectorySource::Microsoft, &graph).is_ok());
    }
}
