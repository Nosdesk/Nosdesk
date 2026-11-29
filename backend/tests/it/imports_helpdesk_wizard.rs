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

use backend::sync::actor::ActorContext;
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
    call_limited(
        pool,
        ws,
        user,
        req,
        Hooks {
            cap,
            ..Default::default()
        },
    )
    .await
}

/// What a test app sets other than the configured bounds.
#[derive(Default, Clone)]
struct Hooks {
    cap: Option<u64>,
    max_people: Option<u64>,
    max_tickets: Option<u64>,
    max_record_bytes: Option<u64>,
    slots: Option<backend::services::imports::helpdesk::limits::StepSlots>,
}

async fn call_limited(
    pool: &TestPool,
    ws: &WorkspaceSeed,
    user: Uuid,
    req: TestRequest,
    hooks: Hooks,
) -> (StatusCode, serde_json::Value, Vec<u8>) {
    let Hooks {
        cap,
        max_people,
        max_tickets,
        max_record_bytes,
        slots,
    } = hooks;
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
            backend::handlers::imports_helpdesk::UploadCap(cap.unwrap_or_else(
                backend::services::imports::helpdesk::limits::configured_upload_cap,
            )),
        ))
        .app_data(web::Data::new(
            backend::handlers::imports_helpdesk::MaxPeople(
                max_people.unwrap_or_else(backend::services::imports::helpdesk::limits::max_people),
            ),
        ))
        .app_data(web::Data::new(
            backend::handlers::imports_helpdesk::MaxTickets(
                max_tickets
                    .unwrap_or_else(backend::services::imports::helpdesk::limits::max_tickets),
            ),
        ))
        .app_data(web::Data::new(
            backend::handlers::imports_helpdesk::MaxRecordBytes(
                max_record_bytes
                    .unwrap_or_else(backend::services::imports::helpdesk::limits::max_record_bytes),
            ),
        ))
        .app_data(web::Data::new(slots.unwrap_or_else(|| {
            // Each test its own, so one test's held slots never refuse
            // another's steps.
            backend::services::imports::helpdesk::limits::StepSlots::new(64)
        })));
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
    bundle_zip_with(|_| {})
}

/// [`bundle_zip`], with the bundle's files changed by `tweak` first.
fn bundle_zip_with(tweak: impl FnOnce(&std::path::Path)) -> Vec<u8> {
    let dir = tempfile::tempdir().expect("dir");
    let bundle = write_bundle(dir.path(), &tickets());
    tweak(bundle.root());
    let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for name in [
        "manifest.json",
        "people.jsonl",
        "tickets.jsonl",
        "organizations.jsonl",
    ] {
        if !bundle.root().join(name).exists() {
            continue;
        }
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
    // and nothing kept: no account, seat, tag, placeholder or mapping.
    let snapshot = || {
        [
            "SELECT count(*) AS n FROM users WHERE $1 = $1",
            "SELECT count(*) AS n FROM workspace_members WHERE $1 = $1",
            "SELECT count(*) AS n FROM tags WHERE $1 = $1",
            "SELECT count(*) AS n FROM user_emails WHERE $1 = $1",
            "SELECT count(*) AS n FROM import_source_ids WHERE $1 = $1",
            "SELECT count(*) AS n FROM tickets WHERE $1 = $1",
        ]
        .map(|sql| count(&pool, sql, ""))
    };
    let before_check = snapshot();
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
    assert_eq!(snapshot(), before_check, "the samples rolled back whole");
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

    // Run. Everything written from here to the report is the import's.
    let newest = count(
        &pool,
        "SELECT COALESCE(max(sync_id), 0) AS n FROM sync_actions WHERE $1 = $1",
        "",
    );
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

    // Quiet by what the rows are about, not only by who wrote them: no
    // outbox took a row of the run's, whichever ticket or person it names.
    let written = count(
        &pool,
        &format!("SELECT count(*) AS n FROM sync_actions WHERE sync_id > {newest} AND $1 = $1"),
        "",
    );
    assert!(written > 0);
    for outbox in ["notification_outbox", "rule_event_outbox", "webhook_outbox"] {
        let n = count(
            &pool,
            &format!(
                "SELECT count(*) AS n FROM {outbox} o JOIN sync_actions s ON s.sync_id = o.sync_id \
                 WHERE s.sync_id > {newest} AND $1 = $1"
            ),
            "",
        );
        assert_eq!(n, 0, "{outbox} took a row of the run");
    }
    // The copy and the upload go once the import is done.
    let job_id: Uuid = id.parse().expect("id");
    assert!(
        !backend::services::imports::helpdesk::workdir::dir(ws.workspace_id, job_id).exists(),
        "the unpacked copy is gone"
    );
    let scoped = backend::utils::storage::WorkspaceScopedStorage::new(
        STORAGE.with(|s| s.clone()),
        ws.workspace_id,
    );
    {
        use backend::utils::storage::Storage;
        assert!(
            scoped
                .get_file(&backend::services::imports::helpdesk::job::upload_key(
                    job_id
                ))
                .await
                .is_err(),
            "the upload is gone"
        );
    }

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
    let before_remove = count(
        &pool,
        "SELECT COALESCE(max(sync_id), 0) AS n FROM sync_actions WHERE $1 = $1",
        "",
    );
    let (status, job) = admin(
        &pool,
        ws,
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/remove")),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{job}");
    assert_eq!(job["status"], "removing", "{job}");
    let job = wait_out_of(&pool, ws, &id, "removing").await;
    assert_eq!(job["status"], "done", "{job}");
    assert_eq!(job["remove_result"]["deleted"], 1, "{job}");
    assert_eq!(
        job["remove_result"]["kept"][0]["reason"], "changed_here",
        "{job}"
    );
    // The removal is quiet too.
    for outbox in ["notification_outbox", "rule_event_outbox", "webhook_outbox"] {
        let n = count(
            &pool,
            &format!(
                "SELECT count(*) AS n FROM {outbox} o JOIN sync_actions s ON s.sync_id = o.sync_id \
                 WHERE s.sync_id > {before_remove} AND s.event_type = 'ticket.deleted' AND $1 = $1"
            ),
            "",
        );
        assert_eq!(n, 0, "{outbox} took the removal's rows");
    }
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

/// Upload a bundle of `tickets`, check and run it, and answer the finished
/// job's id.
async fn imported_bundle(
    pool: &TestPool,
    ws: &WorkspaceSeed,
    tickets: &[backend::services::imports::helpdesk::bundle::Ticket],
) -> String {
    let dir = tempfile::tempdir().expect("dir");
    let bundle = write_bundle(dir.path(), tickets);
    let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for name in ["manifest.json", "people.jsonl", "tickets.jsonl"] {
        w.start_file(name, zip::write::SimpleFileOptions::default())
            .expect("entry");
        w.write_all(&std::fs::read(bundle.root().join(name)).expect("read"))
            .expect("write");
    }
    let zip = w.finish().expect("zip").into_inner();
    let (status, job) = admin(pool, ws, upload_request("source=bundle", &zip)).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{job}");
    let id = job["id"].as_str().expect("id").to_string();
    assert_eq!(
        wait_out_of(pool, ws, &id, "checking").await["status"],
        "parsed"
    );
    checked_and_run(pool, ws, &id).await;
    id
}

async fn checked_and_run(pool: &TestPool, ws: &WorkspaceSeed, id: &str) {
    let (status, job) = admin(
        pool,
        ws,
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/check")),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{job}");
    let job = wait_out_of(pool, ws, id, "checking").await;
    assert_eq!(job["status"], "dry_run_done", "{job}");
    let (status, job) = admin(
        pool,
        ws,
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/run")),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{job}");
    let job = wait_out_of(pool, ws, id, "committing").await;
    assert_eq!(job["status"], "done", "{job}");
}

fn exec(pool: &TestPool, sql: &str) {
    diesel::sql_query(sql)
        .execute(&mut pool.get().expect("conn"))
        .expect(sql);
}

/// Every wizard route is a workspace admin's, and a job of another
/// workspace is not found.
#[actix_web::test]
async fn every_route_is_admin_only_and_scoped_to_its_workspace() {
    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let seeded = import_workspaces(&pool);
    let (a, b) = (&seeded.a, &seeded.b);
    let id = uploaded(&pool, a, "source=bundle").await;
    let routes: Vec<TestRequest> = vec![
        TestRequest::get().uri(&format!("/api/admin/import/{id}/helpdesk/survey")),
        TestRequest::get().uri(&format!("/api/admin/import/{id}/helpdesk/people")),
        TestRequest::put()
            .uri(&format!("/api/admin/import/{id}/helpdesk/people"))
            .set_json(serde_json::json!({})),
        TestRequest::get().uri(&format!("/api/admin/import/{id}/helpdesk/mapping")),
        TestRequest::put()
            .uri(&format!("/api/admin/import/{id}/helpdesk/mapping"))
            .set_json(serde_json::json!({})),
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/check")),
        TestRequest::get().uri(&format!("/api/admin/import/{id}/helpdesk/plan")),
        TestRequest::get().uri(&format!("/api/admin/import/{id}/helpdesk/samples")),
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/run")),
        TestRequest::get().uri(&format!("/api/admin/import/{id}/helpdesk/report")),
        TestRequest::get().uri(&format!("/api/admin/import/{id}/helpdesk/remove")),
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/remove")),
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/cancel")),
    ];
    for req in routes {
        let (status, body, _) = call(&pool, a, a.member_uuid, req, None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    }
    for uri in [
        format!("/api/admin/import/{id}/helpdesk/survey"),
        format!("/api/admin/import/{id}/helpdesk/mapping"),
        format!("/api/admin/import/{id}/helpdesk/remove"),
    ] {
        let (status, body, _) =
            call(&pool, b, b.admin_uuid, TestRequest::get().uri(&uri), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}: {body}");
    }
    let (status, _, _) = call(
        &pool,
        b,
        b.admin_uuid,
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/cancel")),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// What someone did here after the import keeps a ticket from removal:
/// a reply, a project, a linked asset, a merge.
#[actix_web::test]
async fn removal_keeps_tickets_touched_here() {
    use backend::services::imports::helpdesk::bundle::Ticket;
    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let ws = &import_workspaces(&pool).a;
    let mut more: Vec<Ticket> = tickets();
    for (n, id) in [(103, "103"), (104, "104"), (105, "105")] {
        let mut t = more[1].clone();
        t.source_id = id.into();
        t.number = Some(n);
        for (i, c) in t.comments.iter_mut().enumerate() {
            c.source_id = format!("{id}-c{i}");
        }
        more.push(t);
    }
    let id = imported_bundle(&pool, ws, &more).await;
    let landed = tickets_in(&pool, ws);
    assert_eq!(landed.len(), 5, "{landed:?}");
    let (t1, t2, t3, t4, t5) = (
        landed[0].id,
        landed[1].id,
        landed[2].id,
        landed[3].id,
        landed[4].id,
    );
    run_in_workspace(&pool, REF, ws.workspace_id, |c| {
        let asset = crate::common::insert_stock_asset(c, "Laptop");
        backend::repository::comments::create_comment(
            c,
            backend::models::NewComment {
                content: "<p>Any news?</p>".into(),
                ticket_id: t1,
                user_uuid: ws.admin_uuid,
                ..Default::default()
            },
            None,
        )?;
        let project = backend::repository::projects::create_project(
            c,
            backend::models::NewProject {
                name: "Refresh".into(),
                description: None,
                status: backend::models::ProjectStatus::Active,
                start_date: None,
                end_date: None,
            },
            None,
        )?;
        backend::repository::projects::add_ticket_to_project(c, project.id, t2)?;
        backend::repository::tickets::add_device_to_ticket(c, t3, asset)?;
        Ok::<_, diesel::result::Error>(())
    })
    .expect("touch tickets");
    {
        let mut conn = pool.get().expect("conn");
        let actor = ActorContext::user(ws.admin_uuid, None).with_workspace(ws.workspace_id);
        backend::sync::session::with_actor_context::<_, diesel::result::Error>(
            &mut conn,
            &actor,
            |c| {
                backend::repository::ticket_merge::execute_merge(
                    c,
                    backend::repository::ticket_merge::MergeInput {
                        destination_ticket_id: t5,
                        source_ticket_ids: vec![t4],
                        reason: None,
                        notify_customer: false,
                        expected_state: Vec::new(),
                        marker_body: None,
                    },
                    &actor,
                )
                .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))?;
                Ok(())
            },
        )
        .expect("merge");
    }
    let (status, preview) = admin(
        &pool,
        ws,
        TestRequest::get().uri(&format!("/api/admin/import/{id}/helpdesk/remove")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(preview["removable"], serde_json::json!([]), "{preview}");
    let reasons: std::collections::BTreeMap<i64, String> = preview["kept"]
        .as_array()
        .expect("kept")
        .iter()
        .map(|k| {
            (
                k["ticket_id"].as_i64().unwrap(),
                k["reason"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(
        reasons.get(&(t1 as i64)).map(String::as_str),
        Some("changed_here"),
        "{preview}"
    );
    for t in [t2, t3] {
        assert_eq!(
            reasons.get(&(t as i64)).map(String::as_str),
            Some("linked"),
            "{preview}"
        );
    }
    for t in [t4, t5] {
        assert_eq!(
            reasons.get(&(t as i64)).map(String::as_str),
            Some("merged"),
            "{preview}"
        );
    }
}

/// A Zendesk export through the wizard: its subdomain stored as Zendesk
/// spells it, nothing fetched at the survey, the run imports it, and a run
/// that died part way is put back and carries on.
#[actix_web::test]
async fn a_zendesk_export_imports_through_the_wizard_and_resumes_after_a_stall() {
    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let ws = &import_workspaces(&pool).a;
    let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    w.start_file(
        "export_2026_11_29_abc_1",
        zip::write::SimpleFileOptions::default(),
    )
    .expect("entry");
    for line in [
        serde_json::json!({"user": {"id": 2, "name": "Alex Agent", "email": "agent@acme.test", "role": "agent"}}),
        serde_json::json!({"user": {"id": 3, "name": "Cara", "email": "cara@customer.test", "role": "end-user"}}),
        serde_json::json!({"ticket": {
            "id": 201, "subject": "Printer", "status": "solved", "requester_id": 3, "assignee_id": 2,
            "created_at": "2023-05-01T09:00:00Z", "updated_at": "2023-05-02T09:00:00Z",
            "comments": [
                {"id": 2001, "author_id": 3, "public": true, "created_at": "2023-05-01T09:00:00Z",
                 "html_body": "<p>It jams</p>",
                 "attachments": [{"id": 5001, "file_name": "jam.txt", "size": 5,
                                  "content_url": "http://files.invalid/5001"}]},
                {"id": 2002, "author_id": 2, "public": true, "created_at": "2023-05-01T10:00:00Z",
                 "html_body": "<p>Fixed</p>"}
            ]
        }}),
    ] {
        writeln!(w, "{line}").expect("line");
    }
    let zip = w.finish().expect("zip").into_inner();
    let (status, job) = admin(
        &pool,
        ws,
        upload_request("source=zendesk&subdomain=Acme.Zendesk.com", &zip),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{job}");
    let id = job["id"].as_str().expect("id").to_string();
    let job = wait_out_of(&pool, ws, &id, "checking").await;
    assert_eq!(job["status"], "parsed", "{job}");
    assert_eq!(job["source"]["subdomain"], "acme", "{job}");
    assert_eq!(job["source"]["survey"]["tickets"], 1, "{job}");
    assert_eq!(job["source"]["survey"]["scope"], "acme", "{job}");

    // The check, then a run that died: put back on the next read.
    let (status, job) = admin(
        &pool,
        ws,
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/check")),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{job}");
    assert_eq!(
        wait_out_of(&pool, ws, &id, "checking").await["status"],
        "dry_run_done"
    );
    exec(
        &pool,
        &format!(
            "UPDATE import_jobs SET status = 'committing', updated_at = now() - interval '10 minutes' \
             WHERE id = '{id}'"
        ),
    );
    let (_, job) = admin(
        &pool,
        ws,
        TestRequest::get().uri(&format!("/api/admin/import/{id}")),
    )
    .await;
    assert_eq!(job["status"], "failed", "{job}");
    assert!(
        job["error_message"]
            .as_str()
            .is_some_and(|m| m.contains("Run it again")),
        "{job}"
    );

    let (status, job) = admin(
        &pool,
        ws,
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/run")),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{job}");
    let job = wait_out_of(&pool, ws, &id, "committing").await;
    assert_eq!(job["status"], "done", "{job}");
    let landed = tickets_in(&pool, ws);
    assert_eq!(landed.len(), 1, "{landed:?}");
    assert_eq!(landed[0].title, "Printer");
    let (_, report) = admin(
        &pool,
        ws,
        TestRequest::get().uri(&format!("/api/admin/import/{id}/helpdesk/report")),
    )
    .await;
    assert_eq!(report["tickets_written"], 1, "{report}");
}

/// A running step is cancelled: the job says so, the copy goes, and there is
/// then nothing to cancel. One step at a time per workspace.
#[actix_web::test]
async fn a_running_step_is_cancelled_and_holds_the_workspace_while_it_runs() {
    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let ws = &import_workspaces(&pool).a;
    let id = uploaded(&pool, ws, "source=bundle").await;
    let second = uploaded(&pool, ws, "source=bundle").await;
    let job_id: Uuid = id.parse().expect("id");
    let dir = backend::services::imports::helpdesk::workdir::dir(ws.workspace_id, job_id);
    assert!(dir.exists(), "the survey left its copy");

    // As if a run were going: the other job can't start a step, nor can a
    // new upload.
    exec(
        &pool,
        &format!("UPDATE import_jobs SET status = 'committing' WHERE id = '{id}'"),
    );
    let (status, body) = admin(
        &pool,
        ws,
        TestRequest::post().uri(&format!("/api/admin/import/{second}/helpdesk/check")),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    let (status, body) = admin(&pool, ws, upload_request("source=bundle", &bundle_zip())).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");

    let (status, job) = admin(
        &pool,
        ws,
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/cancel")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert_eq!(job["status"], "failed", "{job}");
    assert_eq!(job["error_message"], "Cancelled.", "{job}");
    assert!(!dir.exists(), "the copy goes with the cancel");
    let (status, _) = admin(
        &pool,
        ws,
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/cancel")),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "nothing left to cancel");

    // The workspace is free again.
    let (status, body) = admin(
        &pool,
        ws,
        TestRequest::post().uri(&format!("/api/admin/import/{second}/helpdesk/check")),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    wait_out_of(&pool, ws, &second, "checking").await;
}

/// The unpacked copy goes on every way a job ends or is abandoned: a failed
/// survey, a delete, and the sweep for jobs gone, ended or idle and for
/// partial copies a dead step left.
#[actix_web::test]
async fn the_unpacked_copy_goes_whenever_its_job_ends() {
    use backend::services::imports::helpdesk::workdir;
    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let ws = &import_workspaces(&pool).a;

    // A failed survey leaves no copy and no partial one.
    let not_bundle = crate::imports_docs_flow::zip_of(&[("notes.txt", b"hello")]);
    let (_, job) = admin(&pool, ws, upload_request("source=bundle", &not_bundle)).await;
    let failed = job["id"].as_str().expect("id").to_string();
    assert_eq!(
        wait_out_of(&pool, ws, &failed, "checking").await["status"],
        "failed"
    );
    let failed_id: Uuid = failed.parse().expect("id");
    let parent = workdir::root().join(ws.workspace_id.to_string());
    let leftovers = std::fs::read_dir(&parent)
        .map(|d| {
            d.flatten()
                .filter(|e| e.file_name().to_string_lossy().starts_with(&failed))
                .count()
        })
        .unwrap_or(0);
    assert_eq!(leftovers, 0, "nothing of the failed survey is left");
    assert!(!workdir::dir(ws.workspace_id, failed_id).exists());

    // A delete takes the copy.
    let id = uploaded(&pool, ws, "source=bundle").await;
    let job_id: Uuid = id.parse().expect("id");
    assert!(workdir::dir(ws.workspace_id, job_id).exists());
    let (status, _) = admin(
        &pool,
        ws,
        TestRequest::delete().uri(&format!("/api/admin/import/{id}")),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(
        !workdir::dir(ws.workspace_id, job_id).exists(),
        "the delete took the copy"
    );

    // The sweep, in a root of its own.
    let root = tempfile::tempdir().expect("root");
    let ws_dir = root.path().join(ws.workspace_id.to_string());
    std::fs::create_dir_all(&ws_dir).expect("ws dir");
    let gone = ws_dir.join(Uuid::now_v7().to_string());
    std::fs::create_dir_all(&gone).expect("gone");
    let kept_job = uploaded(&pool, ws, "source=bundle").await;
    let kept = ws_dir.join(&kept_job);
    std::fs::create_dir_all(&kept).expect("kept");
    let idle_job = uploaded(&pool, ws, "source=bundle").await;
    exec(
        &pool,
        &format!(
            "UPDATE import_jobs SET updated_at = now() - interval '2 days' WHERE id = '{idle_job}'"
        ),
    );
    let idle = ws_dir.join(&idle_job);
    std::fs::create_dir_all(&idle).expect("idle");
    let stale = ws_dir.join(format!("{kept_job}.{}.partial", Uuid::now_v7().simple()));
    std::fs::create_dir_all(&stale).expect("stale");
    std::fs::File::open(&stale)
        .expect("open")
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(7 * 3600))
        .expect("age it");
    // Files of others in a shared root are never touched.
    let stray = root.path().join("not-a-workspace");
    std::fs::write(&stray, b"x").expect("stray");
    let neighbour = ws_dir.join("notes.txt");
    std::fs::write(&neighbour, b"x").expect("neighbour");
    let lookalike = ws_dir.join(format!("{}.backup", Uuid::now_v7()));
    std::fs::create_dir_all(&lookalike).expect("lookalike");

    let removed = workdir::sweep_in(&pool, root.path()).expect("sweep");
    assert_eq!(removed, 3, "gone, idle and the stale partial");
    assert!(!gone.exists() && !idle.exists() && !stale.exists());
    assert!(
        stray.exists() && neighbour.exists() && lookalike.exists(),
        "others' files stay"
    );
    assert!(kept.exists(), "a job waiting on its admin keeps its copy");
}

fn zendesk_export(lines: &[serde_json::Value]) -> Vec<u8> {
    let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    w.start_file(
        "export_2026_11_29_abc_1",
        zip::write::SimpleFileOptions::default(),
    )
    .expect("entry");
    for line in lines {
        writeln!(w, "{line}").expect("line");
    }
    w.finish().expect("zip").into_inner()
}

/// The survey of `zip` failed, saying why.
async fn survey_fails(
    pool: &TestPool,
    ws: &WorkspaceSeed,
    query: &str,
    zip: &[u8],
    cap: Option<u64>,
    max_people: Option<u64>,
) -> String {
    survey_fails_with(
        pool,
        ws,
        query,
        zip,
        Hooks {
            cap,
            max_people,
            ..Default::default()
        },
    )
    .await
}

async fn survey_fails_with(
    pool: &TestPool,
    ws: &WorkspaceSeed,
    query: &str,
    zip: &[u8],
    hooks: Hooks,
) -> String {
    let (status, job, _) =
        call_limited(pool, ws, ws.admin_uuid, upload_request(query, zip), hooks).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{job}");
    let id = job["id"].as_str().expect("id").to_string();
    let job = wait_out_of(pool, ws, &id, "checking").await;
    assert_eq!(job["status"], "failed", "{job}");
    job["error_message"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

/// An export of many small people is refused at the survey by count, not
/// read into memory whole; so is a bundle zip or export past the ratio,
/// the entry count or the total it may unpack to.
#[actix_web::test]
async fn exports_and_bundles_past_their_bounds_are_refused_at_the_survey() {
    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let ws = &import_workspaces(&pool).a;

    // Many people, a small file.
    let mut lines: Vec<serde_json::Value> = (0..50)
        .map(|i| serde_json::json!({"user": {"id": i, "name": "P", "role": "end-user"}}))
        .collect();
    lines.push(
        serde_json::json!({"ticket": {"id": 1, "subject": "x", "status": "open",
        "created_at": "2023-05-01T09:00:00Z", "comments": []}}),
    );
    let message = survey_fails(
        &pool,
        ws,
        "source=zendesk&subdomain=acme",
        &zendesk_export(&lines),
        None,
        Some(20),
    )
    .await;
    assert!(message.contains("more than 20 people"), "{message}");

    // A bomb: past the ratio, through either path.
    let bomb = crate::imports_docs_flow::zip_of(&[
        ("manifest.json", b"{}"),
        ("tickets.jsonl", &vec![b'\n'; 4 * 1024 * 1024]),
    ]);
    for query in ["source=bundle", "source=zendesk&subdomain=acme"] {
        let message = survey_fails(&pool, ws, query, &bomb, None, None).await;
        assert!(!message.is_empty(), "{query}: refused with a reason");
    }

    // More than it may unpack to: a 256 KiB cap unpacks to 1 MiB at most.
    let mut seed = 7u64;
    let noisy: Vec<u8> = (0..1_200_000)
        .map(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            if seed >> 63 == 0 {
                b'a'
            } else {
                b'b'
            }
        })
        .collect();
    let big =
        crate::imports_docs_flow::zip_of(&[("manifest.json", b"{}"), ("tickets.jsonl", &noisy)]);
    assert!(big.len() < 256 * 1024, "{}", big.len());
    let message = survey_fails(&pool, ws, "source=bundle", &big, Some(256 * 1024), None).await;
    assert!(!message.is_empty(), "refused with a reason");

    // Too many entries.
    let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    w.start_file("manifest.json", zip::write::SimpleFileOptions::default())
        .expect("entry");
    for i in 0..=backend::services::imports::helpdesk::limits::MAX_ENTRIES {
        w.start_file(
            format!("files/f{i}"),
            zip::write::SimpleFileOptions::default(),
        )
        .expect("entry");
    }
    let many = w.finish().expect("zip").into_inner();
    let message = survey_fails(&pool, ws, "source=bundle", &many, None, None).await;
    assert!(!message.is_empty(), "refused with a reason");
}

/// A step whose process died doesn't hold the workspace: the next step to
/// start puts it back, and so does the scheduled sweep.
#[actix_web::test]
async fn a_stalled_step_is_put_back_by_the_next_step_and_by_the_sweep() {
    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let ws = &import_workspaces(&pool).a;
    let dead = uploaded(&pool, ws, "source=bundle").await;
    let next = uploaded(&pool, ws, "source=bundle").await;
    let stall = |id: &str| {
        exec(
            &pool,
            &format!(
                "UPDATE import_jobs SET status = 'committing', step_id = gen_random_uuid(), \
                 updated_at = now() - interval '10 minutes' WHERE id = '{id}'"
            ),
        )
    };
    let status_of = |id: &str| -> String {
        #[derive(QueryableByName)]
        struct S {
            #[diesel(sql_type = Text)]
            status: String,
        }
        diesel::sql_query(format!("SELECT status FROM import_jobs WHERE id = '{id}'"))
            .get_result::<S>(&mut pool.get().expect("conn"))
            .expect("status")
            .status
    };

    stall(&dead);
    let (status, body) = admin(
        &pool,
        ws,
        TestRequest::post().uri(&format!("/api/admin/import/{next}/helpdesk/check")),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::ACCEPTED,
        "the stalled step is put back: {body}"
    );
    assert_eq!(status_of(&dead), "failed");
    wait_out_of(&pool, ws, &next, "checking").await;

    stall(&dead);
    let settled =
        backend::services::imports::helpdesk::job::settle_all_stale(&pool).expect("settle");
    assert!(settled >= 1);
    assert_eq!(status_of(&dead), "failed");
}

/// A live step's beat stops it when the job is cancelled, on this instance
/// at once and from another instance at its next beat; a step's beat never
/// marks or cancels the step after it.
#[actix_web::test]
async fn a_step_beat_cancels_its_own_step_only() {
    use backend::services::imports::helpdesk::job;
    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let ws = &import_workspaces(&pool).a;
    let id = uploaded(&pool, ws, "source=bundle").await;
    let job_id: Uuid = id.parse().expect("id");
    let begin = || -> Uuid {
        run_in_workspace(&pool, REF, ws.workspace_id, |c| {
            job::begin_step(c, job_id, &["parsed"], "checking", Default::default())
        })
        .expect("begin")
        .expect("started")
        .step_id
        .expect("a step id")
    };
    let cancel_in_db = || {
        run_in_workspace(&pool, REF, ws.workspace_id, |c| job::cancel(c, job_id))
            .expect("cancel")
            .expect("was running")
    };
    let tc = backend::extractors::TenantConn::new(
        actix_web::web::Data::new(pool.clone()),
        ActorContext::system(REF).with_workspace(ws.workspace_id),
    );
    let tick = std::time::Duration::from_millis(100);

    // This instance: the cancel reaches the token at once.
    let first = begin();
    let beat = job::StepBeat::every(tc.clone(), job_id, first, tick);
    let (_, cancelled) = cancel_in_db();
    assert_eq!(cancelled, first);
    job::cancel_running(cancelled);
    assert!(beat.token().is_cancelled());
    drop(beat);

    // Another instance: only the database says so; the beat notices.
    let second = begin();
    assert_ne!(second, first);
    let beat = job::StepBeat::every(tc.clone(), job_id, second, tick);
    let stale = job::StepBeat::every(tc.clone(), job_id, first, tick);
    let token = beat.token();
    cancel_in_db();
    for _ in 0..50 {
        if token.is_cancelled() {
            break;
        }
        actix_web::rt::time::sleep(tick).await;
    }
    assert!(token.is_cancelled(), "the beat saw the job move on");
    assert!(
        stale.token().is_cancelled(),
        "an old step's beat stops on its own"
    );

    // The old step can't touch a newer one.
    let third = begin();
    let touched = run_in_workspace(&pool, REF, ws.workspace_id, |c| {
        backend::repository::imports::update_if_step(
            c,
            job_id,
            first,
            backend::models::ImportJobUpdate {
                status: Some("failed".into()),
                ..Default::default()
            },
        )
    })
    .expect("update");
    assert!(touched.is_none());
    job::cancel_running(first);
    let live = job::StepBeat::every(tc, job_id, third, tick);
    assert!(
        !live.token().is_cancelled(),
        "the old step's cancel isn't the new step's"
    );
}

/// A run cancelled after it wrote tickets can be removed; a cancelled
/// removal goes back to where it started, not running.
#[actix_web::test]
async fn remove_works_after_a_cancelled_run_and_a_cancelled_removal_steps_back() {
    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let ws = &import_workspaces(&pool).a;
    let id = imported_bundle(&pool, ws, &tickets()).await;
    let (_, job) = admin(
        &pool,
        ws,
        TestRequest::get().uri(&format!("/api/admin/import/{id}")),
    )
    .await;
    assert_eq!(job["records_committed"], 2, "{job}");

    // As if the run were still going when it was cancelled.
    exec(
        &pool,
        &format!(
            "UPDATE import_jobs SET status = 'committing', step_id = gen_random_uuid(), \
             completed_at = NULL WHERE id = '{id}'"
        ),
    );
    let (status, job) = admin(
        &pool,
        ws,
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/cancel")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert_eq!(job["status"], "failed");
    assert!(
        job["completed_at"].is_string(),
        "a run that wrote counts as run: {job}"
    );

    // A removal cancelled part way steps back to failed, no longer running.
    exec(
        &pool,
        &format!(
            "UPDATE import_jobs SET status = 'removing', step_id = gen_random_uuid(), \
             remove_result = '{{\"deleted\": 0, \"running\": true, \"back\": \"failed\"}}' \
             WHERE id = '{id}'"
        ),
    );
    let (status, job) = admin(
        &pool,
        ws,
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/cancel")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert_eq!(job["status"], "failed", "{job}");
    assert_eq!(job["remove_result"]["running"], false, "{job}");

    let (status, job) = admin(
        &pool,
        ws,
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/remove")),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{job}");
    let job = wait_out_of(&pool, ws, &id, "removing").await;
    assert_eq!(job["status"], "failed", "back where it started: {job}");
    assert_eq!(job["remove_result"]["deleted"], 2, "{job}");
    assert!(tickets_in(&pool, ws).is_empty());
}

/// A run that fails before it writes anything leaves the job as it was
/// checked: nothing written, choices still open.
#[actix_web::test]
async fn a_run_that_fails_before_writing_leaves_the_choices_open() {
    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let ws = &import_workspaces(&pool).a;
    let id = uploaded(&pool, ws, "source=bundle").await;
    let (_, _) = admin(
        &pool,
        ws,
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/check")),
    )
    .await;
    assert_eq!(
        wait_out_of(&pool, ws, &id, "checking").await["status"],
        "dry_run_done"
    );
    // The copy and the stored upload are both gone.
    let job_id: Uuid = id.parse().expect("id");
    backend::services::imports::helpdesk::workdir::discard(ws.workspace_id, job_id);
    {
        use backend::utils::storage::Storage;
        let scoped = backend::utils::storage::WorkspaceScopedStorage::new(
            STORAGE.with(|s| s.clone()),
            ws.workspace_id,
        );
        scoped
            .delete_file(&backend::services::imports::helpdesk::job::upload_key(
                job_id,
            ))
            .await
            .expect("delete upload");
    }
    let (status, _) = admin(
        &pool,
        ws,
        TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/run")),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED);
    let job = wait_out_of(&pool, ws, &id, "committing").await;
    assert_eq!(job["status"], "failed", "{job}");
    assert!(job["records_committed"].is_null(), "nothing written: {job}");
    assert!(
        job["error_message"]
            .as_str()
            .is_some_and(|m| m.contains("Upload it again")),
        "{job}"
    );
    assert!(tickets_in(&pool, ws).is_empty());
    let (status, body) = admin(
        &pool,
        ws,
        TestRequest::put()
            .uri(&format!("/api/admin/import/{id}/helpdesk/mapping"))
            .set_json(serde_json::json!({ "numbers": "after" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "the choices are still open: {body}");
}

/// More tickets, or more people named, than an import may hold stop the
/// survey with a reason, through a bundle and through a Zendesk export.
#[actix_web::test]
async fn tickets_and_people_past_their_bounds_stop_the_survey() {
    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let ws = &import_workspaces(&pool).a;
    let bounded = |max_tickets, max_people| Hooks {
        max_tickets,
        max_people,
        ..Default::default()
    };

    let message = survey_fails_with(
        &pool,
        ws,
        "source=bundle",
        &bundle_zip(),
        bounded(Some(1), None),
    )
    .await;
    assert!(message.contains("more than 1 tickets"), "{message}");
    let message = survey_fails_with(
        &pool,
        ws,
        "source=bundle",
        &bundle_zip(),
        bounded(None, Some(1)),
    )
    .await;
    assert!(message.contains("more than 1 people"), "{message}");

    let lines: Vec<serde_json::Value> = (1..=5)
        .map(|i| {
            serde_json::json!({"ticket": {"id": i, "subject": "x", "status": "open",
                "requester_id": 100 + i, "created_at": "2023-05-01T09:00:00Z", "comments": []}})
        })
        .collect();
    let message = survey_fails_with(
        &pool,
        ws,
        "source=zendesk&subdomain=acme",
        &zendesk_export(&lines),
        bounded(Some(2), None),
    )
    .await;
    assert!(message.contains("more than 2 tickets"), "{message}");
}

/// A survey, a check or a run takes one of the server's slots for
/// memory-heavy steps, across every workspace; with none free it is
/// refused saying why, and leaves nothing behind.
#[actix_web::test]
async fn a_step_needs_a_slot_and_is_refused_with_the_reason_when_none_is_free() {
    use backend::services::imports::helpdesk::limits::StepSlots;
    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let ws = &import_workspaces(&pool).a;
    let slots = StepSlots::new(1);
    let with = |req: TestRequest| {
        let hooks = Hooks {
            slots: Some(slots.clone()),
            ..Default::default()
        };
        let pool = pool.clone();
        async move { call_limited(&pool, ws, ws.admin_uuid, req, hooks).await }
    };
    let jobs = || {
        count(
            &pool,
            "SELECT count(*) AS n FROM import_jobs WHERE job_type = $1",
            "helpdesk",
        )
    };

    let held = slots.take().expect("the one slot");
    let (status, body, _) = with(upload_request("source=bundle", &bundle_zip())).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["code"], "helpdesk_import_server_busy", "{body}");
    assert!(
        body["error"]
            .as_str()
            .is_some_and(|m| m.contains("as many helpdesk import steps")),
        "{body}"
    );
    assert_eq!(jobs(), 0, "no job is left behind");

    drop(held);
    let (status, job, _) = with(upload_request("source=bundle", &bundle_zip())).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{job}");
    let id = job["id"].as_str().expect("id").to_string();
    assert_eq!(
        wait_out_of(&pool, ws, &id, "checking").await["status"],
        "parsed"
    );

    let held = slots.take().expect("the survey gave its slot back");
    let check = || TestRequest::post().uri(&format!("/api/admin/import/{id}/helpdesk/check"));
    let (status, body, _) = with(check()).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["code"], "helpdesk_import_server_busy", "{body}");
    let (_, job) = admin(
        &pool,
        ws,
        TestRequest::get().uri(&format!("/api/admin/import/{id}")),
    )
    .await;
    assert_eq!(job["status"], "parsed", "the refused check didn't start");

    drop(held);
    let (status, body, _) = with(check()).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    wait_out_of(&pool, ws, &id, "checking").await;
}

/// A step a later step has overtaken finishes without leaving anything:
/// it can't remove the later step's unpacked copy or overwrite its files,
/// and records nothing on the job. The step the job names does all three.
#[actix_web::test]
async fn an_overtaken_step_leaves_the_later_steps_copy_and_files_alone() {
    use backend::services::imports::helpdesk::{job, workdir};
    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let ws = &import_workspaces(&pool).a;
    let id = uploaded(&pool, ws, "source=bundle").await;
    let job_id: Uuid = id.parse().expect("id");
    let begin = || -> Uuid {
        run_in_workspace(&pool, REF, ws.workspace_id, |c| {
            job::begin_step(
                c,
                job_id,
                &["parsed", "dry_run_done", "failed"],
                "checking",
                Default::default(),
            )
        })
        .expect("begin")
        .expect("started")
        .step_id
        .expect("a step id")
    };
    let old = begin();
    run_in_workspace(&pool, REF, ws.workspace_id, |c| job::cancel(c, job_id))
        .expect("cancel")
        .expect("was running");
    let new = begin();

    // The new step's copy and report.
    let copy = workdir::dir(ws.workspace_id, job_id);
    std::fs::create_dir_all(&copy).expect("copy");
    let files = tempfile::tempdir().expect("files");
    let report = files.path().join("report.json");
    std::fs::write(&report, b"new").expect("report");

    let finish = |step: Uuid, status: &str| -> bool {
        let report = report.clone();
        let ws_id = ws.workspace_id;
        run_in_workspace(&pool, REF, ws.workspace_id, |c| {
            job::finish_step(
                c,
                job_id,
                step,
                backend::models::ImportJobUpdate {
                    status: Some(status.to_string()),
                    ..Default::default()
                },
                move || {
                    std::fs::write(&report, b"old").expect("write");
                    workdir::discard(ws_id, job_id);
                },
            )
        })
        .expect("finish")
    };
    assert!(!finish(old, "failed"), "the old step was overtaken");
    assert!(copy.exists(), "the new step's copy stays");
    assert_eq!(std::fs::read(&report).expect("report"), b"new");
    let (_, job) = admin(
        &pool,
        ws,
        TestRequest::get().uri(&format!("/api/admin/import/{id}")),
    )
    .await;
    assert_eq!(job["status"], "checking", "nothing recorded: {job}");

    assert!(finish(new, "dry_run_done"), "the job names the new step");
    assert!(!copy.exists());
    assert_eq!(std::fs::read(&report).expect("report"), b"old");
    let (_, job) = admin(
        &pool,
        ws,
        TestRequest::get().uri(&format!("/api/admin/import/{id}")),
    )
    .await;
    assert_eq!(job["status"], "dry_run_done", "{job}");
}

/// A bundle upload is read only through the bounded reader: a line past
/// the record bound, a manifest past it, or more organisations than an
/// import holds stop the survey with the reason, before more is held.
#[actix_web::test]
async fn records_manifests_and_organisations_past_their_bounds_stop_the_survey() {
    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let ws = &import_workspaces(&pool).a;
    let small = |max_people| Hooks {
        max_record_bytes: Some(4096),
        max_people,
        ..Default::default()
    };
    let append = |path: std::path::PathBuf, bytes: &[u8]| {
        use std::io::Write as _;
        std::fs::OpenOptions::new()
            .append(true)
            .open(path)
            .expect("open")
            .write_all(bytes)
            .expect("append");
    };

    // Within the bounds, the same bundle reads.
    let id = {
        let (status, job, _) = call_limited(
            &pool,
            ws,
            ws.admin_uuid,
            upload_request("source=bundle", &bundle_zip()),
            small(None),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{job}");
        job["id"].as_str().expect("id").to_string()
    };
    assert_eq!(
        wait_out_of(&pool, ws, &id, "checking").await["status"],
        "parsed"
    );

    // One ticket line of 64 KiB.
    let long_line = bundle_zip_with(|root| {
        let mut line = br#"{"source_id":""#.to_vec();
        line.extend(std::iter::repeat_n(b'x', 64 * 1024));
        line.extend_from_slice(b"\"}\n");
        append(root.join("tickets.jsonl"), &line);
    });
    let message = survey_fails_with(&pool, ws, "source=bundle", &long_line, small(None)).await;
    assert!(
        message.contains("tickets.jsonl is longer than 4096 bytes"),
        "{message}"
    );

    // A manifest of 64 KiB.
    let long_manifest = bundle_zip_with(|root| {
        let path = root.join("manifest.json");
        let mut m: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).expect("manifest")).expect("json");
        m["notes"] = serde_json::json!(["n".repeat(64 * 1024)]);
        std::fs::write(&path, serde_json::to_vec(&m).expect("json")).expect("write");
    });
    let message = survey_fails_with(&pool, ws, "source=bundle", &long_manifest, small(None)).await;
    assert!(
        message.contains("manifest.json is longer than 4096 bytes"),
        "{message}"
    );

    // More organisations than people and organisations an import holds.
    let many_orgs = bundle_zip_with(|root| {
        let lines: String = (0..50)
            .map(|i| format!("{{\"source_id\":\"o{i}\",\"name\":\"Org {i}\"}}\n"))
            .collect();
        std::fs::write(root.join("organizations.jsonl"), lines).expect("orgs");
    });
    let message = survey_fails_with(&pool, ws, "source=bundle", &many_orgs, small(Some(20))).await;
    assert!(
        message.contains("more than 20 people and organisations"),
        "{message}"
    );
}
