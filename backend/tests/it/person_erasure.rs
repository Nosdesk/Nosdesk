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
    pool: common::TestPool,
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
        pool,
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

    // The ticket still names them as its requester, and says they were erased:
    // a blank name alone reads as a ticket with nobody on it.
    let shown = f
        .as_admin(|c| {
            backend::repository::tickets::get_complete_ticket(
                c,
                ticket,
                backend::repository::ticket_visibility::TicketReader::Staff,
            )
        })
        .expect("the ticket");
    let requester = shown.requester_user.expect("its requester");
    assert_eq!(requester.uuid, person);
    assert_eq!(requester.name, "");
    assert!(requester.erased_at.is_some());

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

/// Another workspace names the contact (a profile there, written past the
/// guards that would refuse it today, as legacy data may). The engine runs as
/// the app role pinned to A, which can't read B's rows, and still sees it.
#[test]
fn a_contact_another_workspace_names_is_refused_from_the_pinned_role() {
    let mut f = fixture();
    let person = contact(
        &mut f,
        &format!("n-{}@example.test", Uuid::new_v4().simple()),
    );
    let other = f.other_ws;
    f.conn
        .transaction::<_, diesel::result::Error, _>(|c| {
            diesel::sql_query("SET LOCAL session_replication_role = replica").execute(c)?;
            diesel::sql_query(
                "INSERT INTO user_profiles (user_uuid, workspace_id, job_title) VALUES ($1, $2, 'x')",
            )
            .bind::<SqlUuid, _>(person)
            .bind::<Integer, _>(other)
            .execute(c)
        })
        .expect("B names the contact");

    // The pinned role can't see B's row itself.
    assert_eq!(
        f.count(
            "SELECT count(*) AS n FROM user_profiles WHERE user_uuid = $1",
            person
        ),
        0,
        "row security hides B from A"
    );
    let ws = f.ws;
    let previewed = f
        .as_admin(|c| engine::preview(c, ws, person))
        .expect("preview");
    assert_eq!(previewed.err(), Some(Refusal::NamedElsewhere));
    assert_eq!(f.erase(person).err(), Some(Refusal::NamedElsewhere));
}

/// A tombstone has `deleted_at` set like a soft-deleted person, but nothing
/// restores it: the row refuses the write.
#[test]
fn an_erased_person_is_never_restored() {
    let mut f = fixture();
    let person = contact(
        &mut f,
        &format!("r-{}@example.test", Uuid::new_v4().simple()),
    );
    f.erase(person).expect("erased");
    let restored = f.as_admin(|c| backend::repository::users::restore_user(&person, c));
    assert!(restored.is_err(), "restore refused: {restored:?}");
    assert_eq!(
        f.count(
            "SELECT count(*) AS n FROM users WHERE uuid = $1 AND deleted_at IS NOT NULL \
             AND erased_at IS NOT NULL AND name = ''",
            person
        ),
        1
    );
}

/// The workspace's pool still holds the tombstone, and the feed sends it with
/// `erased_at`, so every client can show "Erased person".
#[test]
fn the_workspace_still_holds_the_tombstone_with_erased_at() {
    let mut f = fixture();
    let person = contact(
        &mut f,
        &format!("s-{}@example.test", Uuid::new_v4().simple()),
    );
    f.ticket_by(person);
    f.erase(person).expect("erased");
    let ws = f.ws;
    let people = f
        .as_admin(|c| backend::repository::directory::people(c, ws))
        .expect("people");
    assert!(people.contains(&person), "the tombstone stays in the pool");

    #[derive(QueryableByName)]
    struct Data {
        #[diesel(sql_type = Text)]
        data: String,
    }
    let sent: Data = f
        .as_admin(|c| {
            diesel::sql_query(
                "SELECT data::text AS data FROM sync_actions \
                 WHERE event_type = 'user.erased' AND aggregate_id = $1::text",
            )
            .bind::<SqlUuid, _>(person)
            .get_result(c)
        })
        .expect("the user.erased action");
    // History holds the key; readers send the tombstone row in its place.
    let mut data: serde_json::Value = serde_json::from_str(&sent.data).expect("json");
    assert_eq!(data, serde_json::json!({ "uuid": person }));
    f.as_admin(|c| {
        backend::sync::user_rows::hydrate(
            c,
            vec![backend::sync::user_rows::Stored {
                workspace_id: ws,
                aggregate: backend::models::SyncAggregate::User,
                event_type: "user.erased",
                data: &mut data,
            }],
        )
    })
    .expect("hydrate");
    assert!(data["erased_at"].is_string(), "{data}");
    assert_eq!(data["name"], "", "{data}");
}

/// A staff reply on an erased requester's ticket goes to no one, whatever
/// the thread kept of their address (the inbound message's sender, a Cc on
/// an earlier comment), and their address mailing in again makes a new
/// contact with no link to the tombstone.
#[test]
fn an_erased_requester_gets_no_mail_and_mailing_in_again_is_someone_new() {
    let mut f = fixture();
    let email = format!("m-{}@example.test", Uuid::new_v4().simple());
    let person = contact(&mut f, &email);
    let ticket_id = f.ticket_by(person);
    let (ws, admin, addr) = (f.ws, f.admin, email.clone());
    f.as_admin(|c| {
        diesel::sql_query(
            "INSERT INTO channels (provider, name, config) VALUES ('email_imap', 'Support', '{}'::jsonb)",
        )
        .execute(c)?;
        diesel::sql_query(
            "INSERT INTO channel_messages (channel_id, external_id, direction, from_address, ticket_id) \
             SELECT max(id), $1, 'inbound', $2, $3 FROM channels",
        )
        .bind::<Text, _>(Uuid::new_v4().to_string())
        .bind::<Text, _>(&addr)
        .bind::<Integer, _>(ticket_id)
        .execute(c)?;
        diesel::sql_query(
            "UPDATE tickets SET origin_channel_id = (SELECT max(id) FROM channels) WHERE id = $1",
        )
        .bind::<Integer, _>(ticket_id)
        .execute(c)?;
        diesel::sql_query(
            "UPDATE comments SET channel_metadata = jsonb_build_object('recipients', \
                 jsonb_build_object('to', jsonb_build_array($1::text), 'cc', jsonb_build_array($1::text))) \
             WHERE ticket_id = $2",
        )
        .bind::<Text, _>(&addr)
        .bind::<Integer, _>(ticket_id)
        .execute(c)
    })
    .expect("the thread");
    f.erase(person).expect("erased");

    let decision = f
        .as_admin(|c| {
            let ticket = backend::repository::tickets::get_ticket_by_id(c, ticket_id)?;
            let reply = create_comment_with_annotation(
                c,
                NewComment {
                    content: "Sorted.".to_string(),
                    ticket_id,
                    user_uuid: admin,
                    ..Default::default()
                },
                CommentCreationAnnotation::default(),
                None,
            )?;
            let participants =
                backend::services::channels::relay::relay_participants(c, &ticket, &reply)?;
            assert!(participants.is_empty(), "{participants:?}");
            backend::services::channels::relay::decide_relay(c, &ticket, &reply)
        })
        .expect("decide");
    assert!(
        matches!(
            decision,
            backend::services::channels::relay::RelayDecision::SkipNoRecipient
        ),
        "{decision:?}"
    );
    assert_eq!(
        f.count(
            &format!("SELECT count(*) AS n FROM outbound_emails WHERE ticket_id = {ticket_id} AND $1 IS NOT NULL"),
            person
        ),
        0
    );

    let fresh = f
        .as_admin(|c| {
            backend::repository::user_helpers::find_or_provision_requester(
                c, ws, &email, "Casey", None,
            )
        })
        .expect("a requester for the address");
    assert_ne!(fresh.uuid, person, "someone new");
    assert!(fresh.erased_at.is_none());
    assert!(fresh.absorbed_into.is_none());
    assert_eq!(
        f.count(
            "SELECT count(*) AS n FROM person_addresses WHERE user_uuid = $1",
            person
        ),
        0,
        "the address is the new contact's, none of it the tombstone's"
    );
    assert_eq!(
        f.count(
            "SELECT count(*) AS n FROM users WHERE uuid = $1 AND name = ''",
            person
        ),
        1,
        "the tombstone is untouched"
    );
}

/// An erasure's files and search documents wait on its ledger row until
/// they are gone: the row lists them at commit, and `finish` records them
/// done; a row it couldn't finish stays for the retry job.
#[actix_rt::test]
async fn the_cleanup_waits_on_the_ledger_until_it_is_done() {
    let mut f = fixture();
    let person = contact(
        &mut f,
        &format!("c-{}@example.test", Uuid::new_v4().simple()),
    );
    f.ticket_by(person);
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
    let storage = common::test_storage();
    let photo = format!("users/{person}/avatar.webp");
    storage
        .put_file(b"webp", &photo, "image/webp")
        .await
        .expect("photo");
    let erased = f.erase(person).expect("erased");
    assert_eq!(erased.cleanup.comments.len(), 2, "{:?}", erased.cleanup);
    assert_eq!(erased.cleanup.tickets, erased.deleted_tickets);

    let pending = |f: &mut Fixture| {
        f.count(
            "SELECT count(*) AS n FROM erasure_ledger WHERE person_uuid = $1 \
             AND cleaned_at IS NULL AND cleanup IS NOT NULL",
            person,
        )
    };
    assert_eq!(pending(&mut f), 1, "listed at commit");

    // Without the search index the cleanup can't say it is done.
    backend::services::person_erasure::finish(&f.pool, &erased, storage.clone(), None).await;
    assert_eq!(pending(&mut f), 1, "left for the retry");
    assert!(
        !storage.file_exists(&photo).await.unwrap_or(true),
        "the files went anyway"
    );

    let dir = tempfile::tempdir().expect("search dir");
    let search =
        backend::services::search::SearchService::new(dir.path(), &f.pool).expect("search");
    backend::services::person_erasure::finish(&f.pool, &erased, storage, Some(&search)).await;
    assert_eq!(pending(&mut f), 0, "recorded done");
}

/// Each ledger row says which key made its hashes.
#[test]
fn the_ledger_names_its_key() {
    let mut f = fixture();
    let person = contact(
        &mut f,
        &format!("k-{}@example.test", Uuid::new_v4().simple()),
    );
    f.erase(person).expect("erased");
    assert_eq!(
        f.count(
            "SELECT count(*) AS n FROM erasure_ledger WHERE person_uuid = $1 AND key_id = 'v1'",
            person
        ),
        1
    );
}

#[test]
fn an_erasure_takes_searches_for_the_person_and_leaves_searches_that_only_share_letters() {
    let mut f = fixture();
    let run = Uuid::new_v4().simple().to_string()[..8].to_string();
    let sam = common::insert_contact(&mut f.conn, f.ws, "Sam", None);
    let email = format!("sam.smith-{run}@example.test");
    let sam_smith = common::insert_contact(&mut f.conn, f.ws, "Sam Smith", Some(&email));
    let (ws, admin) = (f.ws, f.admin);
    let searches = [
        "samsung".to_string(),
        "sam".to_string(),
        "printer for sam smith".to_string(),
        "sam smithers".to_string(),
        format!("mail from {email}"),
        format!("x{email}"),
    ];
    f.as_admin(|c| {
        for q in &searches {
            diesel::sql_query(
                "INSERT INTO search_query_log (workspace_id, user_uuid, query_raw, query_norm, result_count) \
                 VALUES ($1, $2, $3, lower($3), 0)",
            )
            .bind::<Integer, _>(ws)
            .bind::<SqlUuid, _>(admin)
            .bind::<Text, _>(q)
            .execute(c)?;
        }
        Ok(())
    })
    .expect("searches");

    f.erase(sam).expect("Sam erased");
    f.erase(sam_smith).expect("Sam Smith erased");

    #[derive(QueryableByName)]
    struct Q {
        #[diesel(sql_type = Text)]
        query_norm: String,
    }
    let mut left: Vec<String> = f
        .as_admin(|c| {
            diesel::sql_query("SELECT query_norm FROM search_query_log WHERE user_uuid = $1")
                .bind::<SqlUuid, _>(admin)
                .load::<Q>(c)
        })
        .expect("left")
        .into_iter()
        .map(|q| q.query_norm)
        .collect();
    left.sort();
    let mut want = vec![
        "sam".to_string(),
        "sam smithers".to_string(),
        "samsung".to_string(),
        format!("x{email}"),
    ];
    want.sort();
    assert_eq!(left, want);
}

/// Their home goes to its suburb, in this workspace alone; a home whose
/// resident is someone else, at the same address, is that person's.
#[test]
fn an_erasure_takes_their_home_and_leaves_someone_elses() {
    use backend::repository::places::{sites, PlaceError, PlaceReader};
    let mut f = fixture();
    let person = contact(
        &mut f,
        &format!("casey-{}@example.test", Uuid::new_v4().simple()),
    );
    let housemate = common::insert_contact(&mut f.conn, f.ws, "Harper Housemate", None);
    let home = |name: &str, resident: Option<Uuid>, street: &str| sites::SiteInput {
        name: name.into(),
        street: Some(street.into()),
        city: Some("Windsor".into()),
        postal_code: Some("3181".into()),
        residential: true,
        origin_person_uuid: resident,
        ..Default::default()
    };
    let (chosen, found, theirs, unlinked) = f
        .as_admin(|c| {
            diesel::sql_query(
                "INSERT INTO user_addresses (user_uuid, address_type, street, city, postal_code) \
                 VALUES ($1, 'home', '12 High Street', 'Windsor', '3181')",
            )
            .bind::<SqlUuid, _>(person)
            .execute(c)?;
            let mut make = |input| {
                sites::create(c, &PlaceReader::Staff, input)
                    .map(|s| s.id)
                    .map_err(PlaceError::into_db)
            };
            Ok((
                // Their resident field names them, whatever the address.
                make(home("Casey's studio", Some(person), "3 Loft Lane"))?,
                make(home("Casey's place", None, "12 High St"))?,
                make(home("Harper's place", Some(housemate), "12 High St"))?,
                make(home("Another home", None, "40 Other St"))?,
            ))
        })
        .expect("the homes");

    let erased = f.erase(person).expect("the contact can be erased");
    let line = |item: &str| {
        erased
            .certificate
            .erased
            .iter()
            .find(|l| l.item == item)
            .map(|l| l.count)
    };
    assert_eq!(line("homes"), Some(2), "{:?}", erased.certificate);
    let name = |f: &mut Fixture, id: i32| {
        f.as_admin(|c| Ok(sites::get(c, &PlaceReader::Staff, id)?.expect("the site")))
            .map(|s| (s.name, s.street))
            .expect("read the site")
    };
    for id in [chosen, found] {
        assert_eq!(name(&mut f, id), (format!("Home #{id}, Windsor"), None));
    }
    assert_eq!(
        name(&mut f, theirs),
        ("Harper's place".into(), Some("12 High St".into()))
    );
    assert_eq!(
        name(&mut f, unlinked),
        ("Another home".into(), Some("40 Other St".into()))
    );
}

/// The app role rewrites a place label only through the erasure of a home:
/// the function refuses any other site.
#[test]
fn only_an_erased_homes_labels_are_rewritten() {
    use backend::repository::places::{sites, PlaceError, PlaceReader};
    let mut f = fixture();
    let office = f
        .as_admin(|c| {
            sites::create(
                c,
                &PlaceReader::Staff,
                sites::SiteInput {
                    name: "Head office".into(),
                    ..Default::default()
                },
            )
            .map(|s| s.id)
            .map_err(PlaceError::into_db)
        })
        .expect("a site");
    let refused = f.as_admin(|c| {
        diesel::sql_query("SELECT public.place_erase_labels($1)")
            .bind::<Integer, _>(office)
            .execute(c)
    });
    assert!(refused.is_err(), "a business keeps the names it left");
}
