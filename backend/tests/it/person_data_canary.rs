//! The canary sweep: after an erasure, a person's identity is nowhere.
//!
//! One person is seeded with a unique canary string in every identity column
//! the data class registry lists that a value can be written to, and reaches
//! every path that copies identity today: their tickets and inbound mail,
//! replies quoting them, mail sent to them, staff notifications, searches for
//! them, the audit trail and sync history, the search index and their files.
//! The sweep runs twice: for an account, soft deleted and then purged as the
//! scheduled job purges one (`purge_user`), and for a contact of the
//! workspace, erased in place by the engine (`repository::person_erasure`)
//! as a workspace admin's Erase does. After each, every string column of
//! every classified table, the search index and the storage listing are
//! swept for the canaries.
//!
//! What the sweep finds today is listed in [`KNOWN_LEAKS`], each with the
//! audit finding it belongs to and the paths it happens on. A leak not listed fails the test, and so does
//! a listed one that no longer happens: the slice that closes it deletes its
//! entry. A new table or column that stores identity fails here once the seed
//! reaches it, until it is classified and erased.

#![allow(clippy::expect_used)]

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use diesel::prelude::*;
use diesel::sql_types::Text;
use uuid::Uuid;

use backend::models::{NewComment, NewTicket, UserUpdate};
use backend::repository::comments::{create_comment_with_annotation, CommentCreationAnnotation};
use backend::repository::tickets::{create_ticket_with_annotation, TicketCreationAnnotation};
use backend::services::search::{SearchQuery, SearchService};
use backend::sync::actor::ActorContext;
use backend::sync::session::{pin_workspace, with_actor_bypass_context, with_actor_context};

use crate::common::{self, TestPooledConn};

const REF: &str = "test:person_data_canary";

/// The identity values the person store holds and the audit trigger
/// snapshots on every write to them.
const AUDITED: &[&str] = &[
    "addr_postcode",
    "user_addresses_city",
    "user_addresses_country",
    "user_addresses_label",
    "user_addresses_region",
    "user_addresses_street",
    "user_phone_numbers_label",
    "user_phone_numbers_phone",
    "user_profiles_avatar_url",
    "user_profiles_custom_fields",
    "user_profiles_department",
    "user_profiles_display_name",
    "user_profiles_job_title",
    "user_profiles_organization",
    "users_avatar_thumb",
    "users_avatar_url",
    "users_banner_url",
    "users_pronouns",
    "users_uname",
];

/// Leaks today's erasure leaves: where (`table.column`, `search.<kind>` or
/// `storage.<prefix>`), which canaries, and the audit finding that covers
/// them. The slice that closes one deletes its line, or the canaries it no
/// longer leaks.
const KNOWN_LEAKS: &[(&str, &[&str], &str, Paths)] = &[
    // History keeps identity values (F2): `user.*` payloads carry the name,
    // address, pronouns and avatar, and `comment.created`/`ticket.created`
    // carry `created_via.from_email`/`from_name`.
    (
        "sync_actions.data",
        &[
            "users_name",
            "user_emails_email",
            "users_pronouns",
            "users_avatar_url",
            "users_avatar_thumb",
        ],
        "F2",
        Both,
    ),
    // The audit trigger snapshots profiles, phones, addresses and the user
    // row but its name, and the purge's own deletes add more (F2).
    ("audit_log.before_jsonb", AUDITED, "F2", Both),
    ("audit_log.after_jsonb", AUDITED, "F2", Both),
    // What the person wrote, and replies quoting it, are content: the
    // redaction review reaches them, not the erasure (F2, content).
    ("sync_actions.data", &["sig_name", "sig_phone"], "F2", Both),
    ("comments.content", &["sig_name", "sig_phone"], "F2", Both),
    (
        "comments.quoted_content",
        &["sig_name", "sig_phone"],
        "F2",
        Both,
    ),
    // Every To and Cc, as strings (F7).
    (
        "comments.channel_metadata",
        &["user_emails_email"],
        "F7",
        Both,
    ),
    // Mail, notification and search copies are never pruned or purged (F10).
    (
        "outbound_emails.recipient",
        &["user_emails_email"],
        "F10",
        Both,
    ),
    (
        "outbound_emails.headers_json",
        &["user_emails_email"],
        "F10",
        Both,
    ),
    (
        "outbound_emails.bounce_recipient",
        &["user_emails_email"],
        "F10",
        Both,
    ),
    (
        "outbound_emails.bounce_diagnostic",
        &["user_emails_email"],
        "F10",
        Both,
    ),
    ("outbound_emails.body_text", &["users_name"], "F10", Both),
    (
        "channel_messages.from_address",
        &["user_emails_email"],
        "F10",
        Both,
    ),
    (
        "channel_messages.raw_metadata",
        &["user_emails_email", "users_name"],
        "F10",
        Both,
    ),
    (
        "inbound_dead_letters.from_address",
        &["user_emails_email"],
        "F10",
        Both,
    ),
    (
        "inbound_dead_letters.envelope_recipient",
        &["user_emails_email"],
        "F10",
        Both,
    ),
    (
        "email_suppressions.email",
        &["user_emails_email"],
        "F10",
        Both,
    ),
    (
        "email_suppressions.bounce_diagnostic",
        &["user_emails_email"],
        "F10",
        Both,
    ),
    ("notifications.title", &["users_name"], "F10", Both),
    ("notifications.body", &["users_name"], "F10", Both),
    (
        "notification_deliveries.payload",
        &["users_name"],
        "F10",
        Both,
    ),
    ("search_query_log.query_raw", &["users_name"], "F10", Both),
    ("search_query_log.query_norm", &["users_name"], "F10", Both),
    // A cached 2xx response that names the person, kept 24 hours by the
    // idempotency prune (F30).
    (
        "idempotency_keys.response_body",
        &["user_emails_email", "users_name"],
        "F30",
        Both,
    ),
    // Search keeps comment documents of purged comments (F19).
    ("search.comment", &["document"], "F19", Account),
    // An erased contact's comments stay, and what they wrote names them
    // (F2, content).
    ("search.comment", &["document"], "F2", Contact),
    // Raw mail outside any purged prefix (F3; mail is slice 4).
    ("storage.email_raw", &["file"], "F3", Both),
];

/// Which erasure a leak happens after.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Paths {
    Both,
    /// An account, soft deleted and purged.
    Account,
    /// A contact, erased in place by the engine.
    Contact,
}
use Paths::{Account, Both, Contact};

impl Paths {
    fn includes(self, path: Paths) -> bool {
        self == Both || self == path
    }
}

/// Identity columns a contact can't hold a value in (the contact guards
/// refuse the row), so the contact's seed leaves them empty.
const NOT_SEEDED_FOR_A_CONTACT: &[&str] = &[
    "user_emails.email",
    "user_emails.email_key",
    "passkey_credentials.credential_id",
    "passkey_credentials.name",
    "passkey_credentials.credential",
    "user_auth_identities.password_hash",
];

/// Identity columns the seed writes no canary to, and why. Every other
/// identity column the registry lists must hold a canary before the erasure,
/// so the sweep can't pass for want of one.
const NOT_SEEDED: &[(&str, &str)] = &[
    (
        "absorb_pending.email_key",
        "written only by absorb, not built",
    ),
    (
        "address_claim_log.email_key",
        "written by an address claim, not this seed",
    ),
    (
        "address_migration_review.email",
        "written by migrations only",
    ),
    (
        "address_migration_review.email_key",
        "written by migrations only",
    ),
    (
        "address_migration_review.row_data",
        "written by migrations only",
    ),
    ("notification_preferences.channel", "a fixed vocabulary"),
    ("notification_preferences.frequency", "a fixed vocabulary"),
    ("passkey_credentials.transports", "a fixed vocabulary"),
    ("person_addresses.holder", "a fixed vocabulary"),
    ("person_addresses.kind", "a fixed vocabulary"),
    ("person_addresses.trust", "a fixed vocabulary"),
    ("person_addresses.source", "a fixed vocabulary"),
    ("user_addresses.address_type", "a fixed vocabulary"),
    ("user_addresses.source", "a fixed vocabulary"),
    ("user_auth_identities.provider_type", "a fixed vocabulary"),
    ("user_emails.email_type", "a fixed vocabulary"),
    ("user_emails.source", "a fixed vocabulary"),
    ("user_emails.standing", "a fixed vocabulary"),
    ("user_phone_numbers.phone_type", "a fixed vocabulary"),
    ("user_phone_numbers.source", "a fixed vocabulary"),
    ("user_preferences.theme", "a fixed vocabulary"),
    ("user_preferences.locale", "a fixed vocabulary"),
    ("user_preferences.timezone", "a fixed vocabulary"),
    (
        "user_preferences.dashboard_layout",
        "a layout, names no one",
    ),
    ("users.feature_flag_overrides", "flags, name no one"),
    ("users.platform_role", "a fixed vocabulary"),
    ("users.claim_reason", "a fixed vocabulary"),
    (
        "erasure_ledger.address_hashes",
        "keyed hashes the engine writes, never a canary",
    ),
    ("workspace_members.role", "a fixed vocabulary"),
];

/// The canaries of one run: `cnry_<label>_<run>`, lowercase so a normalised
/// copy (an `email_key`, a search term) still matches, and unique to the run
/// so shared storage and the search index can't confuse two tests.
struct Canaries {
    run: String,
}

impl Canaries {
    fn new() -> Self {
        Self {
            run: Uuid::new_v4().simple().to_string()[..10].to_string(),
        }
    }
    fn of(&self, label: &str) -> String {
        format!("cnry_{label}_{}", self.run)
    }
    fn email(&self, label: &str) -> String {
        format!("{}@example.test", self.of(label))
    }
}

fn sql(conn: &mut TestPooledConn, statement: &str, binds: &[&str]) {
    let mut q = diesel::sql_query(statement).into_boxed();
    for b in binds {
        q = q.bind::<Text, _>(b.to_string());
    }
    q.execute(conn)
        .unwrap_or_else(|e| panic!("{statement}: {e}"));
}

#[derive(QueryableByName)]
struct ColumnRow {
    #[diesel(sql_type = Text)]
    table_name: String,
    #[diesel(sql_type = Text)]
    column_name: String,
    #[diesel(sql_type = Text)]
    class: String,
    #[diesel(sql_type = Text)]
    expr: String,
}

#[derive(QueryableByName)]
struct Label {
    #[diesel(sql_type = Text)]
    label: String,
}

/// Every string column of every classified table, with an expression that
/// reads it as text (bytea by its bytes).
fn string_columns(conn: &mut TestPooledConn) -> Vec<ColumnRow> {
    diesel::sql_query(
        "SELECT d.table_name, d.column_name, d.class, \
                CASE WHEN a.atttypid = 'bytea'::regtype \
                     THEN format('encode(t.%I, ''escape'')', d.column_name) \
                     ELSE format('t.%I::text', d.column_name) END AS expr \
         FROM public.data_class_columns() d \
         JOIN pg_attribute a \
           ON a.attrelid = ('public.' || quote_ident(d.table_name))::regclass \
          AND a.attname = d.column_name \
         JOIN pg_type t ON t.oid = a.atttypid \
         WHERE a.atttypid IN ('text'::regtype, 'varchar'::regtype, 'bpchar'::regtype, \
                              'text[]'::regtype, 'varchar[]'::regtype, 'json'::regtype, \
                              'jsonb'::regtype, 'bytea'::regtype) \
         ORDER BY 1, 2",
    )
    .load(conn)
    .expect("string columns")
}

/// `table.column` -> the canary labels it holds.
fn sweep(conn: &mut TestPooledConn, canaries: &Canaries) -> BTreeMap<String, BTreeSet<String>> {
    let columns = string_columns(conn);
    let pattern = format!("cnry_([a-z0-9_]+?)_{}", canaries.run);
    let like = format!("%{}%", canaries.run);
    // As the test's login, which reads every table: the elevated app role
    // is not granted the instance's own.
    conn.transaction(|c| {
        let mut hits = BTreeMap::new();
        for col in &columns {
            let labels: Vec<Label> = diesel::sql_query(format!(
                "SELECT DISTINCT m[1] AS label FROM public.{table} t, \
                 regexp_matches({expr}, $1, 'g') AS m WHERE {expr} LIKE $2",
                table = quote_ident(&col.table_name),
                expr = col.expr,
            ))
            .bind::<Text, _>(&pattern)
            .bind::<Text, _>(&like)
            .load(c)?;
            if !labels.is_empty() {
                hits.insert(
                    format!("{}.{}", col.table_name, col.column_name),
                    labels.into_iter().map(|l| l.label).collect(),
                );
            }
        }
        Ok::<_, diesel::result::Error>(hits)
    })
    .expect("sweep")
}

fn quote_ident(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// The search document kinds that still answer to the run's canaries.
fn search_hits(search: &SearchService, workspace_id: i32, canaries: &Canaries) -> BTreeSet<String> {
    search.commit().expect("commit the index");
    search.reload().expect("reload the index");
    let query = SearchQuery {
        q: canaries.run.clone(),
        limit: 100,
        types: None,
        sort: None,
        author: None,
    };
    search
        .search(&query, true, workspace_id as i64)
        .expect("search")
        .results
        .into_iter()
        .map(|r| format!("search.{}", r.entity_type))
        .collect()
}

#[actix_rt::test]
async fn a_purged_account_leaves_only_the_known_leaks() {
    canary(Account).await;
}

#[actix_rt::test]
async fn an_erased_contact_leaves_only_the_known_leaks() {
    canary(Contact).await;
}

async fn canary(path: Paths) {
    let db = common::TestDb::new();
    let pool = db.pool_with_size(2);
    let storage = common::test_storage();
    let mut conn = pool.get().expect("conn");
    let seeded = common::seed_two_workspaces(&mut conn);
    let ws = seeded.a.workspace_id;
    let staff = seeded.a.admin_uuid;
    let c = Canaries::new();
    let name = c.of("users_name");
    let email = c.email("user_emails_email");
    let phone = c.of("user_phone_numbers_phone");

    // The person: an account seated as a requester in A, or a contact of A,
    // with everything the person store can hold.
    let person = if path == Account {
        let person = common::insert_plain_user(&mut conn, "Canary Person");
        common::seat(&mut conn, ws, person, "member");
        person
    } else {
        common::insert_contact(&mut conn, ws, "Canary Person", Some(&email))
    };
    let actor = ActorContext::system(REF);
    with_actor_bypass_context(&mut conn, &actor, |conn| {
        pin_workspace(conn, ws)?;
        backend::repository::users::update_user(
            &person,
            UserUpdate {
                name: Some(name.clone()),
                pronouns: Some(c.of("users_pronouns")),
                avatar_url: Some(format!(
                    "/uploads/users/{person}/avatar.webp?{}",
                    c.of("users_avatar_url")
                )),
                banner_url: Some(c.of("users_banner_url")),
                avatar_thumb: Some(c.of("users_avatar_thumb")),
                microsoft_uuid: None,
                updated_at: None,
            },
            conn,
            None,
        )?;
        Ok::<_, diesel::result::Error>(())
    })
    .expect("name the person");

    let p = person.to_string();
    let w = ws.to_string();
    let kind = if path == Account {
        "account"
    } else {
        "contact"
    };
    let s = staff.to_string();
    let seeds: Vec<(&str, Vec<String>)> = vec![
        (
            "UPDATE users SET username = $1, mfa_secret = convert_to($2, 'UTF8'), mfa_secret_kek_id = 1 WHERE uuid = $3::uuid",
            vec![c.of("users_uname"), c.of("users_mfa_secret"), p.clone()],
        ),
        // A contact's address is its workspace's, made with it above.
        (
            "INSERT INTO user_emails (user_uuid, email, is_primary) \
             SELECT $1::uuid, $2, true WHERE $3 = 'account'",
            vec![p.clone(), email.clone(), kind.to_string()],
        ),
        // A contact signs in only through its workspace's providers, with
        // no password.
        (
            "INSERT INTO user_auth_identities (user_uuid, provider_type, external_id, email, metadata, \
                                               password_hash, workspace_id) \
             VALUES ($1::uuid, 'oidc', $2, $3, jsonb_build_object('name', $4::text), \
                     CASE WHEN $6 = 'account' THEN $5 END, \
                     CASE WHEN $6 = 'contact' THEN $7::int END)",
            vec![
                p.clone(),
                c.of("user_auth_identities_external_id"),
                c.email("user_auth_identities_email"),
                c.of("user_auth_identities_metadata"),
                c.of("user_auth_identities_password_hash"),
                kind.to_string(),
                w.clone(),
            ],
        ),
        (
            "INSERT INTO user_profiles (user_uuid, workspace_id, job_title, organization, department, \
                                        custom_fields, display_name, avatar_url) \
             VALUES ($1::uuid, $2::int, $3, $4, $5, jsonb_build_object('badge', $6::text), $7, $8)",
            vec![
                p.clone(),
                w.clone(),
                c.of("user_profiles_job_title"),
                c.of("user_profiles_organization"),
                c.of("user_profiles_department"),
                c.of("user_profiles_custom_fields"),
                c.of("user_profiles_display_name"),
                c.of("user_profiles_avatar_url"),
            ],
        ),
        (
            "INSERT INTO user_phone_numbers (user_uuid, phone, phone_type, label) VALUES ($1::uuid, $2, 'mobile', $3)",
            vec![p.clone(), phone.clone(), c.of("user_phone_numbers_label")],
        ),
        (
            "INSERT INTO user_addresses (user_uuid, address_type, street, city, region, postal_code, country, label) \
             VALUES ($1::uuid, 'home', $2, $3, $4, $5, $6, $7)",
            vec![
                p.clone(),
                c.of("user_addresses_street"),
                c.of("user_addresses_city"),
                c.of("user_addresses_region"),
                c.of("addr_postcode"),
                c.of("user_addresses_country"),
                c.of("user_addresses_label"),
            ],
        ),
        (
            "INSERT INTO user_preferences (user_uuid, signature) VALUES ($1::uuid, $2) \
             ON CONFLICT (user_uuid) DO UPDATE SET signature = EXCLUDED.signature",
            vec![p.clone(), c.of("user_preferences_signature")],
        ),
        (
            "INSERT INTO passkey_credentials (user_uuid, credential_id, name, credential) \
             SELECT $1::uuid, $2, $3, jsonb_build_object('key', $4::text) WHERE $5 = 'account'",
            vec![
                p.clone(),
                c.of("passkey_credentials_credential_id"),
                c.of("passkey_credentials_name"),
                c.of("passkey_credentials_credential"),
                kind.to_string(),
            ],
        ),
        (
            "INSERT INTO user_recovery_codes (user_uuid, code_hash) VALUES ($1::uuid, $2)",
            vec![p.clone(), c.of("user_recovery_codes_code_hash")],
        ),
        // Trace: a session, a reset link, a security event.
        (
            "INSERT INTO active_sessions (user_uuid, session_id, expires_at, proven_by, workspace_id, \
                                          oidc_id_token, user_agent, device_name, location) \
             VALUES ($1::uuid, gen_random_uuid(), now() + interval '1 day', 'account', $2::int, $3, $4, $5, $6)",
            vec![
                p.clone(),
                w.clone(),
                c.of("active_sessions_oidc_id_token"),
                c.of("active_sessions_user_agent"),
                c.of("active_sessions_device_name"),
                c.of("active_sessions_location"),
            ],
        ),
        (
            "INSERT INTO reset_tokens (token_hash, user_uuid, token_type, expires_at, metadata, user_agent) \
             VALUES ($1, $2::uuid, 'password_reset', now() + interval '1 hour', \
                     jsonb_build_object('email', $3::text), $4)",
            vec![
                c.of("reset_tokens_token_hash"),
                p.clone(),
                c.email("reset_tokens_metadata"),
                c.of("reset_tokens_user_agent"),
            ],
        ),
        (
            "INSERT INTO security_events (user_uuid, event_type, user_agent, details) \
             VALUES ($1::uuid, 'login_failed', $2, jsonb_build_object('email', $3::text))",
            vec![p.clone(), c.of("security_events_user_agent"), email.clone()],
        ),
        // An admin made the person through the API with an idempotency key.
        (
            "INSERT INTO idempotency_keys (key, response_body, response_status) \
             VALUES ($1, jsonb_build_object('name', $2::text, 'email', $3::text), 201)",
            vec![Uuid::new_v4().to_string(), name.clone(), email.clone()],
        ),
        // Staff searched for them.
        (
            "INSERT INTO search_query_log (workspace_id, user_uuid, query_raw, query_norm, result_count) \
             VALUES ($1::int, $2::uuid, $3, lower($3), 1)",
            vec![w.clone(), s.clone(), name.clone()],
        ),
    ];
    with_actor_bypass_context(&mut conn, &actor, |conn| {
        pin_workspace(conn, ws)?;
        for (statement, binds) in &seeds {
            let refs: Vec<&str> = binds.iter().map(String::as_str).collect();
            sql(conn, statement, &refs);
        }
        Ok::<_, diesel::result::Error>(())
    })
    .expect("seed the person store");

    // Their ticket, by mail, and a staff reply that quotes them.
    let raw_key = format!("ws/{ws}/email_raw/{}.eml", c.run);
    storage
        .put_file(
            format!("From: {name} <{email}>\r\nSubject: Printer\r\n\r\nRegards, {name}\r\n")
                .as_bytes(),
            &raw_key,
            "message/rfc822",
        )
        .await
        .expect("store the raw mail");
    // Their photos: under their own prefix, and one from before photos had
    // a prefix per person.
    let avatar_key = format!("users/{person}/avatar.webp");
    let legacy_avatar_key = format!("users/avatars/{person}_avatar.webp");
    for key in [&avatar_key, &legacy_avatar_key] {
        storage
            .put_file(b"webp", key, "image/webp")
            .await
            .expect("store the avatar");
    }
    // What they typed: a signature naming them, in their own words.
    let signature = format!("Regards, {}, {}", c.of("sig_name"), c.of("sig_phone"));
    let ticket_id = with_actor_bypass_context(&mut conn, &actor, |conn| {
        pin_workspace(conn, ws)?;
        let state = backend::repository::workflow_states::default_state(conn)?;
        let ticket = create_ticket_with_annotation(
            conn,
            NewTicket {
                title: "Printer jammed".to_string(),
                workflow_state_id: state.id,
                requester_uuid: Some(person),
                ..Default::default()
            },
            TicketCreationAnnotation {
                source: Some("channel:email_imap".to_string()),
                from_email: Some(email.clone()),
                from_name: Some(name.clone()),
                subject: Some("Printer jammed".to_string()),
            },
            None,
        )?;
        let recipients = serde_json::json!({ "recipients": { "to": [email.clone()] } });
        create_comment_with_annotation(
            conn,
            NewComment {
                content: format!("The printer is jammed.\n\n{signature}"),
                ticket_id: ticket.id,
                user_uuid: person,
                channel_metadata: Some(recipients.clone()),
                raw_source_uri: Some(raw_key.clone()),
                ..Default::default()
            },
            CommentCreationAnnotation {
                source: Some("channel:email_imap".to_string()),
                from_email: Some(email.clone()),
                from_name: Some(name.clone()),
                imported: false,
            },
            None,
        )?;
        create_comment_with_annotation(
            conn,
            NewComment {
                content: format!("Sorted.\n\n> {signature}"),
                new_content: Some("Sorted.".to_string()),
                quoted_content: Some(format!("> {signature}")),
                ticket_id: ticket.id,
                user_uuid: staff,
                channel_metadata: Some(recipients),
                ..Default::default()
            },
            CommentCreationAnnotation::default(),
            None,
        )?;
        Ok::<_, diesel::result::Error>(ticket.id)
    })
    .expect("the person's ticket");

    // Mail copies, a notification to staff, saved import answers.
    let t = ticket_id.to_string();
    let copies: Vec<(&str, Vec<String>)> = vec![
        (
            "INSERT INTO channels (provider, name, config) VALUES ('email_imap', 'Support', '{}'::jsonb)",
            vec![],
        ),
        (
            "INSERT INTO channel_messages (channel_id, external_id, direction, from_address, raw_metadata, ticket_id) \
             SELECT max(id), $1, 'inbound', $2, jsonb_build_object('from', $3::text), $4::int FROM channels",
            vec![Uuid::new_v4().to_string(), email.clone(), format!("{name} <{email}>"), t.clone()],
        ),
        (
            "INSERT INTO outbound_emails (recipient, subject, body_text, message_id, headers_json, \
                                          bounce_recipient, bounce_diagnostic, ticket_id) \
             VALUES ($1, 'Re: Printer jammed', $2, $3, jsonb_build_object('To', $1::text), $1, $4, $5::int)",
            vec![
                email.clone(),
                format!("Hi {name}, sorted."),
                Uuid::new_v4().to_string(),
                format!("550 {email} unknown"),
                t.clone(),
            ],
        ),
        (
            "INSERT INTO inbound_dead_letters (envelope_recipient, from_address, subject, s3_key, reason) \
             VALUES ($1, $1, 'Printer', $2, 'no_route')",
            vec![email.clone(), Uuid::new_v4().to_string()],
        ),
        (
            "INSERT INTO email_suppressions (email, reason, bounce_diagnostic, workspace_id) \
             VALUES ($1, 'bounce', $2, $3::int)",
            vec![email.clone(), format!("550 {email} unknown"), w.clone()],
        ),
        (
            "INSERT INTO notifications (user_uuid, notification_type_id, entity_type, entity_id, title, body) \
             SELECT $1::uuid, min(id), 'ticket', $2::int, $3, $4 FROM notification_types",
            vec![s.clone(), t.clone(), format!("{name} replied"), format!("{name}: The printer is jammed.")],
        ),
        (
            "INSERT INTO notification_deliveries (notification_id, channel, payload, workspace_id) \
             SELECT max(id), 'email', jsonb_build_object('title', $1::text), $2::int FROM notifications",
            vec![format!("{name} replied"), w.clone()],
        ),
        (
            "INSERT INTO import_value_answers (job_type, field, normalized_value, answer, source_text) \
             VALUES ('tickets', 'requester', $1, jsonb_build_object('target', $2::text), $1), \
                    ('tickets', 'requester', $3, jsonb_build_object('target', $2::text), $3)",
            vec![email.clone(), p.clone(), name.clone()],
        ),
    ];
    with_actor_bypass_context(&mut conn, &actor, |conn| {
        pin_workspace(conn, ws)?;
        for (statement, binds) in &copies {
            let refs: Vec<&str> = binds.iter().map(String::as_str).collect();
            sql(conn, statement, &refs);
        }
        Ok::<_, diesel::result::Error>(())
    })
    .expect("seed the copies");

    // The search index, built from the database as at startup.
    let search_dir = tempfile::tempdir().expect("search dir");
    let search = Arc::new(SearchService::new(search_dir.path(), &pool).expect("search"));

    // Every identity column the registry lists holds a canary, or says why
    // not, so the sweep below can't pass for want of one.
    let before = sweep(&mut conn, &c);
    let identity: Vec<String> = string_columns(&mut conn)
        .into_iter()
        .filter(|col| col.class == "identity")
        .map(|col| format!("{}.{}", col.table_name, col.column_name))
        .collect();
    let unseeded: Vec<&String> = identity
        .iter()
        .filter(|col| !before.contains_key(*col))
        .filter(|col| !NOT_SEEDED.iter().any(|(n, _)| n == col))
        .filter(|col| path == Account || !NOT_SEEDED_FOR_A_CONTACT.contains(&col.as_str()))
        .collect();
    assert!(
        unseeded.is_empty(),
        "identity columns the seed holds no canary in (seed them, or say why in NOT_SEEDED): \
         {unseeded:?}"
    );
    let stale_not_seeded: Vec<&str> = NOT_SEEDED
        .iter()
        .map(|(n, _)| *n)
        .filter(|n| before.contains_key(*n) || !identity.iter().any(|i| i == n))
        .collect();
    assert!(
        stale_not_seeded.is_empty(),
        "NOT_SEEDED entries that are seeded, or aren't identity columns: {stale_not_seeded:?}"
    );
    assert!(
        search_hits(&search, ws, &c).contains("search.user"),
        "the person is in the search index before the erasure"
    );

    if path == Account {
        // An account: soft delete, then the purge as the scheduled job runs
        // it (elevated, pinned to the home workspace), then what its search
        // observer queues, then the person's files.
        with_actor_bypass_context(&mut conn, &actor, |conn| {
            pin_workspace(conn, ws)?;
            backend::repository::users::soft_delete_user(&person, conn)
        })
        .expect("soft delete");
        with_actor_bypass_context(
            &mut conn,
            &ActorContext::system("scheduler:user_purge"),
            |conn| {
                pin_workspace(conn, ws)?;
                backend::repository::users::purge_user(&person, conn, None)
            },
        )
        .expect("purge");
        search
            .delete_user(&p)
            .expect("drop the person's search documents");
        backend::services::person_erasure::delete_person_files(storage.as_ref(), person, &[]).await;
    } else {
        // A contact: erased in place by a workspace admin, as the Erase
        // action runs it (pinned, under RLS), then the engine's own finish
        // for files and search.
        let erased = with_actor_context(
            &mut conn,
            &ActorContext::user_at_workspace(staff, ws),
            |conn| {
                backend::repository::person_erasure::erase_in_place(
                    conn,
                    ws,
                    person,
                    Some(staff),
                    backend::repository::person_erasure::Basis::WorkspaceAction,
                )
            },
        )
        .expect("erase")
        .expect("the contact can be erased");
        backend::services::person_erasure::finish(&pool, &erased, storage.clone(), Some(&search))
            .await;
    }

    // The sweep.
    let mut leaks: BTreeMap<String, BTreeSet<String>> = sweep(&mut conn, &c);
    for kind in search_hits(&search, ws, &c) {
        leaks
            .entry(kind)
            .or_default()
            .insert("document".to_string());
    }
    for (prefix, label) in [
        ("users/avatars/", "users/avatars"),
        (&*format!("users/{person}/"), "users/{person}"),
        (&*format!("ws/{ws}/email_raw/"), "email_raw"),
    ] {
        let keys = storage.list_prefix(prefix).await.unwrap_or_default();
        if keys.iter().any(|k| k.contains(&p) || k.contains(&c.run)) {
            leaks
                .entry(format!("storage.{label}"))
                .or_default()
                .insert("file".to_string());
        }
    }

    let known: BTreeSet<(&str, &str)> = KNOWN_LEAKS
        .iter()
        .filter(|(_, _, _, paths)| paths.includes(path))
        .flat_map(|(at, labels, _, _)| labels.iter().map(move |l| (*at, *l)))
        .collect();
    let unknown: Vec<String> = leaks
        .iter()
        .flat_map(|(at, labels)| labels.iter().map(move |l| (at.as_str(), l.as_str())))
        .filter(|pair| !known.contains(pair))
        .map(|(at, l)| format!("{at}: {l}"))
        .collect();
    assert!(
        unknown.is_empty(),
        "identity outlived the erasure where no finding covers it (erase it, or list it in \
         KNOWN_LEAKS with its finding): {unknown:#?}"
    );
    let closed: Vec<String> = known
        .iter()
        .filter(|(at, l)| !leaks.get(*at).is_some_and(|found| found.contains(*l)))
        .map(|(at, l)| format!("{at}: {l}"))
        .collect();
    assert!(
        closed.is_empty(),
        "known leaks that no longer happen; delete them from KNOWN_LEAKS: {closed:?}"
    );

    let _ = storage.delete_file(&raw_key).await;
    let _ = storage.delete_file(&avatar_key).await;
    let _ = storage.delete_file(&legacy_avatar_key).await;
}
