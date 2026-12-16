//! Admin endpoints for the Microsoft Graph group -> role mappings. Behind the
//! Graph routes, so the Graph self-hosted refusal applies here too.
//!
//! Admins pick a synced group by name. The backend resolves the group's Entra
//! object ID and stores it with the rule. The object ID never leaves the server.

use actix_web::{web, HttpResponse, Responder};
use serde::Deserialize;
use serde_json::{json, Value};
use tracing::error;

use crate::errors;
use crate::extractors::{AuthContext, TenantConn};
use crate::models::WorkspaceRole;
use crate::repository::{workspace_graph_role_mappings as graph_repo, workspace_ldap_settings};
use crate::services::directory_roles::{
    preview_role_mappings as preview_rules, validate_role_mappings, DirectorySource,
};

use super::msgraph_integration::refused_on_hosted;

/// One mapping as the admin sends it: a synced group name and a role.
#[derive(Debug, Deserialize)]
pub struct RoleMappingInput {
    pub group_name: String,
    pub role: String,
}

#[derive(Debug, Deserialize)]
pub struct RoleMappingsRequest {
    pub role_mappings: Vec<RoleMappingInput>,
}

/// GET /integrations/graph/groups: the names of the synced Graph groups, for the picker.
pub async fn get_synced_group_names(mut tc: TenantConn, auth: AuthContext) -> impl Responder {
    if let Some(refused) = refused_on_hosted() {
        return refused;
    }
    if !auth.is_workspace_admin() {
        return errors::forbidden("Only admins can view Microsoft Graph groups");
    }
    match tc.run(graph_repo::synced_group_names) {
        Ok(names) => HttpResponse::Ok().json(json!({ "groups": names })),
        Err(e) => {
            error!(error = %e, "list synced graph groups failed");
            errors::internal("Failed to load Microsoft Graph groups")
        }
    }
}

/// GET /integrations/graph/role-mappings
pub async fn get_role_mappings(mut tc: TenantConn, auth: AuthContext) -> impl Responder {
    if let Some(refused) = refused_on_hosted() {
        return refused;
    }
    if !auth.is_workspace_admin() {
        return errors::forbidden("Only admins can view Microsoft Graph role mappings");
    }
    match tc.run(graph_repo::get_role_mappings) {
        Ok(saved) => HttpResponse::Ok().json(json!({ "role_mappings": public_view(&saved) })),
        Err(e) => {
            error!(error = %e, "get graph role mappings failed");
            errors::internal("Failed to load Microsoft Graph role mappings")
        }
    }
}

/// PUT /integrations/graph/role-mappings. An empty list turns the mapping off.
pub async fn set_role_mappings(
    mut tc: TenantConn,
    auth: AuthContext,
    body: web::Json<RoleMappingsRequest>,
) -> impl Responder {
    if let Some(refused) = refused_on_hosted() {
        return refused;
    }
    if !auth.is_workspace_admin() {
        return errors::forbidden("Only admins can edit Microsoft Graph role mappings");
    }
    let inputs = body.into_inner().role_mappings;

    // One role source per workspace: LDAP and Graph must not both set roles.
    if !inputs.is_empty() {
        let ldap_maps = match tc.run(workspace_ldap_settings::get) {
            Ok(row) => row.is_some_and(|r| non_empty_list(&r.group_config["role_mappings"])),
            Err(e) => {
                error!(error = %e, "load ldap settings for graph role check failed");
                return errors::internal("Failed to load LDAP settings");
            }
        };
        if ldap_maps {
            return errors::unprocessable_entity(
                "LDAP already maps roles for this workspace. Clear its role mappings first.",
            );
        }
    }

    let stored = match resolve_inputs(&mut tc, &inputs) {
        Ok(stored) => stored,
        Err(response) => return response,
    };
    if let Err(msg) = validate_role_mappings(DirectorySource::Microsoft, &stored) {
        return errors::unprocessable_entity(msg);
    }
    if let Some(msg) = find_duplicate_group(&stored) {
        return errors::unprocessable_entity(msg);
    }

    // Granting admin is an owner decision, so an admin who is not an owner may
    // not ADD an admin mapping. The editor sends the whole list on every save,
    // so mappings already saved aren't gated: an admin can still edit the rest
    // of an owner's configuration, as with LDAP.
    if auth.workspace_role != Some(WorkspaceRole::Owner) {
        let saved = match tc.run(graph_repo::get_role_mappings) {
            Ok(saved) => saved,
            Err(e) => {
                error!(error = %e, "load graph role mappings for role check failed");
                return errors::internal("Failed to load Microsoft Graph role mappings");
            }
        };
        if let Some(name) = new_admin_group(&saved, &stored) {
            return errors::forbidden(format!(
                "Only an owner can map a group to the admin role. '{name}' is not an Admin \
                 mapping yet."
            ));
        }
    }

    match tc.run(|conn| graph_repo::set_role_mappings(conn, &stored)) {
        Ok(()) => HttpResponse::Ok().json(json!({ "role_mappings": public_view(&stored) })),
        Err(e) => {
            error!(error = %e, "set graph role mappings failed");
            errors::internal("Failed to save Microsoft Graph role mappings")
        }
    }
}

/// Turns the admin's picks into stored rules, each with its group's object ID.
/// Refuses a blank or unknown name, and a name that more than one group has.
fn resolve_inputs(tc: &mut TenantConn, inputs: &[RoleMappingInput]) -> Result<Value, HttpResponse> {
    let mut stored = Vec::with_capacity(inputs.len());
    for input in inputs {
        // Member is what everyone else gets, so a Member rule changes nothing. The
        // editor no longer offers it; one saved by an earlier version is dropped
        // here rather than left where it can't be seen or removed.
        if input.role == "member" {
            continue;
        }
        let name = input.group_name.trim();
        if name.is_empty() {
            return Err(errors::unprocessable_entity(
                "each role mapping needs a group",
            ));
        }
        let ids = match tc.run(|conn| graph_repo::synced_group_ids_named(conn, name)) {
            Ok(ids) => ids,
            Err(e) => {
                error!(error = %e, "resolve graph group name failed");
                return Err(errors::internal("Failed to look up Microsoft Graph groups"));
            }
        };
        let group_id = match ids.as_slice() {
            [only] => only.clone(),
            [] => {
                return Err(errors::unprocessable_entity(format!(
                    "no synced Microsoft Graph group is named '{name}'"
                )))
            }
            _ => {
                return Err(errors::unprocessable_entity(format!(
                    "more than one synced Microsoft Graph group is named '{name}'"
                )))
            }
        };
        stored.push(json!({
            "group_id": group_id,
            "group_name": name,
            "role": input.role,
        }));
    }
    Ok(Value::Array(stored))
}

/// The rules without their object IDs, for the admin screen.
fn public_view(stored: &Value) -> Value {
    let rules = stored.as_array().map(Vec::as_slice).unwrap_or_default();
    Value::Array(
        rules
            .iter()
            .map(|r| {
                json!({
                    "group_name": r.get("group_name").cloned().unwrap_or(Value::Null),
                    "role": r.get("role").cloned().unwrap_or(Value::Null),
                })
            })
            .collect(),
    )
}

/// The name of the first group `proposed` maps to admin that `saved` does not,
/// or `None` when it adds no admin mapping. Groups are compared by object ID.
fn new_admin_group(saved: &Value, proposed: &Value) -> Option<String> {
    let admin_rules = |rules: &Value| -> Vec<(String, String)> {
        rules
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
            .filter(|r| r.get("role").and_then(Value::as_str) == Some("admin"))
            .map(|r| {
                let text = |key: &str| r.get(key).and_then(Value::as_str).unwrap_or("").to_string();
                (text("group_id"), text("group_name"))
            })
            .collect()
    };
    let saved_ids: Vec<String> = admin_rules(saved).into_iter().map(|(id, _)| id).collect();
    admin_rules(proposed)
        .into_iter()
        .find(|(id, _)| !saved_ids.contains(id))
        .map(|(_, name)| name)
}

/// "Admin", "Agent" or "Member": how a role reads in an error message.
fn role_title(role: &str) -> &str {
    match role {
        "admin" => "Admin",
        "agent" => "Agent",
        _ => "Member",
    }
}

/// A message naming the first group that appears in more than one rule, or
/// `None` when every group has a single rule. Rules are compared by the group's
/// object ID, so the same group is caught however its name was typed. The
/// highest role would win at sync time, but two rules for one group are always
/// a mistake, so they are refused.
fn find_duplicate_group(stored: &Value) -> Option<String> {
    let rules = stored.as_array().map(Vec::as_slice).unwrap_or_default();
    let field = |rule: &Value, key: &str| {
        rule.get(key)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    };
    for (i, rule) in rules.iter().enumerate() {
        let id = field(rule, "group_id");
        let Some(other) = rules[i + 1..].iter().find(|r| field(r, "group_id") == id) else {
            continue;
        };
        let name = field(rule, "group_name");
        let (a, b) = (field(rule, "role"), field(other, "role"));
        return Some(if a == b {
            format!(
                "'{name}' is listed more than once under {}. Remove the duplicate.",
                role_title(&a)
            )
        } else {
            format!(
                "'{name}' is mapped to both {} and {}. A group can have only one role, so \
                 remove one of the mappings.",
                role_title(&a),
                role_title(&b)
            )
        });
    }
    None
}

/// GET /integrations/graph/role-mappings/preview: what the SAVED mappings would
/// do if a sync ran now. Reads only; nothing changes. `enabled` is false when no
/// mapping is saved.
pub async fn preview_role_mappings(mut tc: TenantConn, auth: AuthContext) -> impl Responder {
    if let Some(refused) = refused_on_hosted() {
        return refused;
    }
    if !auth.is_workspace_admin() {
        return errors::forbidden("Only admins can preview Microsoft Graph role mappings");
    }
    let Some(workspace_id) = tc.workspace_id() else {
        return errors::forbidden("A resolved workspace is required");
    };
    let result = tc.run(|conn| {
        let rules = graph_repo::get_role_mappings(conn)?;
        let preview = preview_rules(conn, DirectorySource::Microsoft, &rules, workspace_id)?;
        Ok::<_, diesel::result::Error>((rules, preview))
    });
    match result {
        Ok((_, None)) => HttpResponse::Ok().json(json!({ "enabled": false })),
        Ok((rules, Some(stats))) => {
            // Member counts per group, keyed back to the names the admin sees.
            let groups: Vec<Value> = rules
                .as_array()
                .map(Vec::as_slice)
                .unwrap_or_default()
                .iter()
                .map(|r| {
                    let id = r
                        .get("group_id")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_lowercase();
                    json!({
                        "group_name": r.get("group_name").cloned().unwrap_or(Value::Null),
                        "members": stats.group_members.get(&id).copied().unwrap_or(0),
                    })
                })
                .collect();
            HttpResponse::Ok().json(json!({
                "enabled": true,
                "evaluated": stats.evaluated,
                "promoted": stats.promoted,
                "demoted": stats.demoted,
                "unchanged": stats.unchanged,
                "skipped_owner": stats.skipped_owner,
                "resulting": stats.resulting,
                "groups": groups,
            }))
        }
        Err(e) => {
            error!(error = %e, "preview graph role mappings failed");
            errors::internal("Failed to preview Microsoft Graph role mappings")
        }
    }
}

fn non_empty_list(value: &Value) -> bool {
    value.as_array().is_some_and(|a| !a.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_admin_view_hides_object_ids() {
        let stored = json!([{
            "group_id": "8f3c-aaa",
            "group_name": "Helpdesk",
            "role": "admin",
        }]);
        let view = public_view(&stored);
        assert_eq!(view, json!([{ "group_name": "Helpdesk", "role": "admin" }]));
        assert!(!view.to_string().contains("8f3c-aaa"));
    }

    #[test]
    fn an_admin_mapping_that_is_already_saved_is_not_new() {
        let saved = json!([
            { "group_id": "a", "group_name": "Admins", "role": "admin" },
            { "group_id": "b", "group_name": "Agents", "role": "agent" },
        ]);
        // The editor re-sends the saved admin rule along with a new agent rule.
        let proposed = json!([
            { "group_id": "a", "group_name": "Admins", "role": "admin" },
            { "group_id": "b", "group_name": "Agents", "role": "agent" },
            { "group_id": "c", "group_name": "Finance", "role": "agent" },
        ]);
        assert_eq!(new_admin_group(&saved, &proposed), None);
    }

    #[test]
    fn a_new_admin_mapping_is_named() {
        let saved = json!([{ "group_id": "a", "group_name": "Admins", "role": "admin" }]);
        let proposed = json!([
            { "group_id": "a", "group_name": "Admins", "role": "admin" },
            { "group_id": "c", "group_name": "Finance", "role": "admin" },
        ]);
        assert_eq!(
            new_admin_group(&saved, &proposed).as_deref(),
            Some("Finance")
        );
    }

    #[test]
    fn moving_an_agent_group_to_admin_counts_as_new() {
        let saved = json!([{ "group_id": "b", "group_name": "Agents", "role": "agent" }]);
        let proposed = json!([{ "group_id": "b", "group_name": "Agents", "role": "admin" }]);
        assert_eq!(
            new_admin_group(&saved, &proposed).as_deref(),
            Some("Agents")
        );
    }

    #[test]
    fn removing_an_admin_mapping_is_not_adding_one() {
        let saved = json!([{ "group_id": "a", "group_name": "Admins", "role": "admin" }]);
        assert_eq!(new_admin_group(&saved, &json!([])), None);
        assert_eq!(new_admin_group(&json!([]), &json!([])), None);
    }

    #[test]
    fn one_rule_per_group_is_accepted() {
        let stored = json!([
            { "group_id": "a", "group_name": "Admins", "role": "admin" },
            { "group_id": "b", "group_name": "Agents", "role": "agent" },
        ]);
        assert_eq!(find_duplicate_group(&stored), None);
    }

    #[test]
    fn a_group_with_two_roles_is_named_with_both() {
        let stored = json!([
            { "group_id": "a", "group_name": "Helpdesk", "role": "admin" },
            { "group_id": "b", "group_name": "Agents", "role": "agent" },
            { "group_id": "a", "group_name": "Helpdesk", "role": "agent" },
        ]);
        let msg = find_duplicate_group(&stored).expect("duplicate");
        assert!(msg.contains("'Helpdesk'"), "{msg}");
        assert!(msg.contains("both Admin and Agent"), "{msg}");
    }

    #[test]
    fn a_group_listed_twice_under_one_role_says_so() {
        let stored = json!([
            { "group_id": "a", "group_name": "Helpdesk", "role": "agent" },
            { "group_id": "a", "group_name": "Helpdesk", "role": "agent" },
        ]);
        let msg = find_duplicate_group(&stored).expect("duplicate");
        assert!(msg.contains("more than once under Agent"), "{msg}");
    }
}
