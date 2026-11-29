//! The helpdesk import's wizard API, step by step over HTTP: upload a bundle,
//! survey, people, mapping, the check with its sample tickets (rolled back,
//! nothing kept), the run, the report, "Remove this import" and importing
//! again.

use std::io::Write as _;
use std::sync::Arc;

use actix_web::http::StatusCode;
use actix_web::test::TestRequest;
use diesel::prelude::*;
use diesel::sql_types::{BigInt, Integer, Text};
use uuid::Uuid;

use backend::sync::session::run_in_workspace;

use crate::common::{TestDb, TestPool, WorkspaceSeed};
use crate::imports_assets::{import_workspaces, json};
use crate::imports_docs_flow::private_storage;
use crate::imports_helpdesk::{tickets, write_bundle};

const REF: &str = "test:imports_helpdesk_wizard";

async fn call(
    pool: &TestPool,
    ws: &WorkspaceSeed,
    user: Uuid,
    req: TestRequest,
    cap: Option<u64>,
) -> (StatusCode, serde_json::Value, Vec<u8>) {
    use actix_web::dev::Service;
    use actix_web::test as http_test;
    use actix_web::{web, App, HttpMessage};

    use backend::extractors::WorkspaceContext;
    use backend::middleware::RequestContext;
    use backend::models::Claims;
    use backend::services::search::SearchService;
    use backend::sync::actor::ActorContext;

    static SEARCH_DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    let search_dir = SEARCH_DIR.get_or_init(|| tempfile::tempdir().expect("search dir"));
    let now = chrono::Utc::now().timestamp();
    let claims = Claims {
        sub: user.to_string(),
        name: "Importer".to_string(),
        email: "importer@example.com".to_string(),
        platform_role: "user".to_string(),
        scope: "full".to_string(),
        sid: None,
        workspace_uuid: None,
        exp: (now + 3600) as usize,
        iat: now as usize,
        file_path: None,
    };
    let workspace = WorkspaceContext {
        workspace_id: ws.workspace_id,
        workspace_uuid: ws.workspace_uuid,
        slug: ws.slug.clone(),
        name: ws.slug.clone(),
        organisation_id: None,
        custom_domain: None,
    };
    let corr = Uuid::now_v7();
    let actor = ActorContext::user(user, Some(corr)).with_workspace(ws.workspace_id);
    let search = Arc::new(
        SearchService::new(&search_dir.path().join(Uuid::now_v7().to_string()), pool)
            .expect("init search"),
    );
    let app = App::new()
        .app_data(web::Data::new(pool.clone()))
        .app_data(web::Data::new(search))
        .app_data(web::Data::new(STORAGE.with(|s| s.clone())))
        .app_data(web::Data::new(
            backend::handlers::imports_helpdesk::UploadCap(cap),
        ));
    let app = http_test::init_service(
        app.wrap_fn(move |req, srv| {
            req.extensions_mut().insert(workspace.clone());
            req.extensions_mut().insert(claims.clone());
            req.extensions_mut()
                .insert(RequestContext::new(corr, actor.clone()));
            srv.call(req)
        })
        .service(web::scope("/api").configure(backend::handlers::imports::config)),
    )
    .await;
    let resp = http_test::call_service(&app, req.to_request()).await;
    let status = resp.status();
    let body = http_test::read_body(resp).await.to_vec();
    (status, json(&body), body)
}

thread_local! {
    static STORAGE: Arc<dyn backend::utils::storage::Storage> = private_storage();
}

async fn admin(
    pool: &TestPool,
    ws: &WorkspaceSeed,
    req: TestRequest,
) -> (StatusCode, serde_json::Value) {
    let (status, body, _) = call(pool, ws, ws.admin_uuid, req, None).await;
    (status, body)
}

/// The bundle directory, zipped as a folder the way `zip -r` makes it.
fn bundle_zip() -> Vec<u8> {
    let dir = tempfile::tempdir().expect("dir");
    let bundle = write_bundle(dir.path(), &tickets());
    let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for name in ["manifest.json", "people.jsonl", "tickets.jsonl"] {
        w.start_file(
            format!("export/{name}"),
            zip::write::SimpleFileOptions::default(),
        )
        .expect("entry");
        w.write_all(&std::fs::read(bundle.root().join(name)).expect("read"))
            .expect("write");
    }
    w.start_file("export/files/a1", zip::write::SimpleFileOptions::default())
        .expect("entry");
    w.write_all(&std::fs::read(bundle.file_path("a1")).expect("file"))
        .expect("write");
    w.finish().expect("zip").into_inner()
}

fn upload_request(query: &str, zip: &[u8]) -> TestRequest {
    let mut payload = Vec::new();
    payload.extend_from_slice(
        b"--x\r\nContent-Disposition: form-data; name=\"file\"; filename=\"acme.zip\"\r\nContent-Type: application/zip\r\n\r\n",
    );
    payload.extend_from_slice(zip);
    payload.extend_from_slice(b"\r\n--x--\r\n");
    TestRequest::post()
        .uri(&format!("/api/admin/import?type=helpdesk&{query}"))
        .insert_header(("content-type", "multipart/form-data; boundary=x"))
        .set_payload(payload)
}

async fn wait_out_of(
    pool: &TestPool,
    ws: &WorkspaceSeed,
    id: &str,
    status: &str,
) -> serde_json::Value {
    for _ in 0..1200 {
        let (code, job) = admin(
            pool,
            ws,
            TestRequest::get().uri(&format!("/api/admin/import/{id}")),
        )
        .await;
        assert_eq!(code, StatusCode::OK, "{job}");
        if job["status"] != status {
            return job;
        }
        actix_web::rt::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("job {id} stayed in {status}");
}

async fn uploaded(pool: &TestPool, ws: &WorkspaceSeed, query: &str) -> String {
    let (status, job) = admin(pool, ws, upload_request(query, &bundle_zip())).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{job}");
    assert_eq!(job["status"], "checking", "{job}");
    let id = job["id"].as_str().expect("id").to_string();
    let job = wait_out_of(pool, ws, &id, "checking").await;
    assert_eq!(job["status"], "parsed", "{job}");
    id
}

#[derive(QueryableByName)]
struct Count {
    #[diesel(sql_type = BigInt)]
    n: i64,
}

fn count(pool: &TestPool, sql: &str, bind: &str) -> i64 {
    diesel::sql_query(sql)
        .bind::<Text, _>(bind)
        .get_result::<Count>(&mut pool.get().expect("conn"))
        .expect(sql)
        .n
}

#[derive(QueryableByName, Debug)]
struct Row {
    #[diesel(sql_type = Integer)]
    id: i32,
    #[diesel(sql_type = Integer)]
    number: i32,
    #[diesel(sql_type = Text)]
    title: String,
    #[diesel(sql_type = Text)]
    state: String,
    #[diesel(sql_type = Text)]
    sla_override: String,
}

fn tickets_in(pool: &TestPool, ws: &WorkspaceSeed) -> Vec<Row> {
    diesel::sql_query(
        "SELECT t.id, t.number, t.title, s.name AS state, t.sla_override FROM tickets t \
         JOIN workflow_states s ON s.id = t.workflow_state_id \
         WHERE t.workspace_id = $1 ORDER BY t.number",
    )
    .bind::<Integer, _>(ws.workspace_id)
    .load(&mut pool.get().expect("conn"))
    .expect("tickets")
}

#[actix_web::test]
async fn an_admin_steps_through_upload_check_run_remove_and_import_again() {
    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let seeded = import_workspaces(&pool);
    let ws = &seeded.a;
    diesel::sql_query(
        "INSERT INTO rules (workspace_id, name, trigger_kind, trigger_config, actions, state) VALUES \
         ($1, 'On create', 'ticket_created', '{}'::jsonb, \
          '[{\"kind\":\"set_priority\",\"config\":{\"priority\":\"high\"}}]'::jsonb, 'live')",
    )
    .bind::<Integer, _>(ws.workspace_id)
    .execute(&mut pool.get().expect("conn"))
    .expect("live rule");

    // Only an admin.
    let (status, _, _) = call(
        &pool,
        ws,
        ws.member_uuid,
        upload_request("source=bundle", &bundle_zip()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Upload, survey.
    let id = uploaded(&pool, ws, "source=bundle").await;
    let (status, survey) = admin(
        &pool,
        ws,
        TestRequest::get().uri(&format!("/api/admin/import/{id}/helpdesk/survey")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{survey}");
    assert_eq!(survey["survey"]["tickets"], 2, "{survey}");
    assert_eq!(survey["survey"]["source"], "zendesk");
    assert!(survey["survey"]["text"]
        .as_str()
        .is_some_and(|t| !t.is_empty()));

    // People: the agent found, no choices yet.
    let (status, people) = admin(
        &pool,
        ws,
        TestRequest::get().uri(&format!("/api/admin/import/{id}/helpdesk/people")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{people}");
    assert!(
        people["staff"].to_string().contains("agent@acme.test"),
        "{people}"
    );
    let (status, _) = admin(
        &pool,
        ws,
        TestRequest::put()
            .uri(&format!("/api/admin/import/{id}/helpdesk/people"))
            .set_json(serde_json::json!({ "unknown": true })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "unknown choices are refused"
    );

    // Mapping: open tickets to the in-review state, "incident" kept as a
    // tag, numbered after existing tickets.
    let (status, mapping) = admin(
        &pool,
        ws,
        TestRequest::get().uri(&format!("/api/admin/import/{id}/helpdesk/mapping")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{mapping}");
    assert_eq!(mapping["status_kinds"]["open"], "open", "{mapping}");
    let review = mapping["workflow_states"]
        .as_array()
        .expect("states")
        .iter()
        .find(|s| s["category"] == "in_review")
        .expect("an in-review state")
        .clone();
    let (status, job) = admin(
        &pool,
        ws,
        TestRequest::put()
            .uri(&format!("/api/admin/import/{id}/helpdesk/mapping"))
            .set_json(serde_json::json!({
                "numbers": "after",
                "states": { "open": review["id"] },
                "types": { "incident": null },
            })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert_eq!(job["status"], "parsed");

    // Not before the check.
    let (status, _) = admin(
        &pool,
        ws,
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/run")),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Check: the plan and samples rendered as the ticket API returns them,
    // and nothing kept.
    let (status, job) = admin(
        &pool,
        ws,
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/check")),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{job}");
    let job = wait_out_of(&pool, ws, &id, "checking").await;
    assert_eq!(job["status"], "dry_run_done", "{job}");
    let (_, plan) = admin(
        &pool,
        ws,
        TestRequest::get().uri(&format!("/api/admin/import/{id}/helpdesk/plan")),
    )
    .await;
    assert_eq!(plan["tickets"], 2, "{plan}");
    assert_eq!(plan["keep_numbers"], false, "{plan}");
    assert_eq!(plan["states"]["open"][0], review["name"], "{plan}");
    let (_, samples) = admin(
        &pool,
        ws,
        TestRequest::get().uri(&format!("/api/admin/import/{id}/helpdesk/samples")),
    )
    .await;
    let samples = samples["tickets"].as_array().expect("samples").clone();
    assert_eq!(samples.len(), 2, "{samples:?}");
    assert_eq!(samples[0]["title"], "VPN drops every hour");
    assert_eq!(
        samples[0]["number"],
        serde_json::Value::Null,
        "numbered at the run"
    );
    assert_eq!(samples[0]["sla_override"], "none");
    assert!(
        samples[0]["comments"]
            .as_array()
            .is_some_and(|c| c.len() >= 3),
        "the conversation renders: {}",
        samples[0]
    );
    assert!(tickets_in(&pool, ws).is_empty(), "the check keeps nothing");
    let reference = format!("import:{id}");
    assert_eq!(
        count(
            &pool,
            "SELECT count(*) AS n FROM sync_actions WHERE actor_ref = $1",
            &reference
        ),
        0
    );
    assert_eq!(
        count(
            &pool,
            "SELECT count(*) AS n FROM import_source_ids WHERE job_id::text = $1",
            &id
        ),
        0
    );

    // Run.
    let (status, job) = admin(
        &pool,
        ws,
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/run")),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{job}");
    let job = wait_out_of(&pool, ws, &id, "committing").await;
    assert_eq!(job["status"], "done", "{job}");
    assert_eq!(job["summary"]["report"]["tickets_written"], 2, "{job}");
    let (status, report) = admin(
        &pool,
        ws,
        TestRequest::get().uri(&format!("/api/admin/import/{id}/helpdesk/report")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{report}");
    assert_eq!(report["tickets_written"], 2);
    assert!(report["text"].as_str().is_some_and(|t| !t.is_empty()));

    let landed = tickets_in(&pool, ws);
    assert_eq!(landed.len(), 2, "{landed:?}");
    // Numbered after existing tickets, from 1: the samples used no number.
    assert_eq!(
        landed.iter().map(|t| t.number).collect::<Vec<_>>(),
        vec![1, 2]
    );
    assert!(landed.iter().all(|t| t.sla_override == "none"));
    let laptop = landed
        .iter()
        .find(|t| t.title == "New laptop")
        .expect("open ticket");
    assert_eq!(
        laptop.state,
        review["name"].as_str().unwrap(),
        "mapped state"
    );
    // Quiet.
    assert!(
        count(
            &pool,
            "SELECT count(*) AS n FROM sync_actions WHERE actor_ref = $1",
            &reference
        ) > 0
    );
    for outbox in ["notification_outbox", "rule_event_outbox", "webhook_outbox"] {
        let n = count(
            &pool,
            &format!(
                "SELECT count(*) AS n FROM {outbox} o JOIN sync_actions s ON s.sync_id = o.sync_id \
                 WHERE s.actor_ref = $1"
            ),
            &reference,
        );
        assert_eq!(n, 0, "{outbox}");
    }
    // The choices are fixed once tickets are written.
    let (status, _) = admin(
        &pool,
        ws,
        TestRequest::put()
            .uri(&format!("/api/admin/import/{id}/helpdesk/mapping"))
            .set_json(serde_json::json!({ "numbers": "keep" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Someone edits one ticket here; Remove keeps it and deletes the other.
    let vpn = landed
        .iter()
        .find(|t| t.title == "VPN drops every hour")
        .expect("solved ticket");
    run_in_workspace(&pool, REF, ws.workspace_id, |c| {
        backend::repository::tickets::update_ticket_partial(
            c,
            vpn.id,
            backend::models::TicketUpdate {
                title: Some("VPN drops every hour (edited)".into()),
                ..Default::default()
            },
            None,
        )
        .map_err(|e| diesel::result::Error::QueryBuilderError(e.to_string().into()))
    })
    .expect("edit");
    let (status, preview) = admin(
        &pool,
        ws,
        TestRequest::get().uri(&format!("/api/admin/import/{id}/helpdesk/remove")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(
        preview["removable"],
        serde_json::json!([laptop.number]),
        "{preview}"
    );
    assert_eq!(preview["kept"][0]["reason"], "changed_here", "{preview}");
    let (status, job) = admin(
        &pool,
        ws,
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/remove")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert_eq!(job["remove_result"]["deleted"], 1, "{job}");
    let left = tickets_in(&pool, ws);
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].id, vpn.id);
    let (status, _) = admin(
        &pool,
        ws,
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/remove")),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "once");

    // Import again: the removed ticket comes back; the kept one is there.
    let again = uploaded(&pool, ws, &format!("source=bundle&again={id}")).await;
    let (_, survey) = admin(
        &pool,
        ws,
        TestRequest::get().uri(&format!("/api/admin/import/{again}/helpdesk/survey")),
    )
    .await;
    assert_eq!(survey["again_of"], id.as_str());
    assert_eq!(survey["survey"]["tickets_imported_already"], 1, "{survey}");
    let (_, mapping) = admin(
        &pool,
        ws,
        TestRequest::get().uri(&format!("/api/admin/import/{again}/helpdesk/mapping")),
    )
    .await;
    assert_eq!(
        mapping["choices"]["numbers"], "after",
        "last time's choices"
    );
}

#[actix_web::test]
async fn an_upload_past_the_cap_or_not_a_bundle_is_refused_with_no_job() {
    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let ws = &import_workspaces(&pool).a;
    let jobs = || {
        count(
            &pool,
            "SELECT count(*) AS n FROM import_jobs WHERE job_type = $1",
            "helpdesk",
        )
    };

    let zip = bundle_zip();
    let (status, body, _) = call(
        &pool,
        ws,
        ws.admin_uuid,
        upload_request("source=bundle", &zip),
        Some(zip.len() as u64 / 2),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(jobs(), 0);

    let (status, body) = admin(&pool, ws, upload_request("source=bundle", b"plain text")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(body["code"], "helpdesk_upload_not_zip", "{body}");
    assert_eq!(jobs(), 0);

    let (status, _) = admin(&pool, ws, upload_request("source=zendesk", &zip)).await;
    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "an export needs its subdomain"
    );

    // A zip that isn't a bundle: the job records why.
    let not_bundle = crate::imports_docs_flow::zip_of(&[("notes.txt", b"hello")]);
    let (status, job) = admin(&pool, ws, upload_request("source=bundle", &not_bundle)).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{job}");
    let id = job["id"].as_str().expect("id").to_string();
    let job = wait_out_of(&pool, ws, &id, "checking").await;
    assert_eq!(job["status"], "failed", "{job}");
    assert!(
        job["error_message"]
            .as_str()
            .is_some_and(|m| m.contains("manifest")),
        "{job}"
    );
}
