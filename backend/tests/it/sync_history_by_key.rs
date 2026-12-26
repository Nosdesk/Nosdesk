//! Sync history names people by key: a `user.*` event is stored as the
//! person's uuid alone, and readers send their row as it is now.

#![allow(clippy::expect_used)]

use diesel::prelude::*;

use backend::models::UserUpdate;
use backend::schema::sync_actions;
use backend::sync::actor::ActorContext;
use backend::sync::session::{pin_workspace, with_actor_bypass_context};

use crate::common;

#[test]
fn a_user_event_stores_the_key_and_hydrates_to_the_current_row() {
    let db = common::TestDb::new();
    let pool = db.pool_with_size(1);
    let mut conn = pool.get().expect("conn");
    let seeded = common::seed_two_workspaces(&mut conn);
    let ws = seeded.a.workspace_id;
    let person = common::insert_contact(&mut conn, ws, "Before Name", Some("sam@example.test"));
    let actor = ActorContext::system("test:sync_history_by_key");

    let (stored, hydrated) = with_actor_bypass_context(&mut conn, &actor, |conn| {
        pin_workspace(conn, ws)?;
        backend::repository::users::update_user(
            &person,
            UserUpdate {
                name: Some("Sam Rivera".to_string()),
                pronouns: Some("they/them".to_string()),
                avatar_url: None,
                banner_url: None,
                avatar_thumb: None,
                microsoft_uuid: None,
                updated_at: None,
            },
            conn,
            None,
        )?;
        let mut data: serde_json::Value = sync_actions::table
            .filter(sync_actions::aggregate_id.eq(person.to_string()))
            .filter(sync_actions::event_type.eq("user.updated"))
            .order(sync_actions::sync_id.desc())
            .select(sync_actions::data)
            .first(conn)?;
        let stored = data.clone();
        backend::sync::user_rows::hydrate(
            conn,
            vec![backend::sync::user_rows::Stored {
                workspace_id: ws,
                aggregate: backend::models::SyncAggregate::User,
                event_type: "user.updated",
                data: &mut data,
            }],
        )?;
        Ok::<_, diesel::result::Error>((stored, data))
    })
    .expect("update and read back");

    assert_eq!(stored, serde_json::json!({ "uuid": person }));
    assert_eq!(hydrated["name"], "Sam Rivera");
    assert_eq!(hydrated["pronouns"], "they/them");
    assert_eq!(hydrated["email"], "sam@example.test");
}

#[test]
fn a_purged_person_stays_bare() {
    let db = common::TestDb::new();
    let pool = db.pool_with_size(1);
    let mut conn = pool.get().expect("conn");
    let seeded = common::seed_two_workspaces(&mut conn);
    let ws = seeded.a.workspace_id;
    let gone = uuid::Uuid::new_v4();
    let mut data = serde_json::json!({ "uuid": gone });
    with_actor_bypass_context(
        &mut conn,
        &ActorContext::system("test:sync_history_by_key"),
        |conn| {
            backend::sync::user_rows::hydrate(
                conn,
                vec![backend::sync::user_rows::Stored {
                    workspace_id: ws,
                    aggregate: backend::models::SyncAggregate::User,
                    event_type: "user.updated",
                    data: &mut data,
                }],
            )
        },
    )
    .expect("hydrate");
    assert_eq!(data, serde_json::json!({ "uuid": gone }));
}
