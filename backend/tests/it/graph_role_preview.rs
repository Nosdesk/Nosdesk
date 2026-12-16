//! The Microsoft Graph role-mapping preview is a dry run of the real apply: it
//! reports the promotions and demotions a sync would make, matches groups by
//! Entra object ID without regard to case, and writes nothing.

use diesel::prelude::*;
use serde_json::json;

use backend::services::directory_roles::{
    apply_role_mappings, preview_role_mappings, DirectorySource,
};
use backend::sync::actor::ActorContext;
use backend::sync::session::{pin_session_actor, reset_session_role, run_in_workspace};

use crate::common;

const REF: &str = "test:graph_role_preview";

#[test]
fn the_preview_predicts_what_the_sync_then_does() {
    let db = common::TestDb::new();
    let seeded = common::seed_two_workspaces(&mut db.pool_with_size(2).get().expect("conn"));
    let pool = db.runtime_pool(2);
    let a = seeded.a.workspace_id;
    let (member, admin) = (seeded.a.member_uuid, seeded.a.admin_uuid);
    diesel::sql_query("UPDATE workspaces SET seat_limit = NULL WHERE id = $1")
        .bind::<diesel::sql_types::Integer, _>(a)
        .execute(&mut db.conn())
        .expect("unlimited seats");

    // Two directory users: the member is in the mapped Agents group; the admin
    // is in no mapped group, so the mapping would lower them to member.
    run_in_workspace(&pool, REF, a, |c| {
        for (user, external_id) in [(member, "u-member"), (admin, "u-admin")] {
            diesel::sql_query(
                "INSERT INTO user_auth_identities (user_uuid, provider_type, external_id, workspace_id) \
                 VALUES ($1, 'microsoft', $3, $2)",
            )
            .bind::<diesel::sql_types::Uuid, _>(user)
            .bind::<diesel::sql_types::Integer, _>(a)
            .bind::<diesel::sql_types::Text, _>(external_id)
            .execute(c)?;
        }
        // The group's stored ID is upper case; the rule's is lower case.
        diesel::sql_query(
            "WITH g AS (INSERT INTO groups (name, external_source, external_id, sync_enabled, workspace_id) \
                        VALUES ('Helpdesk Agents', 'microsoft', 'G-AGENTS', true, $2) RETURNING id) \
             INSERT INTO user_groups (user_uuid, group_id, workspace_id) SELECT $1, g.id, $2 FROM g",
        )
        .bind::<diesel::sql_types::Uuid, _>(member)
        .bind::<diesel::sql_types::Integer, _>(a)
        .execute(c)
    })
    .expect("directory users and group");

    let rules =
        json!([{ "group_id": "g-agents", "group_name": "Helpdesk Agents", "role": "agent" }]);
    let mut conn = pool.get().expect("conn");
    pin_session_actor(&mut conn, &ActorContext::system(REF).with_workspace(a)).expect("pin");

    let preview = preview_role_mappings(&mut conn, DirectorySource::Microsoft, &rules, a)
        .expect("preview")
        .expect("a rule is set");
    assert_eq!(preview.evaluated, 2);
    assert_eq!(preview.promoted, 1);
    assert_eq!(preview.demoted, 1);
    assert_eq!(preview.unchanged, 0);
    assert_eq!(preview.skipped_owner, 0);
    assert_eq!(
        (
            preview.resulting.admin,
            preview.resulting.agent,
            preview.resulting.member
        ),
        (0, 1, 1)
    );
    assert_eq!(preview.group_members.get("g-agents"), Some(&1));

    // A preview writes nothing.
    let before = |conn: &mut _, u| {
        backend::repository::workspaces::get_membership_role(conn, a, u).expect("role")
    };
    assert_eq!(before(&mut conn, member).as_deref(), Some("member"));
    assert_eq!(before(&mut conn, admin).as_deref(), Some("admin"));

    // The real sync does exactly what the preview said.
    let stats =
        apply_role_mappings(&mut conn, DirectorySource::Microsoft, &rules, a).expect("apply");
    assert_eq!(stats.changed, preview.promoted + preview.demoted);
    assert_eq!(before(&mut conn, member).as_deref(), Some("agent"));
    assert_eq!(before(&mut conn, admin).as_deref(), Some("member"));

    // And with the roles now in place, a second preview has nothing to change.
    let again = preview_role_mappings(&mut conn, DirectorySource::Microsoft, &rules, a)
        .expect("preview")
        .expect("a rule is set");
    assert_eq!((again.promoted, again.demoted, again.unchanged), (0, 0, 2));
    reset_session_role(&mut conn);
}

#[test]
fn with_no_usable_rule_the_preview_is_off() {
    let db = common::TestDb::new();
    let seeded = common::seed_two_workspaces(&mut db.pool_with_size(2).get().expect("conn"));
    let pool = db.runtime_pool(2);
    let a = seeded.a.workspace_id;
    let mut conn = pool.get().expect("conn");
    pin_session_actor(&mut conn, &ActorContext::system(REF).with_workspace(a)).expect("pin");

    let off = preview_role_mappings(&mut conn, DirectorySource::Microsoft, &json!([]), a)
        .expect("preview");
    assert!(off.is_none());
    reset_session_role(&mut conn);
}
