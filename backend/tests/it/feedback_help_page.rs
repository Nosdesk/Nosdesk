//! Feedback from the Help page, over HTTP.
//!
//! * Staff send a problem, a feature request or a request for help; each is
//!   stored as received. Only a problem carries a page and steps.
//! * A requester seat is refused: their help is the workspace's portal.
//! * Your requests lists only the caller's own, in the workspace asked from:
//!   another person's and another workspace's never appear.
//! * The platform admin sets a state and answer; the sender sees it in Your
//!   requests and gets one answer mail, not one per save.

#![allow(clippy::expect_used)]

use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use diesel::prelude::*;
use serde_json::{json, Value};
use uuid::Uuid;

use backend::extractors::WorkspaceContext;

use crate::common;

const DEFAULT_WORKSPACE: i32 = 1;
const WS_HEADER: &str = "x-test-workspace";

fn context(conn: &mut backend::db::DbConnection, id: i32) -> WorkspaceContext {
    let row = backend::repository::workspaces::find_by_id(conn, id)
        .expect("query workspace")
        .expect("workspace");
    WorkspaceContext {
        workspace_id: row.id,
        workspace_uuid: row.uuid,
        slug: row.slug,
        name: row.name,
        organisation_id: None,
        custom_domain: None,
    }
}

fn give_mail_address(conn: &mut diesel::pg::PgConnection, ws: i32, person: Uuid, email: &str) {
    diesel::sql_query(
        "INSERT INTO person_addresses (workspace_id, holder, user_uuid, email, kind, is_mail_address) \
         VALUES ($1, 'person', $2, $3, 'typed', true)",
    )
    .bind::<diesel::sql_types::Integer, _>(ws)
    .bind::<diesel::sql_types::Uuid, _>(person)
    .bind::<diesel::sql_types::Text, _>(email)
    .execute(conn)
    .expect("mail address");
}

fn answer_mails(conn: &mut diesel::pg::PgConnection, id: i64) -> Vec<(String, String)> {
    use backend::schema::outbound_emails::dsl as o;
    o::outbound_emails
        .filter(o::idempotency_key.like(format!("feedback_answer:{id}:%")))
        .select((o::recipient, o::subject))
        .load::<(String, String)>(conn)
        .expect("answer mails")
}

fn problem(body: &str) -> Value {
    json!({
        "kind": "problem",
        "body": body,
        "session_id": Uuid::new_v4(),
        "build_sha": "abc1234",
        "occurred_at": "2026-12-14T00:00:00Z",
        "context": {
            "url": "/tickets/42?token=secret",
            "breadcrumbs": [{"category": "route", "ts": 1, "summary": "/tickets"}],
            "user_agent": "test",
            "viewport": {"w": 1200, "h": 800}
        }
    })
}

fn request(kind: &str, body: &str, query: Option<&str>) -> Value {
    json!({
        "kind": kind,
        "body": body,
        "query": query,
        "session_id": Uuid::new_v4(),
        "build_sha": "abc1234",
        "occurred_at": "2026-12-14T00:00:00Z",
    })
}

#[actix_web::test]
async fn help_page_feedback_contract() {
    common::ensure_test_keyring();
    let test_db = common::TestDb::new();
    let pool = test_db.pool_with_size(4);

    let (alice, bob, reggie, operator, ws1, ws2) = {
        let mut conn = pool.get().expect("conn");
        let other = common::mint_workspace(&mut conn, "feedback-other", "Other");
        let alice = common::insert_plain_user(&mut conn, "Alice Agent");
        let bob = common::insert_plain_user(&mut conn, "Bob Agent");
        let reggie = common::insert_plain_user(&mut conn, "Reggie Requester");
        let operator = common::insert_user(&mut conn, "Operator");
        common::seat(&mut conn, DEFAULT_WORKSPACE, alice, "agent");
        common::seat(&mut conn, other, alice, "agent");
        common::seat(&mut conn, DEFAULT_WORKSPACE, bob, "agent");
        common::seat(&mut conn, DEFAULT_WORKSPACE, reggie, "member");
        common::seat(&mut conn, DEFAULT_WORKSPACE, operator.uuid, "owner");
        give_mail_address(&mut conn, DEFAULT_WORKSPACE, alice, "alice@example.test");
        let ws1 = context(&mut conn, DEFAULT_WORKSPACE);
        let ws2 = context(&mut conn, other);
        (alice, bob, reggie, operator, ws1, ws2)
    };
    let bearer = |uuid: Uuid| {
        let user =
            backend::repository::users::get_user_by_uuid(&uuid, &mut pool.get().expect("conn"))
                .expect("load user");
        format!("Bearer {}", common::session_bearer(&pool, &user))
    };
    let (alice_auth, bob_auth, reggie_auth) = (bearer(alice), bearer(bob), bearer(reggie));
    let operator_auth = format!("Bearer {}", common::session_bearer(&pool, &operator));

    let app = http_test::init_service(
        App::new().app_data(web::Data::new(pool.clone())).service(
            web::scope("/api")
                .wrap(actix_web::middleware::from_fn(
                    backend::middleware::dual_auth_middleware,
                ))
                .wrap_fn(move |req, srv| {
                    let other = req
                        .headers()
                        .get(WS_HEADER)
                        .is_some_and(|v| v.as_bytes() == b"2");
                    let ws = if other { ws2.clone() } else { ws1.clone() };
                    req.extensions_mut().insert(ws);
                    actix_web::dev::Service::call(srv, req)
                })
                .configure(backend::handlers::bug_reports::config),
        ),
    )
    .await;

    macro_rules! call {
        ($req:expr) => {{
            // The auth middleware refuses as an error, not a response.
            match http_test::try_call_service(&app, $req.to_request()).await {
                Ok(resp) => {
                    let status = resp.status().as_u16();
                    let bytes = http_test::read_body(resp).await;
                    let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
                    (status, body)
                }
                Err(e) => (e.as_response_error().status_code().as_u16(), Value::Null),
            }
        }};
    }
    let send = |auth: &str, body: &Value| {
        http_test::TestRequest::post()
            .uri("/api/feedback")
            .insert_header(("Authorization", auth.to_string()))
            .set_json(body)
    };
    let mine = |auth: &str| {
        http_test::TestRequest::get()
            .uri("/api/feedback/mine")
            .insert_header(("Authorization", auth.to_string()))
    };
    let answer = |auth: &str, id: i64, body: Value| {
        http_test::TestRequest::put()
            .uri(&format!("/api/admin/bug-reports/{id}"))
            .insert_header(("Authorization", auth.to_string()))
            .set_json(body)
    };

    // --- Each kind is sent and stored as received ---
    let (status, sent_problem) = call!(send(&alice_auth, &problem("Save does nothing")));
    assert_eq!(status, 201, "problem: {sent_problem}");
    assert_eq!(sent_problem["kind"], "problem");
    assert_eq!(sent_problem["state"], "received");
    assert_eq!(sent_problem["body"], "Save does nothing");

    let (status, sent_feature) = call!(send(
        &alice_auth,
        &request("feature", "Surveys after a ticket closes", Some("csat"))
    ));
    assert_eq!(status, 201, "feature: {sent_feature}");
    assert_eq!(sent_feature["kind"], "feature");
    assert_eq!(sent_feature["query"], "csat");
    assert_eq!(sent_feature["state"], "received");

    let (status, sent_help) = call!(send(
        &alice_auth,
        &request("help", "Replies go missing", None)
    ));
    assert_eq!(status, 201, "help: {sent_help}");
    assert_eq!(sent_help["kind"], "help");

    // A problem keeps its page without the query string; the others keep none.
    {
        use backend::schema::bug_reports::dsl as b;
        let mut conn = pool.get().expect("conn");
        let rows: Vec<(String, Option<String>, Value, i32)> = b::bug_reports
            .filter(b::user_uuid.eq(alice))
            .order(b::id.asc())
            .select((b::kind, b::url, b::breadcrumbs, b::workspace_id))
            .load(&mut conn)
            .expect("rows");
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].1.as_deref(), Some("/tickets/42"));
        assert_eq!(rows[0].2.as_array().map(Vec::len), Some(1));
        for (kind, url, crumbs, ws) in &rows[1..] {
            assert!(url.is_none(), "{kind} keeps no page");
            assert_eq!(crumbs, &json!([]), "{kind} keeps no steps");
            assert_eq!(*ws, DEFAULT_WORKSPACE);
        }
    }

    // The released apps' problem report still lands, as a problem.
    let (status, legacy) = call!(http_test::TestRequest::post()
        .uri("/api/bug-reports")
        .insert_header(("Authorization", bob_auth.clone()))
        .set_json(json!({
            "session_id": Uuid::new_v4(),
            "build_sha": "abc1234",
            "description": "Old app report",
            "url": "/inbox",
            "occurred_at": "2026-12-14T00:00:00Z"
        })));
    assert_eq!(status, 201, "legacy: {legacy}");
    assert_eq!(legacy["kind"], "problem");

    // --- Refusals ---
    let mut no_page = problem("No page");
    no_page.as_object_mut().expect("object").remove("context");
    assert_eq!(
        call!(send(&alice_auth, &no_page)).0,
        400,
        "a problem needs its page"
    );
    let mut feature_with_page = problem("A feature with a page");
    feature_with_page["kind"] = json!("feature");
    assert_eq!(
        call!(send(&alice_auth, &feature_with_page)).0,
        400,
        "only a problem carries a page"
    );
    assert_eq!(
        call!(send(&alice_auth, &request("praise", "Nice", None))).0,
        400,
        "unknown kind"
    );
    assert_eq!(
        call!(send(
            &reggie_auth,
            &request("help", "From a requester", None)
        ))
        .0,
        403,
        "a requester seat is refused"
    );
    assert_eq!(
        call!(mine(&reggie_auth)).0,
        403,
        "a requester has no Your requests here"
    );

    // --- Your requests: only your own, only here ---
    let (status, alice_mine) = call!(mine(&alice_auth));
    assert_eq!(status, 200);
    let ids: Vec<i64> = alice_mine["requests"]
        .as_array()
        .expect("requests")
        .iter()
        .map(|r| r["id"].as_i64().expect("id"))
        .collect();
    let help_id = sent_help["id"].as_i64().expect("id");
    let feature_id = sent_feature["id"].as_i64().expect("id");
    let problem_id = sent_problem["id"].as_i64().expect("id");
    assert_eq!(
        ids,
        vec![help_id, feature_id, problem_id],
        "newest first, all three"
    );

    let (_, bob_mine) = call!(mine(&bob_auth));
    let bob_ids: Vec<i64> = bob_mine["requests"]
        .as_array()
        .expect("requests")
        .iter()
        .map(|r| r["id"].as_i64().expect("id"))
        .collect();
    assert_eq!(
        bob_ids,
        vec![legacy["id"].as_i64().expect("id")],
        "Bob sees only his own"
    );

    let (status, alice_elsewhere) = call!(mine(&alice_auth).insert_header((WS_HEADER, "2")));
    assert_eq!(status, 200);
    assert_eq!(
        alice_elsewhere["requests"],
        json!([]),
        "another workspace's requests never appear"
    );

    // --- The operator's answer ---
    assert_eq!(
        call!(answer(
            &alice_auth,
            help_id,
            json!({"state": "answered", "answer": "No"})
        ))
        .0,
        403,
        "only a platform admin answers"
    );
    assert_eq!(
        call!(answer(
            &operator_auth,
            help_id,
            json!({"state": "seen", "answer": "Too early"})
        ))
        .0,
        400,
        "an answer needs an answering state"
    );
    assert_eq!(
        call!(answer(&operator_auth, 999_999, json!({"state": "seen"}))).0,
        404
    );

    // Reading is a state of its own, and tells nobody.
    let (status, seen) = call!(answer(&operator_auth, help_id, json!({"state": "seen"})));
    assert_eq!(status, 200, "{seen}");
    assert_eq!(seen["state"], "seen");
    assert!(answer_mails(&mut pool.get().expect("conn"), help_id).is_empty());

    let reply = json!({
        "state": "answered",
        "answer": "Check the forwarding rule in Settings.",
        "link": "https://nosdesk.com/docs/email"
    });
    let (status, answered) = call!(answer(&operator_auth, help_id, reply.clone()));
    assert_eq!(status, 200, "{answered}");
    assert_eq!(answered["state"], "answered");
    let mails = answer_mails(&mut pool.get().expect("conn"), help_id);
    assert_eq!(mails.len(), 1, "one answer mail");
    assert_eq!(mails[0].0, "alice@example.test");

    // Saving the same answer again sends nothing more.
    assert_eq!(call!(answer(&operator_auth, help_id, reply)).0, 200);
    assert_eq!(
        answer_mails(&mut pool.get().expect("conn"), help_id).len(),
        1
    );

    let (_, alice_mine) = call!(mine(&alice_auth));
    let help_row = &alice_mine["requests"][0];
    assert_eq!(help_row["id"], help_id);
    assert_eq!(help_row["state"], "answered");
    assert_eq!(help_row["answer"], "Check the forwarding rule in Settings.");
    assert_eq!(help_row["link"], "https://nosdesk.com/docs/email");
    assert!(help_row["answered_at"].is_string());

    // Shipped in a release: the sender hears once more.
    let (status, shipped) = call!(answer(
        &operator_auth,
        feature_id,
        json!({"state": "shipped", "release_version": "1.2.1"})
    ));
    assert_eq!(status, 200, "{shipped}");
    assert_eq!(shipped["release_version"], "1.2.1");
    assert_eq!(
        answer_mails(&mut pool.get().expect("conn"), feature_id).len(),
        1
    );

    // Someone with no mail address here still gets the answer on the page.
    let bob_id = legacy["id"].as_i64().expect("id");
    let (status, _) = call!(answer(
        &operator_auth,
        bob_id,
        json!({"state": "declined", "answer": "Fixed in the new app."})
    ));
    assert_eq!(status, 200);
    assert!(answer_mails(&mut pool.get().expect("conn"), bob_id).is_empty());
    let (_, bob_mine) = call!(mine(&bob_auth));
    assert_eq!(bob_mine["requests"][0]["state"], "declined");

    // Going back to an earlier answer is a new change, and mails again.
    let first = json!({"state": "answered", "answer": "Check the forwarding rule in Settings."});
    let second = json!({"state": "answered", "answer": "Check the mailbox rules too."});
    assert_eq!(call!(answer(&operator_auth, help_id, second)).0, 200);
    assert_eq!(call!(answer(&operator_auth, help_id, first)).0, 200);
    assert_eq!(
        answer_mails(&mut pool.get().expect("conn"), help_id).len(),
        3,
        "A, then B, then A again: three mails"
    );

    // The released apps' route is staff only too.
    assert_eq!(
        call!(http_test::TestRequest::post()
            .uri("/api/bug-reports")
            .insert_header(("Authorization", reggie_auth.clone()))
            .set_json(json!({
                "session_id": Uuid::new_v4(),
                "build_sha": "abc1234",
                "description": "From a requester",
                "url": "/inbox",
                "occurred_at": "2026-12-14T00:00:00Z"
            })))
        .0,
        403,
        "a requester seat is refused on the legacy route"
    );

    // Only a current staff member of the workspace is mailed: someone who
    // left, was made a requester, or closed their account keeps the answer
    // on the request, unmailed.
    let (left, demoted, closed) = {
        let mut conn = pool.get().expect("conn");
        let mut person = |name: &str, email: &str| {
            let p = common::insert_plain_user(&mut conn, name);
            common::seat(&mut conn, DEFAULT_WORKSPACE, p, "agent");
            give_mail_address(&mut conn, DEFAULT_WORKSPACE, p, email);
            p
        };
        (
            person("Lee Left", "lee@example.test"),
            person("Dee Demoted", "dee@example.test"),
            person("Cal Closed", "cal@example.test"),
        )
    };
    let mut requests = Vec::new();
    for who in [left, demoted, closed] {
        let auth = bearer(who);
        let (status, sent) = call!(send(&auth, &request("help", "Still there?", None)));
        assert_eq!(status, 201, "{sent}");
        requests.push(sent["id"].as_i64().expect("id"));
    }
    {
        let mut conn = pool.get().expect("conn");
        diesel::sql_query(
            "UPDATE workspace_members SET removed_at = now() WHERE workspace_id = $1 AND user_uuid = $2",
        )
        .bind::<diesel::sql_types::Integer, _>(DEFAULT_WORKSPACE)
        .bind::<diesel::sql_types::Uuid, _>(left)
        .execute(&mut conn)
        .expect("leave");
        common::seat(&mut conn, DEFAULT_WORKSPACE, demoted, "member");
        diesel::sql_query("UPDATE users SET deleted_at = now() WHERE uuid = $1")
            .bind::<diesel::sql_types::Uuid, _>(closed)
            .execute(&mut conn)
            .expect("close");
    }
    for id in requests {
        let (status, body) = call!(answer(
            &operator_auth,
            id,
            json!({"state": "answered", "answer": "Yes."})
        ));
        assert_eq!(status, 200, "{body}");
        assert_eq!(body["state"], "answered");
        assert!(
            answer_mails(&mut pool.get().expect("conn"), id).is_empty(),
            "request {id} is not mailed"
        );
    }
}
