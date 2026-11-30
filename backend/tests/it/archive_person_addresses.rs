//! A workspace archive carries what the workspace knows about addresses
//! (design §3.1 housekeeping, §4 flow 5): a contact's secondary addresses
//! come back with it, its mail address still marked, and the workspace's own
//! addresses come back as its own. Trust is never carried: an archive
//! vouches for nothing. An archive without that section (one written before
//! slice 1b) still imports, each person's mail address coming from its
//! `user_emails` section.

use diesel::prelude::*;
use diesel::sql_types::{Integer, Text};
use uuid::Uuid;

use backend::middleware::workspace_context::DeploymentMode;
use backend::services::workspace_archive::plan::Runner;
use backend::services::workspace_export::export_workspace;
use backend::services::workspace_import::{import_workspace, read_archive, ImportOptions};
use backend::sync::actor::ActorContext;
use backend::sync::session::with_actor_bypass_context;

use crate::common::{insert_contact, seed_two_workspaces, TestDb};

const REF: &str = "test:archive_person_addresses";

fn as_diesel<T>(
    r: Result<T, backend::services::backup::BackupError>,
) -> Result<T, diesel::result::Error> {
    r.map_err(|e| diesel::result::Error::QueryBuilderError(e.to_string().into()))
}

#[derive(QueryableByName, Debug, PartialEq, Eq)]
struct Row {
    #[diesel(sql_type = Text)]
    holder: String,
    #[diesel(sql_type = diesel::sql_types::Nullable<Text>)]
    name: Option<String>,
    #[diesel(sql_type = Text)]
    email_key: String,
    #[diesel(sql_type = Text)]
    kind: String,
    #[diesel(sql_type = Text)]
    trust: String,
    #[diesel(sql_type = diesel::sql_types::Bool)]
    is_mail_address: bool,
    #[diesel(sql_type = diesel::sql_types::Bool)]
    home_here: bool,
}

/// Every address record of `workspace_id` on `@carried.test`, with its
/// person's name and whether that person is a contact of the workspace.
fn records(conn: &mut PgConnection, workspace_id: i32) -> Vec<Row> {
    diesel::sql_query(
        "SELECT p.holder, u.name, p.email_key, p.kind, p.trust, p.is_mail_address, \
                coalesce(u.home_workspace_id = p.workspace_id, false) AS home_here \
         FROM person_addresses p LEFT JOIN users u ON u.uuid = p.user_uuid \
         WHERE p.workspace_id = $1 AND p.email_key LIKE '%@carried.test' \
         ORDER BY p.email_key COLLATE \"C\"",
    )
    .bind::<Integer, _>(workspace_id)
    .load(conn)
    .expect("records")
}

fn row(holder: &str, name: Option<&str>, email: &str, kind: &str, mail: bool) -> Row {
    Row {
        holder: holder.into(),
        name: name.map(str::to_string),
        email_key: email.into(),
        kind: kind.into(),
        trust: "none".into(),
        is_mail_address: mail,
        home_here: name.is_some(),
    }
}

/// A source workspace whose contact Jo has a mail address, a proven
/// secondary and a directory row, and whose own address is on the same
/// domain. Returns the source workspace and its archive, read.
fn source() -> (
    TestDb,
    i32,
    backend::services::workspace_import::ArchiveContents,
) {
    let db = TestDb::new();
    let mut conn = db.pool_with_size(1).get().expect("conn");
    let ws = seed_two_workspaces(&mut conn).a.workspace_id;
    let jo = insert_contact(&mut conn, ws, "Jo", Some("jo@carried.test"));
    diesel::sql_query("SELECT set_config('app.workspace_id', $1, false)")
        .bind::<Text, _>(ws.to_string())
        .execute(&mut conn)
        .expect("pin");
    diesel::sql_query(
        "INSERT INTO person_addresses \
           (workspace_id, holder, user_uuid, email, kind, trust, is_mail_address) VALUES \
           ($1, 'person', $2, 'jo.home@carried.test', 'typed', 'proven_here', false), \
           ($1, 'person', $2, 'jo.dir@carried.test', 'directory', 'vouched', false), \
           ($1, 'workspace', NULL, 'help@carried.test', 'ours', 'none', false)",
    )
    .bind::<Integer, _>(ws)
    .bind::<diesel::sql_types::Uuid, _>(jo)
    .execute(&mut conn)
    .expect("Jo's other addresses and the workspace's own");

    let archive = with_actor_bypass_context(&mut conn, &ActorContext::system(REF), |c| {
        as_diesel(export_workspace(c, ws, None))
    })
    .expect("export");
    let contents = read_archive(&archive, None).expect("read archive");
    (db, ws, contents)
}

fn import(db: &TestDb, contents: &backend::services::workspace_import::ArchiveContents) -> i32 {
    let mut conn = db.pool_with_size(1).get().expect("conn");
    let opts = ImportOptions {
        slug_override: Some(format!("carried-{}", Uuid::now_v7().simple())),
        uuid_override: None,
        regenerate_uuids: true,
        mode: DeploymentMode::SelfHosted,
        runner: Runner::Operator { user: None },
    };
    with_actor_bypass_context(&mut conn, &ActorContext::system(REF), |c| {
        as_diesel(import_workspace(c, contents, &opts))
    })
    .expect("import")
    .workspace_id
}

#[test]
fn an_archive_carries_a_contacts_addresses_and_the_workspaces_own() {
    let (db, source_ws, contents) = source();
    assert_eq!(
        contents.tables["person_addresses"].len(),
        4,
        "the section carries every record"
    );
    assert!(
        contents.tables["person_addresses"]
            .iter()
            .all(|r| r.get("trust").is_none()),
        "and no trust"
    );

    let target = import(&db, &contents);
    assert_ne!(target, source_ws);
    let mut conn = db.pool_with_size(1).get().expect("conn");
    assert_eq!(
        records(&mut conn, target),
        [
            row("workspace", None, "help@carried.test", "ours", false),
            row(
                "person",
                Some("Jo"),
                "jo.dir@carried.test",
                "directory",
                false
            ),
            row("person", Some("Jo"), "jo.home@carried.test", "typed", false),
            row("person", Some("Jo"), "jo@carried.test", "typed", true),
        ]
    );
}

#[test]
fn an_archive_without_the_address_section_still_imports() {
    let (db, _, mut contents) = source();
    // As an archive written before slice 1b reads: only `user_emails`.
    contents
        .tables
        .remove("person_addresses")
        .expect("the section");

    let target = import(&db, &contents);
    let mut conn = db.pool_with_size(1).get().expect("conn");
    assert_eq!(
        records(&mut conn, target),
        [row("person", Some("Jo"), "jo@carried.test", "typed", true)]
    );
}
