//! Uploads land under `NOSDESK_UPLOAD_DIR` and are served back from there.
//!
//! Boots the real server (`startup::build_server`) the way a host install
//! runs it, outside the container, with `NOSDESK_UPLOAD_DIR` pointing at a
//! temp folder. Before the local store read that variable it always wrote
//! under `/app/uploads`, so outside the container every upload failed with
//! a 500 ("Read-only file system"). Its own binary because `build_server`
//! reads the process env and marks the database initialised process-wide.

#![allow(clippy::expect_used)]

mod common;

use std::net::TcpListener;
use std::path::{Path, PathBuf};

use backend::config::Config;
use backend::startup::build_server;

/// Every file under `dir`, at any depth.
fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.push(path);
            }
        }
    }
    out
}

#[actix_web::test]
async fn an_upload_is_stored_under_nosdesk_upload_dir_and_served_back() {
    let db = common::TestDb::new();
    let redis = std::env::var("TEST_REDIS_URL").expect(
        "TEST_REDIS_URL not set. Bring up the dev stack (redis on 127.0.0.1:63799) \
         or set TEST_REDIS_URL; CI provides it.",
    );

    // The only test in this binary, so these can't race another test.
    let scratch = tempfile::tempdir().expect("scratch dir");
    let uploads = scratch.path().join("uploads");
    std::env::set_var("DATABASE_URL", db.url());
    std::env::set_var("MIGRATION_DATABASE_URL", db.url());
    std::env::set_var("REDIS_URL", &redis);
    std::env::set_var(
        "MFA_KEK_V1",
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
    );
    std::env::set_var("NOSDESK_UPLOAD_DIR", &uploads);
    // The legacy name points elsewhere: NOSDESK_UPLOAD_DIR wins.
    std::env::set_var("UPLOAD_DIR", scratch.path().join("legacy"));
    std::env::set_var("NOSDESK_STATE_DIR", scratch.path().join("state"));
    std::env::set_var("SEARCH_INDEX_PATH", scratch.path().join("search"));
    // No registry sync: it would fetch https://nosdesk.com/registry.
    std::env::set_var("NOSDESK_REGISTRY_URL", "");

    let config = Config::from_source(&|k| match k {
        "ENVIRONMENT" => Some("development".to_string()),
        "JWT_SECRET" => Some("0123456789abcdef0123456789abcdef01".to_string()),
        "REDIS_URL" => Some(redis.clone()),
        "NOSDESK_SPOOL_DIR" => Some(scratch.path().join("spool").display().to_string()),
        _ => None,
    })
    .expect("test config builds");

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    let addr = listener.local_addr().expect("local_addr");
    let built = build_server(config, listener)
        .await
        .expect("build_server boots");
    let handle = built.server.handle();
    let scheduler = built.scheduler_shutdown.clone();
    let server_task = actix_web::rt::spawn(built.server);

    // An operator seated in the bootstrap workspace, with a full API token.
    let token = {
        let mut conn = db.conn();
        let admin = common::insert_user(&mut conn, "Upload Dir Admin");
        common::seat(&mut conn, 1, admin.uuid, "admin");
        common::mint_api_token(&mut conn, &admin, "upload-dir")
    };

    let base = format!("http://{addr}");
    let client = reqwest::Client::new();

    // reqwest here has no multipart feature, so build the body by hand.
    let contents = format!("stored under NOSDESK_UPLOAD_DIR {}\n", uuid::Uuid::new_v4());
    let boundary = "nosdesk-upload-dir-boundary";
    let body = format!(
        "--{boundary}\r\n\
         Content-Disposition: form-data; name=\"files\"; filename=\"proof.txt\"\r\n\
         Content-Type: text/plain\r\n\r\n\
         {contents}\r\n\
         --{boundary}--\r\n"
    );
    let upload = client
        .post(format!("{base}/api/upload"))
        .bearer_auth(&token)
        .header(
            "Content-Type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(body)
        .send()
        .await
        .expect("POST /api/upload");
    let status = upload.status().as_u16();
    let uploaded: serde_json::Value = upload.json().await.expect("upload JSON");
    assert_eq!(status, 200, "POST /api/upload: {uploaded}");
    let url = uploaded[0]["url"].as_str().expect("upload url").to_string();

    // The file is on disk under NOSDESK_UPLOAD_DIR, and nowhere under the
    // legacy UPLOAD_DIR.
    let stored: Vec<PathBuf> = files_under(&uploads)
        .into_iter()
        .filter(|p| std::fs::read_to_string(p).ok().as_deref() == Some(contents.as_str()))
        .collect();
    assert_eq!(
        stored.len(),
        1,
        "the upload is stored once under {}: {:?}",
        uploads.display(),
        files_under(&uploads)
    );
    assert!(
        files_under(&scratch.path().join("legacy")).is_empty(),
        "nothing is written under the legacy UPLOAD_DIR when NOSDESK_UPLOAD_DIR is set"
    );

    // And it is served back from there.
    let name = url
        .strip_prefix("/uploads/temp/")
        .unwrap_or_else(|| panic!("a draft upload is in temp/: {url}"));
    let served = client
        .get(format!("{base}/api/files/temp/{name}"))
        .bearer_auth(&token)
        .send()
        .await
        .expect("GET the upload");
    assert_eq!(served.status().as_u16(), 200, "GET /api/files/temp/{name}");
    assert_eq!(served.text().await.expect("body"), contents);

    scheduler.cancel();
    handle.stop(false).await;
    let _ = server_task.await;
}
