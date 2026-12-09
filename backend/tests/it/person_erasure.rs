//! The erasure engine (`repository::person_erasure`) on a contact of the
//! workspace: what it refuses, what it keeps, what it writes, and what the
//! tombstone refuses afterwards.

#![allow(clippy::expect_used)]

use diesel::prelude::*;
use diesel::sql_types::{BigInt, Integer, Nullable, Text, Uuid as SqlUuid};
use uuid::Uuid;

use backend::models::{NewComment, NewTicket};
use backend::repository::comments::{create_comment_with_annotation, CommentCreationAnnotation};
use backend::repository::person_erasure::{self as engine, Basis, Erased, Refusal};
use backend::repository::tickets::{create_ticket_with_annotation, TicketCreationAnnotation};
use backend::sync::actor::ActorContext;
use backend::sync::session::with_actor_context;

use crate::common::{self, TestPooledConn};

struct Fixture {
    _db: common::TestDb,
    conn: TestPooledConn,
    ws: i32,
    other_ws: i32,
    admin: Uuid,
}

fn fixture() -> Fixture {
    let db = common::TestDb::new();
    let pool = db.pool_with_size(2);
    let mut conn = pool.get().expect("conn");
    let seeded = common::seed_two_workspaces(&mut conn);
    Fixture {
        ws: seeded.a.workspace_id,
        other_ws: seeded.b.workspace_id,
        admin: seeded.a.admin_uuid,
        _db: db,
        conn,
    }
}

impl Fixture {
    fn as_admin<T>(
        &mut self,
        f: impl FnOnce(&mut backend::db::DbConnection) -> QueryResult<T>,
    ) -> QueryResult<T> {
        let actor = ActorContext::user_at_workspace(self.admin, self.ws);
        with_actor_context(&mut self.conn, &actor, f)
    }

    fn erase(&mut self, person: Uuid) -> Result<Erased, Refusal> {
        let (ws, admin) = (self.ws, self.admin);
        self.as_admin(|c| {
            engine::erase_in_place(c, ws, person, Some(admin), Basis::WorkspaceAction)
        })
        .expect("the engine runs")
    }

    /// A ticket the person requested, with one comment of theirs and one of
    /// the admin's. Returns the ticket id.
    fn ticket_by(&mut self, person: Uuid) -> i32 {
        let admin = self.admin;
        self.as_admin(|conn| {
            let state = backend::repository::workflow_states::default_state(conn)?;
            let ticket = create_ticket_with_annotation(
                conn,
                NewTicket {
                    title: "Printer jammed".to_string(),
                    workflow_state_id: state.id,
                    requester_uuid: Some(person),
                    ..Default::default()
                },
                TicketCreationAnnotation::default(),
                None,
            )?;
            for author in [person, admin] {
                create_comment_with_annotation(
                    conn,
                    NewComment {
                        content: "The printer is jammed.".to_string(),
                        ticket_id: ticket.id,
                        user_uuid: author,
                        ..Default::default()
                    },
                    CommentCreationAnnotation::default(),
                    None,
                )?;
            }
            Ok(ticket.id)
        })
        .expect("a ticket")
    }

    fn count(&mut self, statement: &str, person: Uuid) -> i64 {
        #[derive(QueryableByName)]
        struct N {
            #[diesel(sql_type = BigInt)]
            n: i64,
        }
        self.as_admin(|c| {
            diesel::sql_query(statement)
                .bind::<SqlUuid, _>(person)
                .get_result::<N>(c)
        })
        .unwrap_or_else(|e| panic!("{statement}: {e}"))
        .n
    }
}

fn contact(f: &mut Fixture, email: &str) -> Uuid {
    common::insert_contact(&mut f.conn, f.ws, "Casey Contact", Some(email))
}

#[test]
fn an_erased_contact_is_a_tombstone_and_their_comments_stay_unlinked() {
    let mut f = fixture();
    let email = format!("casey-{}@example.test", Uuid::new_v4().simple());
    let person = contact(&mut f, &email);
    let ticket = f.ticket_by(person);

    let erased = f.erase(person).expect("the contact can be erased");

    // The row stays, with no name and nothing else that identifies them.
    #[derive(QueryableByName)]
    struct Row {
        #[diesel(sql_type = Text)]
        name: String,
        #[diesel(sql_type = Nullable<Text>)]
        erased: Option<String>,
    }
    let row: Row = f
        .as_admin(|c| {
            diesel::sql_query("SELECT name, erased_at::text AS erased FROM users WHERE uuid = $1")
                .bind::<SqlUuid, _>(person)
                .get_result(c)
        })
        .expect("the tombstone");
    assert_eq!(row.name, "");
    assert!(row.erased.is_some(), "erased_at is set");
    assert_eq!(
        f.count(
            "SELECT count(*) AS n FROM person_addresses WHERE user_uuid = $1",
            person
        ),
        0,
        "their addresses are gone"
    );
    assert_eq!(
        f.count(
            "SELECT count(*) AS n FROM workspace_members WHERE user_uuid = $1",
            person
        ),
        0,
        "their seat is gone"
    );

    // Their comment and their ticket stay, still pointing at the tombstone.
    assert_eq!(
        f.count(
            "SELECT count(*) AS n FROM comments WHERE user_uuid = $1",
            person
        ),
        1
    );
    assert_eq!(
        f.count(
            &format!(
                "SELECT count(*) AS n FROM tickets WHERE id = {ticket} AND requester_uuid = $1"
            ),
            person
        ),
        1,
        "the ticket is kept by default, requested by the tombstone"
    );

    // One ledger row, in this workspace, with the address hash and no name.
    assert!(erased.ledger_id > 0);
    #[derive(QueryableByName)]
    struct Ledger {
        #[diesel(sql_type = Integer)]
        workspace_id: i32,
        #[diesel(sql_type = BigInt)]
        hashes: i64,
        #[diesel(sql_type = Text)]
        certificate: String,
    }
    let ledger: Ledger = f
        .as_admin(|c| {
            diesel::sql_query(
                "SELECT workspace_id, coalesce(cardinality(address_hashes), 0)::int8 AS hashes, \
                        certificate::text AS certificate \
                 FROM erasure_ledger WHERE person_uuid = $1",
            )
            .bind::<SqlUuid, _>(person)
            .get_result(c)
        })
        .expect("the ledger row");
    assert_eq!(ledger.workspace_id, f.ws);
    assert_eq!(ledger.hashes, 1);
    assert!(
        !ledger.certificate.contains("Casey"),
        "{}",
        ledger.certificate
    );
    assert!(
        !ledger.certificate.contains(&email),
        "{}",
        ledger.certificate
    );
    assert!(
        erased
            .certificate
            .kept
            .iter()
            .any(|l| l.item == "comments" && l.count == 1),
        "{:?}",
        erased.certificate
    );

    // The workspace feed hears it, as the tombstone.
    assert_eq!(
        f.count(
            "SELECT count(*) AS n FROM sync_actions \
             WHERE event_type = 'user.erased' AND aggregate_id = $1::text",
            person
        ),
        1
    );
}

#[test]
fn a_tombstone_refuses_its_identity_back() {
    let mut f = fixture();
    let person = contact(
        &mut f,
        &format!("t-{}@example.test", Uuid::new_v4().simple()),
    );
    f.erase(person).expect("erased");

    let renamed = f.as_admin(|c| {
        diesel::sql_query("UPDATE users SET name = 'Casey' WHERE uuid = $1")
            .bind::<SqlUuid, _>(person)
            .execute(c)
    });
    assert!(renamed.is_err(), "an erased row takes no name");

    let ws = f.ws;
    let readdressed = f.as_admin(|c| {
        diesel::sql_query(
            "INSERT INTO person_addresses (workspace_id, holder, user_uuid, email, kind, is_mail_address) \
             VALUES ($1, 'person', $2, 'back@example.test', 'typed', true)",
        )
        .bind::<Integer, _>(ws)
        .bind::<SqlUuid, _>(person)
        .execute(c)
    });
    assert!(
        readdressed.is_err(),
        "an erased person takes no new address"
    );

    assert_eq!(f.erase(person).err(), Some(Refusal::AlreadyErased));
}

#[test]
fn the_engine_refuses_an_account_and_someone_elses_contact() {
    let mut f = fixture();
    let account = common::insert_plain_user(&mut f.conn, "Avery Account");
    common::seat(&mut f.conn, f.ws, account, "member");
    assert_eq!(f.erase(account).err(), Some(Refusal::Account));

    let theirs = common::insert_contact(&mut f.conn, f.other_ws, "Other Contact", None);
    assert_eq!(f.erase(theirs).err(), Some(Refusal::NotFound));
}

#[test]
fn a_hold_stops_an_erasure_until_it_is_released() {
    let mut f = fixture();
    let person = contact(
        &mut f,
        &format!("h-{}@example.test", Uuid::new_v4().simple()),
    );
    let admin = f.admin;
    f.as_admin(|c| engine::place_hold(c, person, "A dispute about an invoice", Some(admin)))
        .expect("hold");
    assert_eq!(f.erase(person).err(), Some(Refusal::Held));
    assert_eq!(
        f.count(
            "SELECT count(*) AS n FROM users WHERE uuid = $1 AND erased_at IS NULL",
            person
        ),
        1,
        "nothing happened"
    );

    assert!(f
        .as_admin(|c| engine::release_hold(c, person))
        .expect("release"));
    f.erase(person).expect("erased once released");
}

#[test]
fn the_workspace_can_delete_the_tickets_an_erased_person_requested() {
    let mut f = fixture();
    let person = contact(
        &mut f,
        &format!("d-{}@example.test", Uuid::new_v4().simple()),
    );
    let ticket = f.ticket_by(person);
    f.as_admin(|c| {
        backend::repository::site_settings::update_site_settings(
            c,
            backend::models::UpdateSiteSettings {
                erasure_requested_tickets: Some("delete".to_string()),
                ..Default::default()
            },
        )
    })
    .expect("the setting");
    assert_eq!(
        f.as_admin(engine::requested_tickets_setting).expect("read"),
        engine::RequestedTickets::Delete
    );

    let erased = f.erase(person).expect("erased");
    assert_eq!(erased.deleted_tickets, vec![ticket]);
    assert_eq!(
        f.count(
            &format!("SELECT count(*) AS n FROM tickets WHERE id = {ticket} AND $1 IS NOT NULL"),
            person
        ),
        0
    );
    assert!(erased
        .certificate
        .erased
        .iter()
        .any(|l| l.item == "requested_tickets" && l.count == 1));
}
