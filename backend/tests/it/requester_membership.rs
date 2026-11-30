//! A requester an address already stands for elsewhere joins the workspace
//! their request lands in. Accounts are shared across workspaces, so a guest
//! of workspace A who writes to workspace B's mailbox (or B's guest form) is
//! reused, and the request's "View request" link, the portal sign-in link and
//! the sign-in code all need a membership in B.
//!
//! Only someone seated in another workspace joins. One the team here removed
//! stays removed, and so does someone with no seat anywhere, who may have been
//! removed here before removal kept the row; a deleted account is never
//! seated. Their mail still opens a ticket, as it always has.

#![allow(clippy::expect_used)]

use std::sync::Arc;

use actix_web::{web, App};
use chrono::Utc;
use diesel::prelude::*;

use backend::db::DbConnection;
use backend::handlers::guest::{create_guest_submission, CreatedSubmission, GuestSubmission};
use backend::models::TicketPriority;
use backend::repository::user_helpers::{find_or_create_guest_user, GuestUserResult};
use backend::repository::workspaces::{self, RemoveMembershipOutcome, SeatWriteAuthority};
use backend::services::channels::pipeline::PipelineOutcome;
use backend::services::search::SearchService;
use backend::sync::actor::ActorContext;
use backend::sync::session::{run_in_workspace, with_actor_context};

use crate::channel_backlog::{message, opened, Inbox};
use crate::common::{self, TestDb, TestPool};
use crate::portal_session::{context_of, link_server};

const REF: &str = "test:requester_membership";

/// Two workspaces, and an inbox on B's mailbox.
fn inbox_on_b() -> (Inbox, i32) {
    common::ensure_test_keyring();
    let db = TestDb::new();
    let seeded = common::seed_two_workspaces(&mut db.pool_with_size(2).get().expect("conn"));
    let a = seeded.a.workspace_id;
    let pool = db.runtime_pool(4);
    (Inbox::on(Some(db), pool, seeded.b), a)
}

/// A guest of `ws`, as its guest form or mailbox provisions one.
fn guest_of(pool: &TestPool, ws: i32, email: &str) -> uuid::Uuid {
    run_in_workspace(pool, REF, ws, |c| {
        match find_or_create_guest_user(c, ws, email, "Sam", None)? {
            GuestUserResult::Created(u) => Ok(u.uuid),
            _ => panic!("expected a new guest"),
        }
    })
    .expect("guest")
}

/// The person's role in `ws`, `None` without an active membership.
fn role_in(pool: &TestPool, ws: i32, user: uuid::Uuid) -> Option<String> {
    run_in_workspace(pool, REF, ws, |c| workspaces::membership(c, ws, user))
        .expect("membership")
        .map(|m| m.role)
}

fn conn(pool: &TestPool) -> DbConnection {
    pool.get().expect("conn")
}

/// A connection as the test superuser, for writes the app makes elsewhere.
fn seed_conn(inbox: &Inbox) -> DbConnection {
    conn(&inbox._db.as_ref().expect("sandbox").pool_with_size(1))
}

/// Every membership row the person has in `ws`, removed or not.
fn rows_in(inbox: &Inbox, ws: i32, user: uuid::Uuid) -> i64 {
    use backend::schema::workspace_members as m;
    m::table
        .filter(m::user_uuid.eq(user))
        .filter(m::workspace_id.eq(ws))
        .count()
        .get_result(&mut seed_conn(inbox))
        .expect("count")
}

/// Delete the person's membership rows (in `ws`, or everywhere), as removal
/// did before rows outlived the membership, or as the bug left a requester.
fn delete_rows(inbox: &Inbox, user: uuid::Uuid, ws: Option<i32>) {
    use backend::schema::workspace_members as m;
    let mut c = seed_conn(inbox);
    let rows = match ws {
        Some(ws) => diesel::delete(
            m::table
                .filter(m::user_uuid.eq(user))
                .filter(m::workspace_id.eq(ws)),
        )
        .execute(&mut c),
        None => diesel::delete(m::table.filter(m::user_uuid.eq(user))).execute(&mut c),
    }
    .expect("delete membership rows");
    assert!(rows > 0, "had a row to delete");
}

/// A verified primary address for `user`.
fn verified_email(inbox: &Inbox, user: uuid::Uuid, email: &str) {
    diesel::insert_into(backend::schema::user_emails::table)
        .values(&backend::models::NewUserEmail {
            user_uuid: user,
            email: email.into(),
            email_type: "personal".into(),
            is_primary: true,
            is_verified: true,
            source: None,
        })
        .execute(&mut seed_conn(inbox))
        .expect("email");
}

fn search(pool: &TestPool) -> (tempfile::TempDir, Arc<SearchService>) {
    let dir = tempfile::tempdir().expect("search dir");
    let search = Arc::new(SearchService::new(dir.path(), pool).expect("search"));
    (dir, search)
}

/// Submit B's request form as the guest handler does, pinned to B.
fn submit_form(inbox: &Inbox, email: &str, verification_required: bool) -> CreatedSubmission {
    let b = inbox.ws.workspace_id;
    let (_dir, search) = search(&inbox.pool);
    let submission = GuestSubmission {
        email,
        name: "Sam",
        title: "Printer jammed",
        description: "It jams on every page.",
        priority: TicketPriority::Medium,
        category_id: None,
        verification_required,
    };
    let actor = ActorContext::system("guest:ticket_create").with_workspace(b);
    match with_actor_context(&mut conn(&inbox.pool), &actor, |c| {
        create_guest_submission(c, b, &search, &submission)
    }) {
        Ok(created) => created,
        Err(_) => panic!("the submission was refused"),
    }
}

/// Where the ticket's "View request" link for `user` lands.
async fn view_request(inbox: &Inbox, user: uuid::Uuid, ticket_id: i32) -> String {
    let ws = inbox.ws.workspace_id;
    let mut c = conn(&inbox.pool);
    let token =
        backend::utils::portal_ticket_link::sign(&mut c, ws, user, ticket_id).expect("sign");
    let srv = link_server(&inbox.pool, context_of(&mut c, ws));
    let resp = awc::Client::builder()
        .disable_redirects()
        .finish()
        .get(srv.url(&format!("/api/portal/auth/ticket?t={token}")))
        .send()
        .await
        .expect("send");
    assert_eq!(resp.status(), 302);
    resp.headers()
        .get("location")
        .expect("location")
        .to_str()
        .expect("ascii")
        .to_string()
}

fn ticket_path(number: i32) -> String {
    backend::handlers::portal::portal_path(&format!("/tickets/{number}"))
}

fn sign_in_error() -> String {
    backend::handlers::portal::portal_path("/login?signin_error=1")
}

fn is_member(inbox: &Inbox, user: uuid::Uuid) -> bool {
    backend::middleware::cookie_auth::is_workspace_member(
        &mut conn(&inbox.pool),
        inbox.ws.workspace_id,
        user,
    )
}

/// The person `user` is B's own contact (design §3.2: a requester is a
/// contact of one workspace), seated in B as a requester.
fn bs_own_contact(inbox: &Inbox, user: uuid::Uuid) {
    let person =
        backend::repository::users::get_user_by_uuid(&user, &mut seed_conn(inbox)).expect("person");
    assert!(person.is_contact(), "a contact");
    assert_eq!(person.home_workspace_id, Some(inbox.ws.workspace_id));
    assert_eq!(
        role_in(&inbox.pool, inbox.ws.workspace_id, user).as_deref(),
        Some("member")
    );
}

/// A's contact `guest` is as A left it (design P1): no row in B, still a
/// requester in A, and A's record of `email` still its mail address at
/// `trust`.
fn as_contact_untouched(inbox: &Inbox, a: i32, guest: uuid::Uuid, email: &str, trust: &str) {
    use backend::schema::person_addresses as p;
    assert_eq!(
        rows_in(inbox, inbox.ws.workspace_id, guest),
        0,
        "no row in B"
    );
    assert_eq!(role_in(&inbox.pool, a, guest).as_deref(), Some("member"));
    let rows: Vec<(i32, String, String, bool)> = p::table
        .filter(p::user_uuid.eq(guest))
        .select((p::workspace_id, p::email_key, p::trust, p::is_mail_address))
        .load(&mut seed_conn(inbox))
        .expect("A's records");
    assert_eq!(
        rows,
        [(a, email.to_lowercase(), trust.to_string(), true)],
        "only A's record, unchanged"
    );
}

/// B's record of `email`: who it stands for there, and B's trust in it.
fn bs_record(inbox: &Inbox, email: &str) -> (uuid::Uuid, String) {
    use backend::schema::person_addresses as p;
    let (user, trust): (Option<uuid::Uuid>, String) = p::table
        .filter(p::workspace_id.eq(inbox.ws.workspace_id))
        .filter(p::email_key.eq(email.to_lowercase()))
        .select((p::user_uuid, p::trust))
        .first(&mut seed_conn(inbox))
        .expect("B's record");
    (user.expect("a person"), trust)
}

// The tests below once had B reuse A's guest and seat it in B (#1180,
// #1184). A requester is now a contact of one workspace (design §3.2), B
// decides only from its own records (P2, §4 flow 1), and a W-local proof
// signs in whoever W maps the address to (D6): B makes its own contact for
// the address and A's is left as it was.

/// Mail to B from an address A knows: B makes its own contact, whose "View
/// request" link opens the request; A's contact is untouched.
/// Design §3.2, §4 flow 1, D6.
#[actix_web::test]
async fn mail_from_an_address_another_workspace_knows_makes_bs_own_contact() {
    let (inbox, a) = inbox_on_b();
    let guest = guest_of(&inbox.pool, a, "sam@guest.example");

    let ticket_id = opened(
        inbox
            .receive(
                &message("Sam <sam@guest.example>", "Printer", "cross-1"),
                Utc::now(),
            )
            .await,
    );
    let ticket = inbox.ticket(ticket_id);
    let contact = ticket.requester_uuid.expect("a requester");
    assert_ne!(contact, guest, "B's own contact, not A's");
    bs_own_contact(&inbox, contact);
    assert_eq!(
        bs_record(&inbox, "sam@guest.example"),
        (contact, "none".into())
    );
    as_contact_untouched(&inbox, a, guest, "sam@guest.example", "none");
    // The gate the View request link, the magic link and the code share.
    assert!(is_member(&inbox, contact));
    assert_eq!(
        view_request(&inbox, contact, ticket_id).await,
        ticket_path(ticket.number)
    );
}

/// An address proven in A is proven in A only: B's contact for it starts
/// with no trust, and A's proof stays A's. Design §3.2, §3.4, §4 flow 1, D6.
#[actix_web::test]
async fn an_address_proven_in_another_workspace_is_unproven_in_b() {
    let (inbox, a) = inbox_on_b();
    let guest = guest_of(&inbox.pool, a, "verified@guest.example");
    let prover = run_in_workspace(&inbox.pool, REF, a, |c| {
        backend::repository::addresses::prove_here(c, a, "verified@guest.example")
    })
    .expect("prove in A");
    assert_eq!(prover.map(|u| u.uuid), Some(guest));

    let ticket_id = opened(
        inbox
            .receive(
                &message("Sam <verified@guest.example>", "Laptop", "cross-2"),
                Utc::now(),
            )
            .await,
    );
    let ticket = inbox.ticket(ticket_id);
    let contact = ticket.requester_uuid.expect("a requester");
    assert_ne!(contact, guest);
    bs_own_contact(&inbox, contact);
    assert_eq!(
        bs_record(&inbox, "verified@guest.example"),
        (contact, "none".into())
    );
    as_contact_untouched(&inbox, a, guest, "verified@guest.example", "proven_here");
    assert_eq!(
        view_request(&inbox, contact, ticket_id).await,
        ticket_path(ticket.number)
    );
}

/// A staff member forwarding a customer's mail makes the customer the
/// requester: B's own contact for the address, seated in B.
/// Design §3.2, §4 flows 1 and 6, D6.
#[actix_web::test]
async fn a_forwarded_customer_another_workspace_knows_is_bs_own_contact() {
    let (inbox, a) = inbox_on_b();
    let customer = guest_of(&inbox.pool, a, "fwd@guest.example");
    verified_email(&inbox, inbox.ws.admin_uuid, "admin@b.example");

    let raw = "From: Admin <admin@b.example>\r\nTo: support@example.com\r\n\
               Subject: Fwd: Printer\r\nMessage-ID: <fwd-1@b.example>\r\n\
               Date: Mon, 1 Jan 2024 09:00:00 +0000\r\n\r\n\
               Please help this customer.\r\n\r\n\
               ---------- Forwarded message ---------\r\n\
               From: Sam <fwd@guest.example>\r\n\
               Date: Mon, Jan 1, 2024 at 08:00 AM\r\n\
               Subject: Printer\r\n\
               To: <admin@b.example>\r\n\r\n\
               My printer is on fire.\r\n";
    let ticket_id = opened(inbox.receive(raw, Utc::now()).await);
    let ticket = inbox.ticket(ticket_id);
    let contact = ticket.requester_uuid.expect("a requester");
    assert_ne!(contact, customer);
    bs_own_contact(&inbox, contact);
    as_contact_untouched(&inbox, a, customer, "fwd@guest.example", "none");
    assert_eq!(
        view_request(&inbox, contact, ticket_id).await,
        ticket_path(ticket.number)
    );
}

/// A reply on the thread is B's contact's, appended to its ticket; A's
/// contact for the address takes no part. Design §3.2, §4 flows 1 and 6, D6.
#[actix_web::test]
async fn a_reply_on_an_existing_thread_is_bs_own_contacts() {
    let (inbox, a) = inbox_on_b();
    let guest = guest_of(&inbox.pool, a, "reply@guest.example");
    let ticket_id = opened(
        inbox
            .receive(
                &message("Sam <reply@guest.example>", "Printer", "thread-1"),
                Utc::now(),
            )
            .await,
    );
    let contact = inbox.ticket(ticket_id).requester_uuid.expect("a requester");

    let reply = "From: Sam <reply@guest.example>\r\nTo: support@example.com\r\n\
                 Subject: Re: Printer\r\nMessage-ID: <thread-2@customer.example>\r\n\
                 In-Reply-To: <thread-1@customer.example>\r\n\
                 References: <thread-1@customer.example>\r\n\
                 Date: Mon, 1 Jan 2024 10:00:00 +0000\r\n\r\nStill broken.\r\n";
    let outcome = inbox.receive(reply, Utc::now()).await;
    assert!(
        matches!(outcome, PipelineOutcome::ReplyAppended { ticket_id: t, .. } if t == ticket_id),
        "{outcome:?}"
    );
    assert_eq!(inbox.ticket(ticket_id).requester_uuid, Some(contact));
    assert_ne!(contact, guest);
    bs_own_contact(&inbox, contact);
    as_contact_untouched(&inbox, a, guest, "reply@guest.example", "none");
}

/// B's request form, given an address A knows, makes B's own contact, whose
/// link opens the request. Design §3.2, §4 flows 1 and 6, D6.
#[actix_web::test]
async fn the_guest_form_makes_bs_own_contact_for_an_address_another_workspace_knows() {
    let (inbox, a) = inbox_on_b();
    let guest = guest_of(&inbox.pool, a, "form@guest.example");

    let created = submit_form(&inbox, "Form@Guest.example", false);
    assert_ne!(created.user.uuid, guest);
    assert!(created.is_new_guest);
    bs_own_contact(&inbox, created.user.uuid);
    as_contact_untouched(&inbox, a, guest, "form@guest.example", "none");
    assert_eq!(
        view_request(&inbox, created.user.uuid, created.ticket.id).await,
        ticket_path(created.ticket.number)
    );
}

/// With confirmation required, a request to B from an address A knows is
/// B's own contact's, held until it confirms, and confirming releases it in
/// B and proves the address in B alone (W-local proof): A's contact and every
/// global record are untouched. Design §3.2, §3.4, §4 flow 1, D6.
#[actix_web::test]
async fn a_held_request_from_an_address_another_workspace_knows_is_confirmed_in_b() {
    use backend::schema::reset_tokens as rt;
    use backend::utils::reset_tokens::{ResetTokenUtils, TokenType};

    let (inbox, a) = inbox_on_b();
    let b = inbox.ws.workspace_id;
    let guest = guest_of(&inbox.pool, a, "held@guest.example");

    let created = submit_form(&inbox, "held@guest.example", true);
    let contact = created.user.uuid;
    assert_ne!(contact, guest, "B's own contact, not A's");
    assert!(created.is_new_guest);
    assert_eq!(
        created.ticket.verification_state.as_deref(),
        Some("pending")
    );
    bs_own_contact(&inbox, contact);
    assert_eq!(
        bs_record(&inbox, "held@guest.example"),
        (contact, "none".into())
    );

    // The confirmation the form sends names B. (Mailing its link needs a
    // configured origin; the token is stored first either way.)
    let http = actix_web::test::TestRequest::default().to_http_request();
    {
        use actix_web::HttpMessage as _;
        http.extensions_mut()
            .insert(context_of(&mut conn(&inbox.pool), b));
    }
    let actor = ActorContext::system("guest:ticket_create").with_workspace(b);
    with_actor_context::<_, diesel::result::Error>(&mut conn(&inbox.pool), &actor, |c| {
        backend::handlers::users::send_guest_ticket_confirmation(
            c,
            &backend::utils::client_ip::RequestOrigin::of(&http),
            contact,
            "held@guest.example",
            b,
            created.ticket.id,
        );
        Ok(())
    })
    .expect("send confirmation");
    let metadata: Option<serde_json::Value> = rt::table
        .filter(rt::user_uuid.eq(contact))
        .select(rt::metadata)
        .first(&mut seed_conn(&inbox))
        .expect("token");
    let metadata = metadata.expect("metadata");
    assert_eq!(metadata["workspace_id"], b);
    assert_eq!(
        metadata["ticket_ids"],
        serde_json::json!([created.ticket.id])
    );

    // Another request held under the same address: a stranger may have
    // filed it, so confirming this one mustn't release it.
    let other = submit_form(&inbox, "held@guest.example", true);

    // Confirming with such a token releases the request in B, and only it.
    let issued = ResetTokenUtils::create_reset_token(contact, TokenType::Invitation);
    backend::repository::reset_tokens::create_reset_token(
        &mut seed_conn(&inbox),
        &issued.token_hash,
        contact,
        TokenType::Invitation.as_str(),
        None,
        None,
        issued.expires_at,
        Some(serde_json::json!({
            "source": "guest_ticket_submission",
            "workspace_id": b,
            "ticket_ids": [created.ticket.id],
            "sent_to": "held@guest.example",
        })),
    )
    .expect("mint token");
    let (_dir, search) = search(&inbox.pool);
    let app = actix_web::test::init_service(
        App::new()
            .app_data(web::Data::new(inbox.pool.clone()))
            .app_data(web::Data::new(search))
            .route(
                "/confirm-guest",
                web::post().to(backend::handlers::invitation::confirm_guest_submission),
            ),
    )
    .await;
    let req = actix_web::test::TestRequest::post()
        .uri("/confirm-guest")
        .set_json(serde_json::json!({ "token": issued.raw_token }))
        .to_request();
    let resp = actix_web::test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);
    assert_eq!(
        inbox
            .ticket(created.ticket.id)
            .verification_state
            .as_deref(),
        Some("verified")
    );
    assert_eq!(role_in(&inbox.pool, b, contact).as_deref(), Some("member"));
    assert_eq!(
        view_request(&inbox, contact, created.ticket.id).await,
        ticket_path(created.ticket.number)
    );
    assert_eq!(
        inbox.ticket(other.ticket.id).verification_state.as_deref(),
        Some("pending"),
        "the other held request stays held"
    );
    // The confirmation POST proved the address in B, and nowhere else.
    assert_eq!(
        bs_record(&inbox, "held@guest.example"),
        (contact, "proven_here".into())
    );
    assert!(!address_verified(&inbox, contact), "nothing global");
    as_contact_untouched(&inbox, a, guest, "held@guest.example", "none");
}

/// A confirmation minted before tokens named their tickets releases the
/// request filed with it, and not one filed for the same address an hour
/// earlier. It proves no address. The requester is B's own contact for an
/// address A knows. Design §3.2, §4 flow 1, D6.
#[actix_web::test]
async fn a_confirmation_from_before_tokens_named_tickets_releases_only_its_own() {
    let (inbox, a) = inbox_on_b();
    let b = inbox.ws.workspace_id;
    let guest = guest_of(&inbox.pool, a, "older@guest.example");
    let earlier = submit_form(&inbox, "older@guest.example", true);
    let contact = earlier.user.uuid;
    assert_ne!(contact, guest, "B's own contact, not A's");
    let actor = ActorContext::system("test:backdate").with_workspace(b);
    with_actor_context::<_, diesel::result::Error>(&mut conn(&inbox.pool), &actor, |c| {
        diesel::sql_query("UPDATE tickets SET created_at = now() - interval '1 hour' WHERE id = $1")
            .bind::<diesel::sql_types::Integer, _>(earlier.ticket.id)
            .execute(c)
    })
    .expect("backdate");
    let created = submit_form(&inbox, "older@guest.example", true);

    // As the form minted it then: no ticket_ids, no sent_to.
    let raw = invitation_token(
        &inbox,
        contact,
        serde_json::json!({ "source": "guest_ticket_submission", "workspace_id": b }),
        Utc::now() + chrono::Duration::days(7),
    );
    let (_dir, search) = search(&inbox.pool);
    let app = actix_web::test::init_service(
        App::new()
            .app_data(web::Data::new(inbox.pool.clone()))
            .app_data(web::Data::new(search))
            .route(
                "/confirm-guest",
                web::post().to(backend::handlers::invitation::confirm_guest_submission),
            ),
    )
    .await;
    let req = actix_web::test::TestRequest::post()
        .uri("/confirm-guest")
        .set_json(serde_json::json!({ "token": raw }))
        .to_request();
    assert_eq!(actix_web::test::call_service(&app, req).await.status(), 200);
    assert_eq!(
        state_of(&inbox, created.ticket.id).as_deref(),
        Some("verified")
    );
    assert_eq!(
        state_of(&inbox, earlier.ticket.id).as_deref(),
        Some("pending"),
        "the request filed an hour earlier stays held"
    );
    // B's contact, and no address proven: it went to whatever the form was
    // given.
    assert_eq!(created.user.uuid, contact);
    bs_own_contact(&inbox, contact);
    assert_eq!(
        bs_record(&inbox, "older@guest.example"),
        (contact, "none".into())
    );
    assert!(!address_verified(&inbox, contact));
    as_contact_untouched(&inbox, a, guest, "older@guest.example", "none");
}

/// No seat anywhere: they may have been removed here before removal kept the
/// row, so their mail opens a ticket but seats nobody.
#[actix_web::test]
async fn a_requester_with_no_seat_anywhere_is_not_seated() {
    let (inbox, _a) = inbox_on_b();
    let b = inbox.ws.workspace_id;
    let former = guest_of(&inbox.pool, b, "legacy@guest.example");
    delete_rows(&inbox, former, None);

    let ticket_id = opened(
        inbox
            .receive(
                &message("Sam <legacy@guest.example>", "Again", "legacy-1"),
                Utc::now(),
            )
            .await,
    );
    assert_eq!(inbox.ticket(ticket_id).requester_uuid, Some(former));
    assert_eq!(rows_in(&inbox, b, former), 0, "not seated");
}

/// A deleted person of A is never seated in B: B knows nothing of them and
/// makes its own contact for the address (design §3.2, P1, §4 flow 1).
#[actix_web::test]
async fn a_deleted_account_is_not_seated() {
    let (inbox, a) = inbox_on_b();
    let b = inbox.ws.workspace_id;
    let gone = guest_of(&inbox.pool, a, "gone@guest.example");
    run_in_workspace(&inbox.pool, REF, a, |c| {
        backend::repository::users::soft_delete_user(&gone, c)
    })
    .expect("soft delete");

    let ticket_id = opened(
        inbox
            .receive(
                &message("Sam <gone@guest.example>", "Hello", "gone-1"),
                Utc::now(),
            )
            .await,
    );
    let contact = inbox.ticket(ticket_id).requester_uuid.expect("a requester");
    assert_ne!(contact, gone, "B's own contact, not A's deleted one");
    bs_own_contact(&inbox, contact);
    assert_eq!(rows_in(&inbox, b, gone), 0, "not seated");
}

/// A person the team removed stays removed when they write in again: the
/// mail still opens a ticket, as it always has, but their seat is not given
/// back, so their link signs nobody in. A staff member writing in keeps the
/// role they hold.
#[actix_web::test]
async fn a_removed_requester_stays_removed_and_staff_keep_their_role() {
    let (inbox, _a) = inbox_on_b();
    let b = inbox.ws.workspace_id;
    // B's contact, which has no seat elsewhere to lend it one (design §3.2:
    // a contact is seated only at home), so only the removal keeps it out.
    let former = guest_of(&inbox.pool, b, "former@guest.example");
    let removed = run_in_workspace(&inbox.pool, REF, b, |c| {
        workspaces::remove_membership(c, b, former, SeatWriteAuthority::Product)
    })
    .expect("remove");
    assert_eq!(removed, RemoveMembershipOutcome::Removed);

    let ticket_id = opened(
        inbox
            .receive(
                &message("Former <former@guest.example>", "Again", "removed-1"),
                Utc::now(),
            )
            .await,
    );
    assert_eq!(inbox.ticket(ticket_id).requester_uuid, Some(former));
    assert_eq!(role_in(&inbox.pool, b, former), None, "still removed");
    assert!(!is_member(&inbox, former));
    assert_eq!(
        view_request(&inbox, former, ticket_id).await,
        sign_in_error()
    );

    // B's admin, verified, mails the desk directly.
    let admin = inbox.ws.admin_uuid;
    verified_email(&inbox, admin, "admin@b.example");
    let ticket_id = opened(
        inbox
            .receive(
                &message("Admin <admin@b.example>", "My own laptop", "admin-1"),
                Utc::now(),
            )
            .await,
    );
    assert_eq!(inbox.ticket(ticket_id).requester_uuid, Some(admin));
    assert_eq!(role_in(&inbox.pool, b, admin).as_deref(), Some("admin"));
}

/// A ticket's verification state, read past row security.
fn state_of(inbox: &Inbox, ticket: i32) -> Option<String> {
    use backend::schema::tickets as t;
    t::table
        .find(ticket)
        .select(t::verification_state)
        .first(&mut seed_conn(inbox))
        .expect("ticket")
}

/// A guest confirmation for `user` naming `ws` and the held `ticket`, sent to
/// `address`, as the form mints one.
fn guest_confirmation(
    inbox: &Inbox,
    user: uuid::Uuid,
    ws: i32,
    ticket: i32,
    address: &str,
) -> String {
    use backend::utils::reset_tokens::{ResetTokenUtils, TokenType};
    let issued = ResetTokenUtils::create_reset_token(user, TokenType::Invitation);
    backend::repository::reset_tokens::create_reset_token(
        &mut seed_conn(inbox),
        &issued.token_hash,
        user,
        TokenType::Invitation.as_str(),
        None,
        None,
        issued.expires_at,
        Some(serde_json::json!({
            "source": "guest_ticket_submission",
            "workspace_id": ws,
            "ticket_ids": [ticket],
            "sent_to": address,
        })),
    )
    .expect("mint token");
    issued.raw_token
}

/// Whether the confirmation `raw` is spent.
fn spent(inbox: &Inbox, raw: &str) -> bool {
    use backend::schema::reset_tokens as rt;
    let hash = backend::utils::reset_tokens::ResetTokenUtils::hash_token(raw);
    rt::table
        .filter(rt::token_hash.eq(hash))
        .select(rt::is_used)
        .first(&mut seed_conn(inbox))
        .expect("token")
}

/// Whether any of `user`'s addresses is verified.
fn address_verified(inbox: &Inbox, user: uuid::Uuid) -> bool {
    use backend::schema::user_emails as e;
    e::table
        .filter(e::user_uuid.eq(user))
        .filter(e::is_verified.eq(true))
        .count()
        .get_result::<i64>(&mut seed_conn(inbox))
        .expect("count")
        > 0
}

/// `user`'s local password identities.
fn local_identities(inbox: &Inbox, user: uuid::Uuid) -> i64 {
    use backend::schema::user_auth_identities as i;
    i::table
        .filter(i::user_uuid.eq(user))
        .filter(i::provider_type.eq("local"))
        .count()
        .get_result(&mut seed_conn(inbox))
        .expect("count")
}

/// Accept a confirmation with a password, as self-hosted's accept page does.
async fn accept_with_password(inbox: &Inbox, raw: &str) -> u16 {
    let (_dir, search) = search(&inbox.pool);
    let app = actix_web::test::init_service(
        App::new()
            .app_data(web::Data::new(inbox.pool.clone()))
            .app_data(web::Data::new(search))
            .route(
                "/accept",
                web::post().to(backend::handlers::invitation::accept_invitation),
            ),
    )
    .await;
    let req = actix_web::test::TestRequest::post()
        .uri("/accept")
        .set_json(serde_json::json!({ "token": raw, "password": "correct horse battery" }))
        .to_request();
    match actix_web::test::try_call_service(&app, req).await {
        Ok(r) => r.status().as_u16(),
        Err(e) => e.as_response_error().status_code().as_u16(),
    }
}

/// Self-hosted, where the link sets a password: confirming B's held request
/// releases it in B. The requester is B's own contact for an address A
/// knows (design §3.2, §4 flow 1, D6), and setting a password is an account
/// event that promotes it in place (§3.4, §3.5, §4 flow 4); A's contact is
/// untouched.
#[actix_web::test]
async fn accepting_with_a_password_releases_the_request_where_it_was_held() {
    let (inbox, a) = inbox_on_b();
    let b = inbox.ws.workspace_id;
    let guest = guest_of(&inbox.pool, a, "password@guest.example");
    let created = submit_form(&inbox, "password@guest.example", true);
    let contact = created.user.uuid;
    assert_ne!(contact, guest);

    let raw = guest_confirmation(
        &inbox,
        contact,
        b,
        created.ticket.id,
        "password@guest.example",
    );
    assert_eq!(accept_with_password(&inbox, &raw).await, 200);
    assert_eq!(
        state_of(&inbox, created.ticket.id).as_deref(),
        Some("verified")
    );
    assert_eq!(role_in(&inbox.pool, b, contact).as_deref(), Some("member"));
    assert!(spent(&inbox, &raw));
    as_contact_untouched(&inbox, a, guest, "password@guest.example", "none");
}

/// A write the confirmation can't make (here, the password it sets) leaves
/// the request held and the link usable; following it again once the fault
/// clears releases the request. The requester is B's own contact (design
/// §3.2, §4 flow 1, D6); B's contact is seated when made, so the fault is on
/// the password rather than on a seat.
#[actix_web::test]
async fn a_failed_seat_leaves_the_request_recoverable() {
    let (inbox, _a) = inbox_on_b();
    let b = inbox.ws.workspace_id;
    let created = submit_form(&inbox, "fault@guest.example", true);
    let contact = created.user.uuid;
    let raw = guest_confirmation(&inbox, contact, b, created.ticket.id, "fault@guest.example");

    diesel::sql_query(
        "CREATE FUNCTION test_refuse_password() RETURNS trigger LANGUAGE plpgsql AS \
         $$ BEGIN RAISE EXCEPTION 'password refused'; END $$",
    )
    .execute(&mut seed_conn(&inbox))
    .expect("install fault");
    diesel::sql_query(format!(
        "CREATE TRIGGER test_refuse_password BEFORE INSERT OR UPDATE ON user_auth_identities \
         FOR EACH ROW WHEN (NEW.user_uuid = '{contact}') EXECUTE FUNCTION test_refuse_password()"
    ))
    .execute(&mut seed_conn(&inbox))
    .expect("install fault");
    assert_eq!(accept_with_password(&inbox, &raw).await, 500);
    assert_eq!(
        state_of(&inbox, created.ticket.id).as_deref(),
        Some("pending")
    );
    assert!(!spent(&inbox, &raw), "the link still works");
    // Nothing else stuck either: B's record is unproven and no password was
    // set.
    assert_eq!(bs_record(&inbox, "fault@guest.example").1, "none");
    assert_eq!(local_identities(&inbox, contact), 0);

    diesel::sql_query("DROP TRIGGER test_refuse_password ON user_auth_identities")
        .execute(&mut seed_conn(&inbox))
        .expect("clear fault");
    assert_eq!(accept_with_password(&inbox, &raw).await, 200);
    assert_eq!(
        state_of(&inbox, created.ticket.id).as_deref(),
        Some("verified")
    );
    assert_eq!(role_in(&inbox.pool, b, contact).as_deref(), Some("member"));
    assert_eq!(local_identities(&inbox, contact), 1);
}

/// Mint an invitation token for `user` with `metadata`, expiring at
/// `expires_at`.
fn invitation_token(
    inbox: &Inbox,
    user: uuid::Uuid,
    metadata: serde_json::Value,
    expires_at: chrono::DateTime<chrono::Utc>,
) -> String {
    use backend::utils::reset_tokens::{ResetTokenUtils, TokenType};
    let issued = ResetTokenUtils::create_reset_token(user, TokenType::Invitation);
    backend::repository::reset_tokens::create_reset_token(
        &mut seed_conn(inbox),
        &issued.token_hash,
        user,
        TokenType::Invitation.as_str(),
        None,
        None,
        expires_at,
        Some(metadata),
    )
    .expect("mint token");
    issued.raw_token
}

/// Stands in for the workspace-context middleware: the workspace in app data.
async fn origin_of(
    req: actix_web::dev::ServiceRequest,
    next: actix_web::middleware::Next<impl actix_web::body::MessageBody>,
) -> Result<actix_web::dev::ServiceResponse<impl actix_web::body::MessageBody>, actix_web::Error> {
    use actix_web::HttpMessage as _;
    if let Some(ctx) = req.app_data::<web::Data<backend::extractors::WorkspaceContext>>() {
        let ctx = ctx.get_ref().clone();
        req.extensions_mut().insert(ctx);
    }
    next.call(req).await
}

/// A confirmation for B's held request, followed on A's origin, is refused as
/// any bad link is: it would release in B and sign in to A.
#[actix_web::test]
async fn a_confirmation_on_another_workspaces_origin_is_refused() {
    let (inbox, a) = inbox_on_b();
    let b = inbox.ws.workspace_id;
    let guest = guest_of(&inbox.pool, a, "elsewhere@guest.example");
    let created = submit_form(&inbox, "elsewhere@guest.example", true);
    let raw = guest_confirmation(
        &inbox,
        guest,
        b,
        created.ticket.id,
        "elsewhere@guest.example",
    );
    let (_dir, search) = search(&inbox.pool);
    let app = actix_web::test::init_service(
        App::new()
            .app_data(web::Data::new(inbox.pool.clone()))
            .app_data(web::Data::new(search))
            .app_data(web::Data::new(context_of(&mut conn(&inbox.pool), a)))
            .wrap(actix_web::middleware::from_fn(origin_of))
            .route(
                "/confirm-guest",
                web::post().to(backend::handlers::invitation::confirm_guest_submission),
            ),
    )
    .await;
    let req = actix_web::test::TestRequest::post()
        .uri("/confirm-guest")
        .set_json(serde_json::json!({ "token": raw }))
        .to_request();
    let status = match actix_web::test::try_call_service(&app, req).await {
        Ok(r) => r.status().as_u16(),
        Err(e) => e.as_response_error().status_code().as_u16(),
    };
    assert_eq!(status, 400);
    assert_eq!(
        state_of(&inbox, created.ticket.id).as_deref(),
        Some("pending")
    );
    assert!(!spent(&inbox, &raw));
}

/// An expired guest confirmation, accepted with a password, gets the answer
/// any expired invitation gets.
#[actix_web::test]
async fn an_expired_confirmation_is_answered_as_any_expired_invitation() {
    let (inbox, a) = inbox_on_b();
    let b = inbox.ws.workspace_id;
    let guest = guest_of(&inbox.pool, a, "late@guest.example");
    let past = chrono::Utc::now() - chrono::Duration::hours(1);
    let expired_guest = invitation_token(
        &inbox,
        guest,
        serde_json::json!({ "source": "guest_ticket_submission", "workspace_id": b }),
        past,
    );
    let expired_invite = invitation_token(&inbox, guest, serde_json::json!({}), past);

    let answer = |raw: String| {
        let inbox = &inbox;
        async move {
            let (_dir, search) = search(&inbox.pool);
            let app = actix_web::test::init_service(
                App::new()
                    .app_data(web::Data::new(inbox.pool.clone()))
                    .app_data(web::Data::new(search))
                    .route(
                        "/accept",
                        web::post().to(backend::handlers::invitation::accept_invitation),
                    ),
            )
            .await;
            let req = actix_web::test::TestRequest::post()
                .uri("/accept")
                .set_json(serde_json::json!({ "token": raw, "password": "correct horse battery" }))
                .to_request();
            let resp = match actix_web::test::try_call_service(&app, req).await {
                Ok(r) => r.into_parts().1,
                Err(e) => e.error_response(),
            };
            let status = resp.status().as_u16();
            let body = actix_web::body::to_bytes(resp.into_body())
                .await
                .expect("body");
            (status, body)
        }
    };
    let guest_answer = answer(expired_guest).await;
    assert_eq!(guest_answer, answer(expired_invite).await);
    assert_eq!(guest_answer.0, 400);
}
