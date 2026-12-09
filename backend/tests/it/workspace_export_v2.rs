//! A format 2 workspace export carries each person as a fixed projection with
//! their primary email and avatar, sealed or not without a password hash or
//! MFA secret, and imports back as a new workspace whose new people can sign
//! in by that email.

use actix_web::http::StatusCode;
use actix_web::test as http_test;
use diesel::prelude::*;
use diesel::sql_types::{Bool, Integer, Nullable, Text, Uuid as SqlUuid};
use uuid::Uuid;

use backend::middleware::workspace_context::DeploymentMode;
use backend::services::workspace_archive::plan::Runner;
use backend::services::workspace_archive::policy::ARCHIVE_USER_COLUMNS;
use backend::services::workspace_import::{
    import_workspace, read_archive, ArchiveContents, ImportOptions,
};
use backend::sync::actor::ActorContext;
use backend::sync::session::with_actor_bypass_context;

use crate::common::{insert_plain_user, seed_two_workspaces, test_storage, TestDb, TestPool};
use crate::workspace_export_hygiene::call_admin_route;

const PASSWORD: &str = "export-v2-password";
/// An avatar: the import takes only an image an avatar may be.
const AVATAR: &[u8] = b"RIFF\x1a\0\0\0WEBPVP8 \x0e\0\0\0";
const MFA_SECRET_HEX: &str = "5345435245544d4641";
const PASSWORD_HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$c2VjcmV0aGFzaA$c2VjcmV0aGFzaHZhbHVl";

/// A contact's addresses are its workspace's records (design §3.1, §3.2):
/// the address, whether it is the mail address there, and the workspace's
/// trust in it.
const RECORD_QUERY: &str =
    "SELECT email, is_mail_address, trust FROM person_addresses WHERE user_uuid = $1";

#[derive(QueryableByName)]
struct Record {
    #[diesel(sql_type = Text)]
    email: String,
    #[diesel(sql_type = Bool)]
    is_mail_address: bool,
    #[diesel(sql_type = Text)]
    trust: String,
}

struct Person {
    uuid: Uuid,
    primary: String,
    secondary: String,
    avatar_key: String,
}

fn add_person(pool: &TestPool, workspace_id: i32) -> Person {
    let mut conn = pool.get().expect("conn");
    let uuid = insert_plain_user(&mut conn, "Exported Person");
    let tag = Uuid::now_v7().simple().to_string();
    let primary = format!("primary-{tag}@example.com");
    let secondary = format!("secondary-{tag}@example.com");
    let avatar_key = format!("users/avatars/{uuid}_avatar.webp");
    diesel::sql_query(format!(
        "UPDATE users SET mfa_enabled = true, mfa_secret = '\\x{MFA_SECRET_HEX}'::bytea, \
         mfa_secret_kek_id = 1, avatar_url = '/uploads/{avatar_key}' WHERE uuid = $1"
    ))
    .bind::<SqlUuid, _>(uuid)
    .execute(&mut conn)
    .expect("mfa and avatar");
    diesel::sql_query(
        "INSERT INTO workspace_members (workspace_id, user_uuid, role) VALUES ($1, $2, 'member')",
    )
    .bind::<Integer, _>(workspace_id)
    .bind::<SqlUuid, _>(uuid)
    .execute(&mut conn)
    .expect("membership");
    for (email, is_primary) in [(&primary, true), (&secondary, false)] {
        diesel::sql_query(
            "INSERT INTO user_emails (user_uuid, email, is_primary, is_verified) \
             VALUES ($1, $2, $3, true)",
        )
        .bind::<SqlUuid, _>(uuid)
        .bind::<Text, _>(email)
        .bind::<Bool, _>(is_primary)
        .execute(&mut conn)
        .expect("email");
    }
    // A directory identity scoped to the workspace, with a password hash.
    diesel::sql_query(
        "INSERT INTO user_auth_identities \
           (user_uuid, provider_type, external_id, email, password_hash, metadata, workspace_id) \
         VALUES ($1, 'ldap', $2, $3, $4, '{\"dn\": \"cn=person\"}'::jsonb, $5)",
    )
    .bind::<SqlUuid, _>(uuid)
    .bind::<Text, _>(format!("cn=person-{tag}"))
    .bind::<Text, _>(&primary)
    .bind::<Text, _>(PASSWORD_HASH)
    .bind::<Integer, _>(workspace_id)
    .execute(&mut conn)
    .expect("identity");
    Person {
        uuid,
        primary,
        secondary,
        avatar_key,
    }
}

async fn export(
    pool: &TestPool,
    ws: &crate::common::WorkspaceSeed,
    password: Option<&str>,
) -> Vec<u8> {
    let (status, body) = call_admin_route(
        pool,
        ws,
        http_test::TestRequest::post()
            .uri(&format!("/api/admin/workspaces/{}/export", ws.workspace_id))
            .set_json(serde_json::json!({ "password": password })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    body.to_vec()
}

/// Every row text of every `data/` entry, for "this value is nowhere" checks.
fn all_rows(contents: &ArchiveContents) -> String {
    serde_json::to_string(&contents.tables).expect("rows")
}

#[actix_web::test]
async fn an_export_carries_people_without_credentials_and_imports() {
    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let storage = test_storage();
    let seeded = seed_two_workspaces(&mut pool.get().expect("conn"));
    let ws = &seeded.a;
    let person = add_person(&pool, ws.workspace_id);
    storage
        .put_file(AVATAR, &person.avatar_key, "image/webp")
        .await
        .expect("store avatar");
    // A second person whose avatar file is gone.
    let no_file = add_person(&pool, ws.workspace_id);

    for password in [None, Some(PASSWORD)] {
        let archive = export(&pool, ws, password).await;
        let contents = read_archive(&archive, password).expect("read archive");
        let manifest = &contents.manifest;
        assert_eq!(manifest.workspace_export_format_version, 2);
        assert_eq!(manifest.sealed, password.is_some());
        assert!(manifest.migration_version.is_some() && manifest.schema_sha256.is_some());

        // People: the projection only, sealed or not.
        let users = &contents.tables["users"];
        let row = users
            .iter()
            .find(|u| u["uuid"] == person.uuid.to_string())
            .expect("the person is exported");
        let mut keys: Vec<&str> = row
            .as_object()
            .expect("user row")
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        let mut expected = ARCHIVE_USER_COLUMNS.to_vec();
        expected.sort_unstable();
        assert_eq!(keys, expected, "sealed: {}", password.is_some());
        assert_eq!(
            row["avatar_url"],
            format!("/uploads/{}", person.avatar_key),
            "the avatar goes with its file"
        );
        let gone = users
            .iter()
            .find(|u| u["uuid"] == no_file.uuid.to_string())
            .expect("the second person is exported");
        assert!(gone["avatar_url"].is_null(), "no file, no avatar_url");

        // Primary email only.
        let emails: Vec<_> = contents.tables["user_emails"]
            .iter()
            .filter(|e| e["user_uuid"] == person.uuid.to_string())
            .collect();
        assert_eq!(emails.len(), 1, "{emails:?}");
        assert_eq!(emails[0]["email"], person.primary.as_str());
        assert_eq!(emails[0]["is_primary"], true);
        let rows = all_rows(&contents);
        assert!(!rows.contains(&person.secondary), "no secondary address");

        // No password hash or MFA secret anywhere, sealed or not.
        let identity = contents.tables["user_auth_identities"]
            .iter()
            .find(|i| i["user_uuid"] == person.uuid.to_string())
            .expect("the scoped identity is exported");
        assert!(identity.get("password_hash").is_none() && identity.get("metadata").is_none());
        assert!(!rows.contains("argon2id"), "no password hash");
        assert!(!rows.contains(MFA_SECRET_HEX), "no MFA secret");
        assert!(!rows.contains("mfa_secret"), "no MFA columns");

        // The avatar file, outside the workspace's files.
        let avatar = format!(
            "avatars/{}",
            person.avatar_key.trim_start_matches("users/avatars/")
        );
        if password.is_none() {
            let mut zip = zip::ZipArchive::new(std::io::Cursor::new(archive.clone())).expect("zip");
            let mut bytes = Vec::new();
            std::io::Read::read_to_end(
                &mut zip.by_name(&avatar).expect("avatar entry"),
                &mut bytes,
            )
            .expect("read avatar");
            assert_eq!(bytes, AVATAR);
        }
        assert_eq!(manifest.avatars.total_count, 1);
        assert!(
            !contents
                .files
                .iter()
                .any(|(name, _)| name.contains("avatars/")),
            "avatars aren't workspace files"
        );
    }

    // The sealed archive imports as a new workspace; the person, gone from
    // this server meanwhile, comes back with their primary email only and
    // without MFA or a password.
    let archive = export(&pool, ws, Some(PASSWORD)).await;
    {
        // Both people go: their identities are unique on this server.
        let mut conn = pool.get().expect("conn");
        for uuid in [person.uuid, no_file.uuid] {
            diesel::sql_query("DELETE FROM workspace_members WHERE user_uuid = $1")
                .bind::<SqlUuid, _>(uuid)
                .execute(&mut conn)
                .expect("remove membership");
            diesel::sql_query("DELETE FROM users WHERE uuid = $1")
                .bind::<SqlUuid, _>(uuid)
                .execute(&mut conn)
                .expect("remove person");
        }
    }
    let mut payload = b"--x\r\nContent-Disposition: form-data; name=\"archive\"; filename=\"ws.nosdesk\"\r\nContent-Type: application/octet-stream\r\n\r\n".to_vec();
    payload.extend_from_slice(&archive);
    payload.extend_from_slice(
        format!(
            "\r\n--x\r\nContent-Disposition: form-data; name=\"password\"\r\n\r\n{PASSWORD}\
             \r\n--x\r\nContent-Disposition: form-data; name=\"regenerate_uuids\"\r\n\r\ntrue\
             \r\n--x\r\nContent-Disposition: form-data; name=\"slug\"\r\n\r\nv2-{}\
             \r\n--x--\r\n",
            Uuid::now_v7().simple()
        )
        .as_bytes(),
    );
    let (status, body) = call_admin_route(
        &pool,
        ws,
        http_test::TestRequest::post()
            .uri("/api/admin/workspaces/import")
            .insert_header(("content-type", "multipart/form-data; boundary=x"))
            .set_payload(payload),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    let result: serde_json::Value = serde_json::from_slice(&body).expect("json");
    let imported = result["workspace_id"].as_i64().expect("workspace id") as i32;

    #[derive(QueryableByName)]
    struct Back {
        #[diesel(sql_type = Bool)]
        mfa_enabled: bool,
        #[diesel(sql_type = Nullable<Text>)]
        avatar_url: Option<String>,
    }
    #[derive(QueryableByName)]
    struct Identity {
        #[diesel(sql_type = Nullable<Text>)]
        password_hash: Option<String>,
    }
    let mut conn = pool.get().expect("conn");
    // The requester comes back as the imported workspace's contact, its
    // address that workspace's record (design §3.2, §4 flow 5).
    let records: Vec<Record> = diesel::sql_query(RECORD_QUERY)
        .bind::<SqlUuid, _>(person.uuid)
        .load(&mut conn)
        .expect("records");
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].email, person.primary);
    assert!(records[0].is_mail_address);
    assert_eq!(
        records[0].trust, "none",
        "proven again by the person in the workspace"
    );
    let back: Back = diesel::sql_query("SELECT mfa_enabled, avatar_url FROM users WHERE uuid = $1")
        .bind::<SqlUuid, _>(person.uuid)
        .get_result(&mut conn)
        .expect("the person is imported");
    assert!(!back.mfa_enabled);
    // A created account's avatar is keyed by its own uuid, which the import
    // kept here since the source's account is gone.
    assert_eq!(
        back.avatar_url,
        Some(format!("/uploads/users/{}/avatar.webp", person.uuid))
    );
    let identity: Identity = diesel::sql_query(
        "SELECT password_hash FROM user_auth_identities WHERE user_uuid = $1 AND workspace_id = $2",
    )
    .bind::<SqlUuid, _>(person.uuid)
    .bind::<Integer, _>(imported)
    .get_result(&mut conn)
    .expect("the identity is imported");
    assert_eq!(identity.password_hash, None);
}

/// An import of an export another release made is refused with the message
/// naming the release to run, not as an invalid archive.
#[actix_web::test]
async fn an_export_from_another_release_is_refused_by_name() {
    use std::io::{Read, Write};

    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let _ = test_storage();
    let seeded = seed_two_workspaces(&mut pool.get().expect("conn"));
    let ws = &seeded.a;
    let archive = export(&pool, ws, None).await;

    // Rewrite the manifest as a 1.1.1 export would have it.
    let mut source = zip::ZipArchive::new(std::io::Cursor::new(archive)).expect("zip");
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for i in 0..source.len() {
        let mut entry = source.by_index(i).expect("entry");
        let name = entry.name().expect("entry name").to_string();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).expect("read entry");
        if name == "manifest.json" {
            let mut manifest: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
            let point = backend::services::backup_upgrade::MIGRATION_PREFIXES
                .iter()
                .find(|p| p.version == "20261014060000")
                .expect("the 1.1.1 point");
            manifest["migration_version"] = point.version.into();
            manifest["schema_sha256"] = point.sha256.into();
            bytes = serde_json::to_vec(&manifest).expect("json");
        }
        out.start_file(name, zip::write::SimpleFileOptions::default())
            .expect("start");
        out.write_all(&bytes).expect("write");
    }
    let tampered = out.finish().expect("finish").into_inner();

    let mut payload = b"--x\r\nContent-Disposition: form-data; name=\"archive\"; filename=\"ws.nosdesk\"\r\nContent-Type: application/octet-stream\r\n\r\n".to_vec();
    payload.extend_from_slice(&tampered);
    payload.extend_from_slice(b"\r\n--x--\r\n");
    let (status, body) = call_admin_route(
        &pool,
        ws,
        http_test::TestRequest::post()
            .uri("/api/admin/workspaces/import")
            .insert_header(("content-type", "multipart/form-data; boundary=x"))
            .set_payload(payload),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let body = String::from_utf8_lossy(&body);
    assert!(
        body.contains("This export was made by Nosdesk 1.1.1")
            && body.contains("import it on a server running Nosdesk 1.1.1"),
        "{body}"
    );
    assert!(!body.contains("invalid archive"), "{body}");
}

/// The archive is untrusted: an imported address arrives unverified, with no
/// sign-in source, normalised, and created by whoever ran the import, whatever
/// the archive's row says.
#[actix_web::test]
async fn an_imported_email_is_unverified_whatever_the_archive_says() {
    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let _ = test_storage();
    let seeded = seed_two_workspaces(&mut pool.get().expect("conn"));
    let ws = &seeded.a;
    let person = add_person(&pool, ws.workspace_id);
    let archive = export(&pool, ws, Some(PASSWORD)).await;
    let mut contents = read_archive(&archive, Some(PASSWORD)).expect("read archive");

    let claimed = format!("  Someone.Else-{}@Example.COM ", Uuid::now_v7().simple());
    let row = contents
        .tables
        .get_mut("user_emails")
        .expect("user_emails")
        .iter_mut()
        .find(|e| e["user_uuid"] == person.uuid.to_string())
        .expect("the person's email");
    let row = row.as_object_mut().expect("email row");
    row.insert("email".to_string(), claimed.clone().into());
    row.insert("is_verified".to_string(), true.into());
    row.insert("source".to_string(), "https://login.example.com".into());
    row.insert("email_type".to_string(), "<script>".into());
    // The workspace's own record of the address (design §3.1 housekeeping)
    // claims as much: the account's own proven address, from a sign-in
    // provider, added by someone else.
    let record = contents
        .tables
        .get_mut("person_addresses")
        .expect("person_addresses")
        .iter_mut()
        .find(|e| e["user_uuid"] == person.uuid.to_string())
        .expect("the person's record");
    let record = record.as_object_mut().expect("address row");
    record.insert("email".to_string(), claimed.clone().into());
    record.insert("kind".to_string(), "own".into());
    record.insert("trust".to_string(), "own_proven".into());
    record.insert("source".to_string(), "https://login.example.com".into());
    record.insert("added_by".to_string(), Uuid::now_v7().to_string().into());

    let mut conn = pool.get().expect("conn");
    diesel::sql_query("DELETE FROM workspace_members WHERE user_uuid = $1")
        .bind::<SqlUuid, _>(person.uuid)
        .execute(&mut conn)
        .expect("remove membership");
    diesel::sql_query("DELETE FROM users WHERE uuid = $1")
        .bind::<SqlUuid, _>(person.uuid)
        .execute(&mut conn)
        .expect("remove person");
    let opts = ImportOptions {
        slug_override: Some(format!("unverified-{}", Uuid::now_v7().simple())),
        uuid_override: None,
        regenerate_uuids: true,
        mode: DeploymentMode::SelfHosted,
        runner: Runner::Operator { user: None },
    };
    let actor = ActorContext::user(ws.admin_uuid, None);
    with_actor_bypass_context(&mut conn, &actor, |c| {
        import_workspace(c, &contents, &opts)
            .map_err(|e| diesel::result::Error::QueryBuilderError(e.to_string().into()))
    })
    .expect("the archive imports");

    // The contact's record: the address alone, with no trust, whatever the
    // archive claimed (design §3.4: only a proof in the workspace raises it).
    let records: Vec<Record> = diesel::sql_query(RECORD_QUERY)
        .bind::<SqlUuid, _>(person.uuid)
        .load(&mut conn)
        .expect("records");
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].email, claimed.trim().to_lowercase());
    assert!(records[0].is_mail_address);
    assert_eq!(records[0].trust, "none", "never verified by the archive");
    #[derive(QueryableByName)]
    struct Provenance {
        #[diesel(sql_type = Text)]
        kind: String,
        #[diesel(sql_type = Nullable<Text>)]
        source: Option<String>,
        #[diesel(sql_type = Nullable<Text>)]
        added_by: Option<String>,
    }
    let provenance: Provenance = diesel::sql_query(
        "SELECT kind, source, added_by::text AS added_by FROM person_addresses WHERE user_uuid = $1",
    )
    .bind::<SqlUuid, _>(person.uuid)
    .get_result(&mut conn)
    .expect("provenance");
    assert_eq!(provenance.kind, "typed", "no account's own address");
    assert_ne!(
        provenance.source.as_deref(),
        Some("https://login.example.com"),
        "no sign-in source"
    );
    assert_ne!(
        provenance.added_by,
        Some(person.uuid.to_string()),
        "not whoever the archive names"
    );
    let global: i64 = backend::schema::user_emails::table
        .filter(backend::schema::user_emails::user_uuid.eq(person.uuid))
        .count()
        .get_result(&mut conn)
        .expect("emails");
    assert_eq!(global, 0, "nothing global for a contact");
}

/// An erased contact goes with the workspace as its tombstone: the comments
/// they wrote (whose author can't be null) still point at someone, who
/// imports erased, nameless and frozen, in either deployment mode.
#[actix_web::test]
async fn an_erased_person_moves_as_a_tombstone() {
    for mode in [DeploymentMode::SelfHosted, DeploymentMode::Hosted] {
        let db = TestDb::new();
        let pool = db.pool_with_size(4);
        let _ = test_storage();
        let seeded = seed_two_workspaces(&mut pool.get().expect("conn"));
        let ws = &seeded.a;
        let mut conn = pool.get().expect("conn");
        let email = format!("erased-{}@example.test", Uuid::now_v7().simple());
        let person =
            crate::common::insert_contact(&mut conn, ws.workspace_id, "Erased Soon", Some(&email));
        let staff = ActorContext::user_at_workspace(ws.admin_uuid, ws.workspace_id);
        backend::sync::session::with_actor_context(&mut conn, &staff, |c| {
            let state = backend::repository::workflow_states::default_state(c)?;
            let ticket = backend::repository::tickets::create_ticket_with_annotation(
                c,
                backend::models::NewTicket {
                    title: "Printer jammed".to_string(),
                    workflow_state_id: state.id,
                    requester_uuid: Some(person),
                    ..Default::default()
                },
                backend::repository::tickets::TicketCreationAnnotation::default(),
                None,
            )?;
            backend::repository::comments::create_comment_with_annotation(
                c,
                backend::models::NewComment {
                    content: "Written before erasure.".to_string(),
                    ticket_id: ticket.id,
                    user_uuid: person,
                    ..Default::default()
                },
                backend::repository::comments::CommentCreationAnnotation::default(),
                None,
            )?;
            backend::repository::person_erasure::erase_in_place(
                c,
                ws.workspace_id,
                person,
                Some(ws.admin_uuid),
                backend::repository::person_erasure::Basis::WorkspaceAction,
            )
        })
        .expect("erase")
        .expect("erasable");

        let archive = export(&pool, ws, None).await;
        let contents = read_archive(&archive, None).expect("read archive");
        let row = contents.tables["users"]
            .iter()
            .find(|u| u["uuid"] == person.to_string())
            .expect("the tombstone is exported");
        assert!(row["erased_at"].is_string(), "{row}");
        assert_eq!(row["name"], "", "{row}");

        let slug = format!("tomb-{}", Uuid::now_v7().simple());
        let opts = ImportOptions {
            slug_override: Some(slug.clone()),
            uuid_override: None,
            regenerate_uuids: true,
            mode,
            runner: Runner::Operator { user: None },
        };
        let actor = ActorContext::user(ws.admin_uuid, None);
        with_actor_bypass_context(&mut conn, &actor, |c| {
            import_workspace(c, &contents, &opts)
                .map_err(|e| diesel::result::Error::QueryBuilderError(e.to_string().into()))
        })
        .unwrap_or_else(|e| panic!("the archive imports ({mode:?}): {e}"));

        #[derive(QueryableByName)]
        struct Author {
            #[diesel(sql_type = Text)]
            name: String,
            #[diesel(sql_type = Bool)]
            erased: bool,
        }
        let author: Author = diesel::sql_query(
            "SELECT u.name, u.erased_at IS NOT NULL AS erased \
             FROM comments c JOIN tickets t ON t.id = c.ticket_id \
             JOIN workspaces w ON w.id = t.workspace_id \
             JOIN users u ON u.uuid = c.user_uuid \
             WHERE w.slug = $1 AND c.content = 'Written before erasure.'",
        )
        .bind::<Text, _>(&slug)
        .get_result(&mut conn)
        .unwrap_or_else(|e| panic!("the comment and its author ({mode:?}): {e}"));
        assert!(author.erased, "imported erased ({mode:?})");
        assert_eq!(author.name, "", "{mode:?}");
    }
}
