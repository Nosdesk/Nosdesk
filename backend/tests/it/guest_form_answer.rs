//! The request form answers every address the same way, so it can't be asked
//! whether an address has an account here or anywhere on the deployment.
//!
//! Through the form's own route, with confirmation on or off: a new address,
//! one whose unverified account is reused, one with a verified account here,
//! one held as a verified secondary in another case, one whose verified
//! account is seated only in another workspace, one of a team member
//! elsewhere, and (with confirmation on) one with too many requests waiting
//! all get one status, one set of headers and one body. Nothing
//! ticket-derived is in it, and the body says what to do if you already have
//! an account. What became of each submission is decided after the answer
//! goes out, so the answer's timing doesn't depend on it.

#![allow(clippy::expect_used)]

use std::sync::Arc;

use actix_web::{web, App};
use diesel::prelude::*;

use backend::repository::user_helpers::{find_or_create_guest_user, GuestUserResult};
use backend::services::search::SearchService;
use backend::sync::session::run_in_workspace;
use backend::utils::storage::{create_storage, Storage, StorageConfig};

use crate::common::{self, TestDb, TestPool};
use crate::portal_session::context_of;

const REF: &str = "test:guest_form_answer";

struct Form {
    db: TestDb,
    pool: TestPool,
    a: i32,
    b: i32,
    _dirs: (tempfile::TempDir, tempfile::TempDir),
    search: Arc<SearchService>,
    storage: Arc<dyn Storage>,
}

/// Two workspaces; B's request form is on, with confirmation as given.
fn form(verification_required: bool) -> Form {
    common::ensure_test_keyring();
    let db = TestDb::new();
    let seeded = common::seed_two_workspaces(&mut db.pool_with_size(2).get().expect("conn"));
    let b = seeded.b.workspace_id;
    clear_daily_count(b);
    let pool = db.runtime_pool(6);
    // A new workspace's settings row is made on first read.
    run_in_workspace(&pool, REF, b, |c| {
        backend::repository::site_settings::get_site_settings(c).map(|_| ())
    })
    .expect("settings row");
    {
        use backend::schema::site_settings as ss;
        let rows = diesel::update(ss::table.filter(ss::workspace_id.eq(b)))
            .set((
                ss::guest_tickets_enabled.eq(true),
                ss::guest_ticket_email_verification.eq(verification_required),
            ))
            .execute(&mut db.pool_with_size(1).get().expect("conn"))
            .expect("turn the form on");
        assert_eq!(rows, 1);
    }
    let search_dir = tempfile::tempdir().expect("search dir");
    let search = Arc::new(SearchService::new(search_dir.path(), &pool).expect("search"));
    let storage_dir = tempfile::tempdir().expect("storage dir");
    let storage = create_storage(StorageConfig::Local {
        base_path: storage_dir.path().to_string_lossy().into_owned(),
    });
    Form {
        a: seeded.a.workspace_id,
        b,
        db,
        pool,
        _dirs: (search_dir, storage_dir),
        search,
        storage,
    }
}

/// Forget the form's daily count for `ws` in the limiter's Redis, which
/// outlives the sandbox database, so earlier runs that reused the workspace
/// id can't spend this one's allowance. Redis being away is fine: the limit
/// fails open.
fn clear_daily_count(ws: i32) {
    let Ok(client) = redis::Client::open(backend::utils::rate_limit::get_redis_url()) else {
        return;
    };
    if let Ok(mut conn) = client.get_connection_with_timeout(std::time::Duration::from_secs(1)) {
        let _: redis::RedisResult<()> = redis::cmd("DEL")
            .arg(format!("guest_tickets_day:{ws}"))
            .query(&mut conn);
    }
}

/// The form's challenge for `ws`, solved, as a browser sends it. Issued ten
/// seconds ago, so it is past the minimum age.
fn solved_challenge(ws: i32) -> serde_json::Value {
    use ring::hmac;
    let secret = std::env::var("JWT_SECRET").expect("JWT_SECRET");
    let outer = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
    let key = hmac::Key::new(
        hmac::HMAC_SHA256,
        hmac::sign(&outer, b"nosdesk-form-challenge-v1").as_ref(),
    );
    let now = chrono::Utc::now().timestamp();
    let nonce = uuid::Uuid::new_v4().simple().to_string();
    let c = backend::utils::form_challenge::issue_with(&key, ws, now - 10, 7, &nonce);
    serde_json::json!({
        "challenge": c.challenge,
        "salt": c.salt,
        "signature": c.signature,
        "number": 7,
    })
}

#[derive(QueryableByName)]
struct Count {
    #[diesel(sql_type = diesel::sql_types::BigInt)]
    n: i64,
}

impl Form {
    fn superuser(&self) -> backend::db::DbConnection {
        self.db.pool_with_size(1).get().expect("conn")
    }

    /// A guest account of workspace A, which B's form reuses.
    fn guest_of_a(&self, email: &str) {
        run_in_workspace(
            &self.pool,
            REF,
            self.a,
            |c| match find_or_create_guest_user(c, self.a, email, "Sam", None)? {
                GuestUserResult::Created(_) => Ok(()),
                _ => panic!("expected a new guest"),
            },
        )
        .expect("guest");
    }

    /// A member of B with these addresses: (address, primary, verified).
    fn member_of_b(&self, addresses: &[(&str, bool, bool)]) -> uuid::Uuid {
        self.account_in(self.b, "member", addresses)
    }

    /// An account seated in `ws` as `role`, with these addresses: (address,
    /// primary, verified).
    fn account_in(&self, ws: i32, role: &str, addresses: &[(&str, bool, bool)]) -> uuid::Uuid {
        let mut c = self.superuser();
        let user = common::insert_plain_user(&mut c, "Account Holder");
        for (email, is_primary, is_verified) in addresses {
            diesel::insert_into(backend::schema::user_emails::table)
                .values(&backend::models::NewUserEmail {
                    user_uuid: user,
                    email: (*email).into(),
                    email_type: "personal".into(),
                    is_primary: *is_primary,
                    is_verified: *is_verified,
                    source: None,
                })
                .execute(&mut c)
                .expect("email");
        }
        common::seat(&mut c, ws, user, role);
        user
    }

    /// A workspace named `slug` in which `user` held a `role` seat that was
    /// since removed.
    fn removed_seat(&self, slug: &str, user: uuid::Uuid, role: &str) {
        #[derive(QueryableByName)]
        struct Id {
            #[diesel(sql_type = diesel::sql_types::Integer)]
            id: i32,
        }
        let mut c = self.superuser();
        let ws =
            diesel::sql_query("INSERT INTO workspaces (slug, name) VALUES ($1, $1) RETURNING id")
                .bind::<diesel::sql_types::Text, _>(slug)
                .get_result::<Id>(&mut c)
                .expect("workspace")
                .id;
        common::seat(&mut c, ws, user, role);
        self.remove_seat(ws, user);
    }

    /// Remove `user`'s seat in `ws`, as an admin does.
    fn remove_seat(&self, ws: i32, user: uuid::Uuid) {
        diesel::sql_query(
            "UPDATE workspace_members SET removed_at = now() \
             WHERE workspace_id = $1 AND user_uuid = $2",
        )
        .bind::<diesel::sql_types::Integer, _>(ws)
        .bind::<diesel::sql_types::Uuid, _>(user)
        .execute(&mut self.superuser())
        .expect("remove the seat");
    }

    /// Whether `user` is a contact of B (design §3.2).
    fn is_contact_of_b(&self, user: uuid::Uuid) -> bool {
        use backend::schema::users as u;
        u::table
            .find(user)
            .select(u::home_workspace_id)
            .first::<Option<i32>>(&mut self.superuser())
            .expect("person")
            == Some(self.b)
    }

    /// `user`'s role in B, `None` without an active seat.
    fn role_in_b(&self, user: uuid::Uuid) -> Option<String> {
        use backend::schema::workspace_members as m;
        m::table
            .filter(m::workspace_id.eq(self.b))
            .filter(m::user_uuid.eq(user))
            .filter(m::removed_at.is_null())
            .select(m::role)
            .first(&mut self.superuser())
            .optional()
            .expect("membership")
    }

    /// Tickets B holds for a requester with `email`, in any case.
    fn tickets_for(&self, email: &str) -> i64 {
        diesel::sql_query(
            "SELECT count(*) AS n FROM tickets t \
             WHERE t.workspace_id = $1 AND t.requester_uuid IN (\
               SELECT p.user_uuid FROM person_addresses p \
               WHERE p.workspace_id = $1 AND p.email_key = lower($2) \
               UNION SELECT e.user_uuid FROM user_emails e WHERE e.email_key = lower($2))",
        )
        .bind::<diesel::sql_types::Integer, _>(self.b)
        .bind::<diesel::sql_types::Text, _>(email)
        .get_result::<Count>(&mut self.superuser())
        .expect("count")
        .n
    }

    /// The addresses `user`'s portal sign-in links were sent to.
    fn sign_in_links_to(&self, user: uuid::Uuid) -> Vec<String> {
        use backend::schema::reset_tokens as rt;
        rt::table
            .filter(rt::user_uuid.eq(user))
            .filter(rt::token_type.eq("portal_magic_link"))
            .select(rt::metadata)
            .load::<Option<serde_json::Value>>(&mut self.superuser())
            .expect("tokens")
            .into_iter()
            .filter_map(|m| m?.get("sent_to")?.as_str().map(str::to_string))
            .collect()
    }

    /// Confirmations queued to `recipient`, compared case-insensitively.
    fn confirmations_to(&self, recipient: &str) -> i64 {
        diesel::sql_query(
            "SELECT count(*) AS n FROM outbound_emails \
             WHERE lower(recipient) = lower($1) AND idempotency_key LIKE $2",
        )
        .bind::<diesel::sql_types::Text, _>(recipient)
        .bind::<diesel::sql_types::Text, _>(format!(
            "{}%",
            backend::services::transactional_email::GUEST_CONFIRMATION_KEY_PREFIX
        ))
        .get_result::<Count>(&mut self.superuser())
        .expect("count")
        .n
    }

    /// Submit B's form from `email` through its route, and read the answer:
    /// status, headers (but the date) and body.
    async fn submit(&self, email: &str) -> (u16, Vec<(String, String)>, serde_json::Value) {
        // A canonical origin, so confirmation links can be built (self-hosted
        // would use FRONTEND_URL, which this binary leaves unset).
        self.submit_on(email, Some(format!("help-{}.example.com", self.b)))
            .await
    }

    /// [`Self::submit`] on an origin with `custom_domain` as its canonical
    /// host; with none, no confirmation link can be built.
    async fn submit_on(
        &self,
        email: &str,
        custom_domain: Option<String>,
    ) -> (u16, Vec<(String, String)>, serde_json::Value) {
        let mut ctx = context_of(&mut self.pool.get().expect("conn"), self.b);
        ctx.custom_domain = custom_domain;
        let app = actix_web::test::init_service(
            App::new()
                .app_data(web::Data::new(self.pool.clone()))
                .app_data(web::Data::new(self.search.clone()))
                .app_data(web::Data::new(self.storage.clone()))
                .app_data(web::Data::new(ctx))
                .wrap(actix_web::middleware::from_fn(resolve_workspace))
                .service(web::scope("/api/public").configure(backend::handlers::guest::config)),
        )
        .await;
        let req = actix_web::test::TestRequest::post()
            .uri("/api/public/tickets")
            .set_json(serde_json::json!({
                "name": "Sam",
                "email": email,
                "title": "Printer jammed",
                "description": "It jams on every page.",
                "challenge": solved_challenge(self.b),
            }))
            .to_request();
        let resp = actix_web::test::call_service(&app, req).await;
        let status = resp.status().as_u16();
        let mut headers: Vec<(String, String)> = resp
            .headers()
            .iter()
            .filter(|(k, _)| k.as_str() != "date")
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
            .collect();
        headers.sort();
        let body: serde_json::Value = actix_web::test::read_body_json(resp).await;
        (status, headers, body)
    }

    /// Wait for the filings the answers left running, until `done` holds.
    async fn until(&self, what: &str, done: impl Fn() -> bool) {
        for _ in 0..200 {
            if done() {
                return;
            }
            actix_web::rt::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        panic!("timed out waiting for {what}");
    }
}

/// Stands in for the workspace-context middleware: every request is for the
/// workspace the app was given.
async fn resolve_workspace(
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

async fn one_answer_for_every_address(verification_required: bool) {
    let f = form(verification_required);
    let tag = if verification_required { "on" } else { "off" };
    let fresh = format!("new-{tag}@example.com");
    let reused = format!("reused-{tag}@example.com");
    let claimed = format!("claimed-{tag}@example.com");
    f.guest_of_a(&reused);
    let holder = f.member_of_b(&[(&claimed, true, true)]);
    let alias_holder = f.member_of_b(&[
        (&format!("primary-{tag}@example.com"), true, true),
        (&format!("Alias-{tag}@Example.com"), false, true),
    ]);
    let alias_typed = format!("ALIAS-{tag}@example.COM");
    let seated_elsewhere = format!("elsewhere-{tag}@example.com");
    let requester_of_a = f.account_in(f.a, "member", &[(&seated_elsewhere, true, true)]);
    let staff_elsewhere = format!("agent-{tag}@example.com");
    let agent_of_a = f.account_in(f.a, "agent", &[(&staff_elsewhere, true, true)]);
    // An unverified account, a requester in A, once an agent of another team.
    let former_agent = format!("former-agent-{tag}@example.com");
    let former = f.account_in(f.a, "member", &[(&former_agent, true, false)]);
    f.removed_seat(&format!("former-team-{tag}"), former, "agent");

    let mut answers = vec![
        f.submit(&fresh).await,
        f.submit(&reused).await,
        f.submit(&claimed).await,
        f.submit(&alias_typed).await,
        f.submit(&seated_elsewhere).await,
        f.submit(&staff_elsewhere).await,
        f.submit(&former_agent).await,
    ];
    if verification_required {
        // An address with three requests waiting is told the same about a
        // fourth, which is not filed.
        let busy = format!("busy-{tag}@example.com");
        for n in 1..=3 {
            answers.push(f.submit(&busy).await);
            f.until("a held request", || f.tickets_for(&busy) == n)
                .await;
        }
        answers.push(f.submit(&busy).await);
        actix_web::rt::time::sleep(std::time::Duration::from_millis(500)).await;
        assert_eq!(f.tickets_for(&busy), 3, "the fourth is not filed");
    }
    for answer in &answers {
        assert_eq!(answer, &answers[0], "the same answer for every address");
    }
    let (status, _, body) = &answers[0];
    assert_eq!(*status, 202);
    let keys: Vec<&str> = body
        .as_object()
        .expect("object")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, ["message", "verification_required"], "{body}");
    assert_eq!(body["verification_required"], verification_required);
    let expected = if verification_required {
        "Check your email for what to do next."
    } else {
        "We'll be in touch by email."
    };
    assert_eq!(
        body["message"],
        format!(
            "{expected} If you already have an account with us, sign in and send your request \
             from there."
        )
    );

    // The answers match while the outcomes don't. B decides from its own
    // records alone (design P2, §3.2): every address it doesn't know becomes
    // B's own contact, whoever holds it elsewhere (D6), and an account B maps
    // the address to is held for a confirmation to its own address (§3.9).
    let pending = |to: &str| {
        let state = if verification_required {
            Some("pending".to_string())
        } else {
            None
        };
        assert_eq!(f.states_for(to), [state], "{to}");
    };
    for to in [
        &fresh,
        &reused,
        &alias_typed,
        &seated_elsewhere,
        &staff_elsewhere,
        &former_agent,
    ] {
        f.until("the request", || f.tickets_for(to) == 1).await;
        let (_, requester) = f.request_for(to);
        assert!(f.is_contact_of_b(requester), "{to}: B's own contact");
        pending(to);
        // Filed with the ticket: a confirmation for a new address always.
        assert_eq!(f.confirmations_to(to), 1, "{to}");
    }
    // A's guest, requester, agent and former agent are untouched by B.
    assert_eq!(f.role_in_b(requester_of_a), None);
    assert_eq!(f.role_in_b(agent_of_a), None);
    assert_eq!(f.role_in_b(former), None);
    // B's member's verified secondary is the member's own, never B's record
    // (§5: an account's other addresses are not copied into workspaces; §6:
    // B matches only what it recorded), so the address typed is a new
    // contact's and the member is sent nothing.
    assert!(f.sign_in_links_to(alias_holder).is_empty());
    // B's member's own address: B maps it to the member, an account, whose
    // request is held for a confirmation to that address (§3.9).
    f.until("the account holder's held request", || {
        f.tickets_for(&claimed) == 1
    })
    .await;
    assert_eq!(f.request_for(&claimed).1, holder);
    assert_eq!(f.states_for(&claimed), [Some("pending".into())]);
    assert_eq!(f.confirmations_to(&claimed), 1);
    // And is offered a sign-in link, at that own address (§3.9, §6).
    f.until("the account holder's sign-in link", || {
        !f.sign_in_links_to(holder).is_empty()
    })
    .await;
    assert_eq!(f.sign_in_links_to(holder), [claimed.to_lowercase()]);
}

/// A submission that fails to file is answered as any other: the failure is
/// the server's to log, not the submitter's to read.
#[actix_web::test]
async fn a_filing_that_fails_is_answered_the_same() {
    let f = form(false);
    let (status, _, body) = f.submit("before@example.com").await;
    f.until("a request", || f.tickets_for("before@example.com") == 1)
        .await;

    let mut c = f.superuser();
    diesel::sql_query(
        "CREATE FUNCTION test_refuse_ticket() RETURNS trigger LANGUAGE plpgsql AS \
         $$ BEGIN RAISE EXCEPTION 'ticket refused'; END $$",
    )
    .execute(&mut c)
    .expect("install fault");
    diesel::sql_query(
        "CREATE TRIGGER test_refuse_ticket BEFORE INSERT ON tickets FOR EACH ROW \
         EXECUTE FUNCTION test_refuse_ticket()",
    )
    .execute(&mut c)
    .expect("install fault");

    let (failed_status, _, failed_body) = f.submit("refused@example.com").await;
    assert_eq!((failed_status, &failed_body), (status, &body));
    actix_web::rt::time::sleep(std::time::Duration::from_millis(500)).await;
    assert_eq!(f.tickets_for("refused@example.com"), 0);
}

#[actix_web::test]
async fn with_confirmation_off_every_address_gets_one_answer() {
    one_answer_for_every_address(false).await;
}

#[actix_web::test]
async fn with_confirmation_on_every_address_gets_one_answer() {
    one_answer_for_every_address(true).await;
}

/// A held request whose confirmation can't be queued (here, no origin to
/// build its link on) is not filed either, so nothing waits on a link nobody
/// was sent. It is answered as any other.
#[actix_web::test]
async fn a_held_request_without_its_confirmation_is_not_filed() {
    let f = form(true);
    let (status, _, body) = f.submit("linked@example.com").await;
    f.until("a held request", || {
        f.tickets_for("linked@example.com") == 1
    })
    .await;
    let answer = f.submit_on("unlinked@example.com", None).await;
    assert_eq!((answer.0, &answer.2), (status, &body));
    actix_web::rt::time::sleep(std::time::Duration::from_millis(500)).await;
    assert_eq!(f.tickets_for("unlinked@example.com"), 0);
    assert_eq!(f.confirmations_to("unlinked@example.com"), 0);
}

impl Form {
    /// `n` request-form confirmations to `to` from workspace A today, as A's
    /// form would have queued them.
    fn confirmed_elsewhere(&self, to: &str, n: usize) {
        for i in 0..n {
            run_in_workspace(&self.pool, REF, self.a, |c| {
                backend::repository::outbound_emails::enqueue(
                    c,
                    backend::models::NewOutboundEmail {
                        channel_id: None,
                        ticket_id: None,
                        comment_id: None,
                        recipient: to.into(),
                        subject: "Confirm".into(),
                        body_text: "Confirm".into(),
                        body_html: None,
                        message_id: format!("elsewhere-{i}@nosdesk.test"),
                        in_reply_to: None,
                        references_list: vec![],
                        headers_json: serde_json::json!({}),
                        correlation_id: None,
                        idempotency_key: Some(format!(
                            "{}elsewhere-{to}-{i}",
                            backend::services::transactional_email::GUEST_CONFIRMATION_KEY_PREFIX
                        )),
                        sender_identity: backend::models::outbound_email_sender_identity::WORKSPACE
                            .into(),
                        mail_class: backend::models::outbound_email_mail_class::TRANSACTIONAL
                            .into(),
                    },
                )
                .map(|_| ())
            })
            .expect("seed a confirmation");
        }
    }

    /// The confirmation link's token in B's newest confirmation to `to`.
    fn confirmation_token(&self, to: &str) -> String {
        use backend::schema::outbound_emails as o;
        let body: String = o::table
            .filter(o::workspace_id.eq(self.b))
            .filter(diesel::dsl::sql::<diesel::sql_types::Bool>(&format!(
                "lower(recipient) = lower('{to}')"
            )))
            .order(o::id.desc())
            .select(o::body_text)
            .first(&mut self.superuser())
            .expect("confirmation");
        let at =
            body.find("accept-invitation?token=").expect("link") + "accept-invitation?token=".len();
        body[at..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect()
    }

    /// The request B holds for `email`: its id and requester.
    fn request_for(&self, email: &str) -> (i32, uuid::Uuid) {
        #[derive(QueryableByName)]
        struct Request {
            #[diesel(sql_type = diesel::sql_types::Integer)]
            id: i32,
            #[diesel(sql_type = diesel::sql_types::Uuid)]
            requester_uuid: uuid::Uuid,
        }
        let r: Request = diesel::sql_query(
            "SELECT t.id, t.requester_uuid FROM tickets t \
             WHERE t.workspace_id = $1 AND t.requester_uuid IN (\
               SELECT p.user_uuid FROM person_addresses p \
               WHERE p.workspace_id = $1 AND p.email_key = lower($2) \
               UNION SELECT e.user_uuid FROM user_emails e WHERE e.email_key = lower($2))",
        )
        .bind::<diesel::sql_types::Integer, _>(self.b)
        .bind::<diesel::sql_types::Text, _>(email)
        .get_result(&mut self.superuser())
        .expect("request");
        (r.id, r.requester_uuid)
    }

    /// POST `token` (and `password`, when given) to an invitation route:
    /// `confirm` for the passwordless confirmation, `accept` to set a
    /// password, `validate` to read the link. The status and body.
    async fn invitation(
        &self,
        route: &str,
        token: &str,
        password: Option<&str>,
    ) -> (u16, serde_json::Value) {
        let search_dir = tempfile::tempdir().expect("search dir");
        let search = SearchService::new(search_dir.path(), &self.pool).expect("search");
        let app = actix_web::test::init_service(
            App::new()
                .app_data(web::Data::new(self.pool.clone()))
                .app_data(web::Data::new(Arc::new(search)))
                .route(
                    "/confirm",
                    web::post().to(backend::handlers::invitation::confirm_guest_submission),
                )
                .route(
                    "/accept",
                    web::post().to(backend::handlers::invitation::accept_invitation),
                )
                .route(
                    "/validate",
                    web::post().to(backend::handlers::invitation::validate_invitation),
                ),
        )
        .await;
        let mut body = serde_json::json!({ "token": token });
        if let Some(password) = password {
            body["password"] = serde_json::json!(password);
        }
        let req = actix_web::test::TestRequest::post()
            .uri(&format!("/{route}"))
            .set_json(body)
            .to_request();
        let resp = match actix_web::test::try_call_service(&app, req).await {
            Ok(r) => r.into_parts().1,
            Err(e) => e.error_response(),
        };
        let status = resp.status().as_u16();
        let bytes = actix_web::body::to_bytes(resp.into_body())
            .await
            .expect("body");
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null),
        )
    }

    /// `user`'s local password hash, if they have one.
    fn local_password(&self, user: uuid::Uuid) -> Option<String> {
        use backend::schema::user_auth_identities as i;
        i::table
            .filter(i::user_uuid.eq(user))
            .filter(i::provider_type.eq("local"))
            .select(i::password_hash)
            .first::<Option<String>>(&mut self.superuser())
            .optional()
            .expect("identity")
            .flatten()
    }

    /// Give `user` a local password with this stored hash.
    fn set_local_password(&self, user: uuid::Uuid, email: &str, hash: &str) {
        diesel::sql_query(
            "INSERT INTO user_auth_identities (user_uuid, provider_type, external_id, email, \
             password_hash) VALUES ($1, 'local', $2, $2, $3)",
        )
        .bind::<diesel::sql_types::Uuid, _>(user)
        .bind::<diesel::sql_types::Text, _>(email)
        .bind::<diesel::sql_types::Text, _>(hash)
        .execute(&mut self.superuser())
        .expect("local password");
    }

    /// B's tickets for `email`, by verification state.
    fn states_for(&self, email: &str) -> Vec<Option<String>> {
        #[derive(QueryableByName)]
        struct State {
            #[diesel(sql_type = diesel::sql_types::Nullable<diesel::sql_types::Text>)]
            verification_state: Option<String>,
        }
        diesel::sql_query(
            "SELECT t.verification_state FROM tickets t \
             WHERE t.workspace_id = $1 AND t.requester_uuid IN (\
               SELECT p.user_uuid FROM person_addresses p \
               WHERE p.workspace_id = $1 AND p.email_key = lower($2) \
               UNION SELECT e.user_uuid FROM user_emails e WHERE e.email_key = lower($2)) ORDER BY t.id",
        )
        .bind::<diesel::sql_types::Integer, _>(self.b)
        .bind::<diesel::sql_types::Text, _>(email)
        .load::<State>(&mut self.superuser())
        .expect("states")
        .into_iter()
        .map(|s| s.verification_state)
        .collect()
    }
}

/// A request whose confirmation is held (here, the address's daily cap) is
/// named on the link the address was already sent from this workspace, so
/// that link releases it too. Following the link proves the mailbox, not that
/// its holder wrote the request that rode along: that one goes live but stays
/// unconfirmed, so mail about it stays redacted, while the request the link
/// was sent for is verified.
#[actix_web::test]
async fn a_request_held_at_the_cap_is_released_by_the_earlier_link() {
    let f = form(true);
    let to = "capped@example.com";
    f.confirmed_elsewhere(to, 2);
    f.submit(to).await;
    f.until("the first request and its link", || {
        f.tickets_for(to) == 1 && f.confirmations_to(to) == 3
    })
    .await;
    let raw = f.confirmation_token(to);
    f.submit(to).await;
    f.until("the held request", || f.tickets_for(to) == 2).await;
    assert_eq!(f.confirmations_to(to), 3, "nothing more is sent");

    let search_dir = tempfile::tempdir().expect("search dir");
    let search = SearchService::new(search_dir.path(), &f.pool).expect("search");
    let app = actix_web::test::init_service(
        App::new()
            .app_data(web::Data::new(f.pool.clone()))
            .app_data(web::Data::new(Arc::new(search)))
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
    assert_eq!(f.states_for(to), vec![Some("verified".to_string()), None]);

    let tickets: Vec<(i32, Option<uuid::Uuid>)> = {
        use backend::schema::tickets as t;
        t::table
            .filter(t::workspace_id.eq(f.b))
            .filter(t::submitted_via.eq(backend::models::SUBMITTED_VIA_GUEST))
            .order(t::id)
            .select((t::id, t::requester_uuid))
            .load(&mut f.superuser())
            .expect("tickets")
    };
    let [(own, Some(requester)), (rode_along, _)] = tickets[..] else {
        panic!("two tickets: {tickets:?}");
    };
    let text = |ticket: i32| {
        run_in_workspace(&f.pool, REF, f.b, |c| {
            Ok(
                backend::services::ticket_mail_redaction::ticket_mail_redaction_by_id(
                    c,
                    ticket,
                    backend::services::ticket_mail_redaction::Recipient::Address(to),
                ),
            )
        })
        .expect("redaction")
    };
    assert_eq!(
        text(own),
        backend::services::ticket_mail_redaction::TicketMailText::Full
    );
    assert_eq!(
        text(rode_along),
        backend::services::ticket_mail_redaction::TicketMailText::Redacted
    );
    // Live: nothing is waiting on a confirmation any more.
    let pending = run_in_workspace(&f.pool, REF, f.b, |c| {
        backend::repository::tickets::count_pending_for_requester(c, requester)
    })
    .expect("pending");
    assert_eq!(pending, 0);
}

/// A request whose confirmation is held with no earlier link outstanding is
/// not filed, so nothing waits on a link nobody was sent. It is answered as
/// any other.
#[actix_web::test]
async fn a_request_held_with_no_earlier_link_is_not_filed() {
    let f = form(true);
    let (status, _, body) = f.submit("linked@example.com").await;
    let to = "full@example.com";
    f.confirmed_elsewhere(to, 3);
    let answer = f.submit(to).await;
    assert_eq!((answer.0, &answer.2), (status, &body));
    f.until("the other request", || {
        f.tickets_for("linked@example.com") == 1
    })
    .await;
    actix_web::rt::time::sleep(std::time::Duration::from_millis(500)).await;
    assert_eq!(f.tickets_for(to), 0);
    assert_eq!(f.confirmations_to(to), 3);
}

/// A verified account seated only in another workspace writes in with
/// confirmation off. B knows nothing of it (design P2, §3.2, D6): the
/// request is B's own new contact's, filed live as any new address's is, and
/// the account elsewhere is untouched: no seat here, its password as it was.
#[actix_web::test]
async fn a_verified_account_seated_elsewhere_files_as_bs_own_contact() {
    let f = form(false);
    let to = "requester@example.com";
    let user = f.account_in(f.a, "member", &[(to, true, true)]);
    f.set_local_password(user, to, "existing-hash");

    f.submit("Requester@Example.com").await;
    f.until("the request and its confirmation", || {
        f.tickets_for(to) == 1 && f.confirmations_to(to) == 1
    })
    .await;
    let (_, requester) = f.request_for(to);
    assert_ne!(requester, user);
    assert!(f.is_contact_of_b(requester));
    assert_eq!(f.states_for(to), [None]);
    assert_eq!(f.role_in_b(user), None);
    assert_eq!(f.local_password(user).as_deref(), Some("existing-hash"));
}

/// A guest account with no way to sign in still sets a password with the
/// link where local passwords exist.
#[actix_web::test]
async fn a_guest_without_credentials_still_sets_a_password() {
    let f = form(true);
    let to = "newcomer@example.com";
    f.submit(to).await;
    f.until("the held request and its link", || {
        f.tickets_for(to) == 1 && f.confirmations_to(to) == 1
    })
    .await;
    let raw = f.confirmation_token(to);
    let (_, body) = f.invitation("validate", &raw, None).await;
    assert_eq!(body["password_required"], true, "{body}");
    let (status, body) = f
        .invitation("accept", &raw, Some("correct horse battery"))
        .await;
    assert_eq!(status, 200, "{body}");
    let (_, requester) = f.request_for(to);
    assert!(f.local_password(requester).is_some());
}

/// A member B removed files nothing, as before; an account seated nowhere,
/// one with a platform role and one that was on a team elsewhere are nobody
/// in B and file as B's new contacts.
#[actix_web::test]
async fn a_removed_member_files_nothing_and_accounts_elsewhere_are_bs_contacts() {
    let f = form(true);
    let removed = "removed@example.com";
    let removed_user = f.account_in(f.a, "member", &[(removed, true, true)]);
    {
        let mut c = f.superuser();
        common::seat(&mut c, f.b, removed_user, "member");
        diesel::sql_query(
            "UPDATE workspace_members SET removed_at = now() \
             WHERE workspace_id = $1 AND user_uuid = $2",
        )
        .bind::<diesel::sql_types::Integer, _>(f.b)
        .bind::<diesel::sql_types::Uuid, _>(removed_user)
        .execute(&mut c)
        .expect("remove the seat");
    }
    let unseated = "unseated@example.com";
    {
        let mut c = f.superuser();
        let user = common::insert_plain_user(&mut c, "Unseated");
        diesel::insert_into(backend::schema::user_emails::table)
            .values(&backend::models::NewUserEmail {
                user_uuid: user,
                email: unseated.into(),
                email_type: "personal".into(),
                is_primary: true,
                is_verified: true,
                source: None,
            })
            .execute(&mut c)
            .expect("email");
    }
    let reviewer = "reviewer@example.com";
    let reviewer_user = f.account_in(f.a, "member", &[(reviewer, true, true)]);
    diesel::sql_query("UPDATE users SET platform_role = 'audit_reviewer' WHERE uuid = $1")
        .bind::<diesel::sql_types::Uuid, _>(reviewer_user)
        .execute(&mut f.superuser())
        .expect("platform role");
    let former_agent = "former-agent@example.com";
    let former = f.account_in(f.a, "member", &[(former_agent, true, true)]);
    {
        let mut c = f.superuser();
        #[derive(QueryableByName)]
        struct Id {
            #[diesel(sql_type = diesel::sql_types::Integer)]
            id: i32,
        }
        let other = diesel::sql_query(
            "INSERT INTO workspaces (slug, name) VALUES ('former-team', 'Former team') \
             RETURNING id",
        )
        .get_result::<Id>(&mut c)
        .expect("another workspace")
        .id;
        common::seat(&mut c, other, former, "agent");
        diesel::sql_query(
            "UPDATE workspace_members SET removed_at = now() \
             WHERE workspace_id = $1 AND user_uuid = $2",
        )
        .bind::<diesel::sql_types::Integer, _>(other)
        .bind::<diesel::sql_types::Uuid, _>(former)
        .execute(&mut c)
        .expect("remove the agent seat");
    }

    let (status, _, body) = f.submit("baseline@example.com").await;
    for to in [removed, unseated, reviewer, former_agent] {
        let answer = f.submit(to).await;
        assert_eq!((answer.0, &answer.2), (status, &body), "{to}");
    }
    f.until("the baseline request", || {
        f.tickets_for("baseline@example.com") == 1
    })
    .await;
    // B maps the removed member's address to them (their seat row stays),
    // an account whose seat B removed: the neutral answer and nothing filed,
    // held or mailed, since no confirmation or sign-in could seat them again
    // (design §3.6: a removed seat stays removed).
    assert_eq!(f.tickets_for(removed), 0);
    assert_eq!(f.confirmations_to(removed), 0);
    assert!(f.sign_in_links_to(removed_user).is_empty());
    assert_eq!(
        f.role_in_b(removed_user),
        None,
        "a removed seat stays removed"
    );
    // The rest are nobody in B, whatever they are elsewhere (P2, §3.2, D6):
    // each address is B's own new contact's.
    for (to, user) in [
        (unseated, None),
        (reviewer, Some(reviewer_user)),
        (former_agent, Some(former)),
    ] {
        f.until("the request", || f.tickets_for(to) == 1).await;
        let (_, requester) = f.request_for(to);
        assert!(f.is_contact_of_b(requester), "{to}");
        assert_ne!(Some(requester), user, "{to}");
        assert_eq!(f.states_for(to), [Some("pending".into())], "{to}");
    }
}

impl Form {
    /// Whether the confirmation `raw` is spent.
    fn spent(&self, raw: &str) -> bool {
        use backend::schema::reset_tokens as rt;
        rt::table
            .filter(
                rt::token_hash.eq(backend::utils::reset_tokens::ResetTokenUtils::hash_token(
                    raw,
                )),
            )
            .select(rt::is_used)
            .first(&mut self.superuser())
            .expect("token")
    }
}

/// An account elsewhere that joins a team there after filing changes
/// nothing in B: the request is B's own contact's (design P1, P2, §3.2, D6),
/// and its confirmation releases it and seats nobody else.
#[actix_web::test]
async fn an_account_that_joined_a_team_since_filing_is_not_seated() {
    let f = form(true);
    let to = "now-agent@example.com";
    let user = f.account_in(f.a, "member", &[(to, true, true)]);
    f.submit(to).await;
    f.until("the held request and its link", || {
        f.tickets_for(to) == 1 && f.confirmations_to(to) == 1
    })
    .await;
    common::seat(&mut f.superuser(), f.a, user, "agent");
    let raw = f.confirmation_token(to);
    let (status, body) = f.invitation("confirm", &raw, None).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(f.states_for(to), [Some("verified".into())]);
    let (_, requester) = f.request_for(to);
    assert!(f.is_contact_of_b(requester));
    assert_eq!(f.role_in_b(requester).as_deref(), Some("member"));
    assert_eq!(f.role_in_b(user), None);
    assert!(f.spent(&raw));
}

/// An address a directory vouched for elsewhere is nobody's in B: the
/// request is B's own new contact's (design P2, §3.2, §3.3: a vouch is the
/// vouching workspace's alone). Its link asks for a password as any new
/// contact's does where local passwords exist (§4 flow 4), and setting one
/// is an account event that makes that contact an account in place (§3.4,
/// §3.5); the account elsewhere gets none.
#[actix_web::test]
async fn a_directory_vouched_address_elsewhere_is_bs_contact_who_sets_a_password() {
    let f = form(true);
    let to = "no-credentials@example.com";
    let user = f.account_in(
        f.a,
        "member",
        &[("primary-nc@example.com", true, false), (to, false, true)],
    );
    f.submit(to).await;
    f.until("the held request and its link", || {
        f.tickets_for(to) == 1 && f.confirmations_to(to) == 1
    })
    .await;
    let (_, requester) = f.request_for(to);
    assert_ne!(requester, user);
    assert!(f.is_contact_of_b(requester));
    let raw = f.confirmation_token(to);
    let (_, body) = f.invitation("validate", &raw, None).await;
    // §4 flow 4: B's new contact, where local passwords exist, sets one.
    assert_eq!(body["password_required"], true, "{body}");
    let (status, body) = f
        .invitation("accept", &raw, Some("correct horse battery"))
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(f.spent(&raw));
    assert_eq!(f.states_for(to), [Some("verified".into())]);
    assert!(f.local_password(requester).is_some(), "the contact's own");
    assert!(!f.is_contact_of_b(requester), "promoted in place (§3.5)");
    assert!(f.local_password(user).is_none(), "the account elsewhere");
}

/// A held request whose requester can no longer be seated here by the time
/// the link is followed (B removed its seat, or it was deleted) isn't
/// released: it stays held and the link is answered as an invalid one,
/// unspent. The requesters are B's own contacts (design §3.2): A's changes
/// would reach nothing in B (P1), so the seat and the deletion are B's.
#[actix_web::test]
async fn a_confirmation_that_can_seat_nobody_releases_nothing() {
    let f = form(true);
    let unseated = "unseated-since@example.com";
    let deleted = "deleted-since@example.com";
    for to in [unseated, deleted] {
        f.submit(to).await;
        f.until("the held request and its link", || {
            f.tickets_for(to) == 1 && f.confirmations_to(to) == 1
        })
        .await;
    }
    let unseated_user = f.request_for(unseated).1;
    let deleted_user = f.request_for(deleted).1;
    f.remove_seat(f.b, unseated_user);
    diesel::sql_query("UPDATE users SET deleted_at = now() WHERE uuid = $1")
        .bind::<diesel::sql_types::Uuid, _>(deleted_user)
        .execute(&mut f.superuser())
        .expect("delete");

    // A deletion leaves the seat row as it was; nothing is released either way.
    for (to, user, role) in [
        (unseated, unseated_user, None),
        (deleted, deleted_user, Some("member".to_string())),
    ] {
        let raw = f.confirmation_token(to);
        let (status, body) = f.invitation("confirm", &raw, None).await;
        assert_eq!(status, 400, "{to}: {body}");
        let (status, body) = f
            .invitation("accept", &raw, Some("correct horse battery"))
            .await;
        assert_eq!(status, 400, "{to}: {body}");
        assert_eq!(f.states_for(to), [Some("pending".into())], "{to}");
        assert_eq!(f.role_in_b(user), role, "{to}");
        assert!(f.local_password(user).is_none(), "{to}");
        assert!(!f.spent(&raw), "{to}");
    }
}
