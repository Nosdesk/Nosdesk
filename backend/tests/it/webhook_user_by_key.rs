//! A `user.*` webhook delivery keeps the person's key, and each attempt
//! sends the person as they are then.
//!
//! The delivery row stores the envelope as the event log has it, so an
//! erasure leaves nothing of the person there, and a retry after the erasure
//! sends the tombstone. The first attempt goes to a loopback address, which
//! the SSRF guard refuses, so it fails without sending and schedules a retry.

use chrono::Utc;
use diesel::prelude::*;
use serde_json::{json, Value};
use tokio::sync::mpsc;

use backend::repository::webhooks as webhook_repo;
use backend::schema::webhook_deliveries;
use backend::services::webhooks::delivery::WebhookDeliveryWorker;
use backend::services::webhooks::service::as_sent;
use backend::services::webhooks::WebhookService;
use backend::sync::session::{run_in_workspace, with_actor_bypass_context, with_actor_context};
use backend::sync::ActorContext;

use crate::common;

const REF: &str = "test:webhook_user_by_key";

#[actix_web::test]
async fn a_user_delivery_keeps_the_key_and_a_retry_after_an_erasure_sends_the_tombstone() {
    let db = common::TestDb::new();
    let pool = db.pool_with_size(2);
    let seeded = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    let ws = seeded.a.workspace_id;
    let staff = seeded.a.admin_uuid;
    let person = common::insert_contact(
        &mut pool.get().expect("conn"),
        ws,
        "Hookprobe Person",
        Some("hookprobe@example.test"),
    );

    let webhook = run_in_workspace(&pool, REF, ws, |c| {
        webhook_repo::create_webhook(
            c,
            "people".into(),
            "http://127.0.0.1:9/hook".into(),
            "whsec_people".into(),
            vec!["user.updated".into()],
            None,
            None,
        )
    })
    .expect("create webhook");

    run_in_workspace(&pool, REF, ws, |c| {
        backend::repository::users::update_user(
            &person,
            backend::models::UserUpdate {
                name: Some("Hookprobe Renamed".to_string()),
                pronouns: None,
                avatar_url: None,
                banner_url: None,
                avatar_thumb: None,
                microsoft_uuid: None,
                updated_at: None,
            },
            c,
            None,
        )
    })
    .expect("rename");

    let (tasks, _) = with_actor_bypass_context(
        &mut pool.get().expect("conn"),
        &ActorContext::system(REF),
        WebhookService::drain_batch_txn,
    )
    .expect("drain the outbox");
    let first = tasks
        .into_iter()
        .find(|t| t.webhook_id == webhook.id && t.payload.data["uuid"] == json!(person))
        .expect("a task for the rename");
    let delivery_id = first.delivery_id.expect("the drain records the delivery");
    assert_eq!(first.payload.data, json!({ "uuid": person }));

    // The attempt sends the current row.
    let sent =
        run_in_workspace(&pool, REF, ws, |c| as_sent(c, ws, &first.payload)).expect("as sent");
    assert_eq!(sent.data["name"], "Hookprobe Renamed");
    assert_eq!(sent.data["email"], "hookprobe@example.test");
    assert_eq!(sent.id, first.payload.id);
    assert_eq!(sent.timestamp, first.payload.timestamp);
    // As the delivery worker reads it: the runtime role, pinned to the
    // webhook's workspace as a system actor.
    let via_worker = with_actor_context(
        &mut db.runtime_pool(1).get().expect("conn"),
        &ActorContext::system("webhook_delivery").with_workspace(ws),
        |c| as_sent(c, ws, &first.payload),
    )
    .expect("the worker reads the person");
    assert_eq!(via_worker.data["name"], "Hookprobe Renamed");

    // The first attempt fails and schedules a retry; the row keeps the key.
    let (tx, rx) = mpsc::channel(1);
    let worker = actix_web::rt::spawn(WebhookDeliveryWorker::new(db.runtime_pool(2), rx).run());
    tx.send(first).await.expect("queue the first attempt");
    drop(tx);
    worker.await.expect("worker ran to completion");

    // The person is erased before the retry.
    with_actor_context(
        &mut pool.get().expect("conn"),
        &ActorContext::user_at_workspace(staff, ws),
        |conn| {
            backend::repository::person_erasure::erase_in_place(
                conn,
                ws,
                person,
                Some(staff),
                backend::repository::person_erasure::Basis::WorkspaceAction,
            )
        },
    )
    .expect("erase")
    .expect("the contact can be erased");

    run_in_workspace(&pool, REF, ws, |c| {
        diesel::update(webhook_deliveries::table.find(delivery_id))
            .set(
                webhook_deliveries::next_retry_at
                    .eq(Some(Utc::now().naive_utc() - chrono::Duration::minutes(1))),
            )
            .execute(c)
    })
    .expect("make the retry due");

    let stored: Value = run_in_workspace(&pool, REF, ws, |c| {
        webhook_deliveries::table
            .find(delivery_id)
            .select(webhook_deliveries::payload)
            .first(c)
    })
    .expect("the delivery row");
    assert_eq!(stored["data"], json!({ "uuid": person }));
    assert!(!stored.to_string().contains("Hookprobe"), "{stored}");
    assert!(!stored.to_string().contains("hookprobe@"), "{stored}");

    let retry = with_actor_bypass_context(
        &mut pool.get().expect("conn"),
        &ActorContext::system(REF),
        WebhookService::retry_tasks,
    )
    .expect("read due retries")
    .into_iter()
    .find(|t| t.delivery_id == Some(delivery_id))
    .expect("the failed delivery is due a retry");
    let resent =
        run_in_workspace(&pool, REF, ws, |c| as_sent(c, ws, &retry.payload)).expect("as sent");
    assert_eq!(resent.id, sent.id, "the retry keeps the event's id");
    assert!(resent.data["erased_at"].is_string(), "{}", resent.data);
    let body = resent.data.to_string();
    assert!(!body.contains("Hookprobe"), "{body}");
    assert!(!body.contains("hookprobe@"), "{body}");
}
