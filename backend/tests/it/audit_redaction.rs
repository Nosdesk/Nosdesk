//! W4 guard: the audit_log_trigger() column-exclusion (D2 PII + D3
//! credentials) must keep redacted values out of the audit diff while
//! still recording *that* the column changed.
//!
//! Exercised against `users`, whose trigger is attached with
//! `audit_log_trigger('uuid', 'name', 'mfa_secret', 'mfa_backup_codes')`,
//! and the person store's other audited tables. The trigger also leaves out
//! every column the data class registry classes `identity`, so pronouns,
//! phones, addresses and profile fields are recorded as changed, never
//! valued. If someone re-attaches a trigger without the exclusion list, or
//! regresses the function, these assertions fail.

use crate::common::{insert_user, TestDb};
use diesel::prelude::*;
use diesel::sql_types::{Array, Nullable, Text};

use backend::schema::users;

#[derive(QueryableByName)]
struct AuditRow {
    #[diesel(sql_type = Nullable<diesel::sql_types::Jsonb>)]
    before_jsonb: Option<serde_json::Value>,
    #[diesel(sql_type = Nullable<diesel::sql_types::Jsonb>)]
    after_jsonb: Option<serde_json::Value>,
    #[diesel(sql_type = Nullable<Array<Nullable<Text>>>)]
    changed_cols: Option<Vec<Option<String>>>,
}

fn latest_audit_row(conn: &mut PgConnection, pk: &str, op: &str) -> AuditRow {
    diesel::sql_query(
        "SELECT before_jsonb, after_jsonb, changed_cols FROM audit_log \
         WHERE table_name = 'users' AND pk_text = $1 AND op = $2 \
         ORDER BY occurred_at DESC LIMIT 1",
    )
    .bind::<Text, _>(pk)
    .bind::<Text, _>(op)
    .get_result(conn)
    .expect("audit row exists")
}

fn changed(cols: &Option<Vec<Option<String>>>, name: &str) -> bool {
    cols.as_ref()
        .map(|c| c.iter().flatten().any(|k| k == name))
        .unwrap_or(false)
}

#[test]
fn audit_trigger_redacts_pii_and_credentials() {
    let db = TestDb::new();
    let mut conn = db.conn();

    let user = insert_user(&mut conn, "Redaction Probe");
    let pk = user.uuid.to_string();

    // --- INSERT row ---
    let ins = latest_audit_row(&mut conn, &pk, "I");
    let after = ins.after_jsonb.expect("insert after_jsonb present");

    assert!(
        after.get("name").is_none(),
        "PII column `name` value must not land in the audit diff"
    );
    assert!(
        after.get("mfa_secret").is_none(),
        "credential column `mfa_secret` value must not land in the audit diff"
    );
    assert_eq!(
        after.get("name_changed").and_then(|v| v.as_bool()),
        Some(true),
        "name_changed boolean should be true (value was set on insert)"
    );
    assert_eq!(
        after.get("mfa_secret_changed").and_then(|v| v.as_bool()),
        Some(false),
        "mfa_secret_changed should be false (left null on insert)"
    );
    assert!(
        after.get("mfa_enabled").is_some(),
        "columns that name no one must still be captured by value"
    );
    assert!(
        after.get("platform_role").is_some(),
        "the platform role a person holds is recorded by value"
    );
    for identity in ["pronouns", "username", "avatar_url"] {
        assert!(
            after.get(identity).is_none(),
            "identity column `{identity}` (data class registry) must not land in the audit diff"
        );
        assert!(
            after.get(format!("{identity}_changed")).is_some(),
            "identity column `{identity}` is recorded as changed or not"
        );
    }

    // --- UPDATE: change the PII name and set a credential ---
    // mfa_secret is BYTEA in the framed-blob schema; the redaction
    // assertion below only cares that the value never appears in the
    // audit diff, so any non-empty byte payload (paired with a kek_id)
    // exercises the trigger. The bytes don't have to parse as a real
    // frame for this test.
    diesel::update(users::table.find(user.uuid))
        .set((
            users::name.eq("Probe Renamed"),
            users::mfa_secret.eq(Some(b"opaque-frame-bytes".to_vec())),
            users::mfa_secret_kek_id.eq(Some(1i16)),
        ))
        .execute(&mut conn)
        .expect("update user");

    let upd = latest_audit_row(&mut conn, &pk, "U");
    let after = upd.after_jsonb.expect("update after_jsonb present");
    let before = upd.before_jsonb.expect("update before_jsonb present");

    // changed_cols still NAMES the redacted columns (D2: the diff
    // records that the PII/credential column changed).
    assert!(
        changed(&upd.changed_cols, "name"),
        "changed_cols must still name the redacted `name` column"
    );
    assert!(
        changed(&upd.changed_cols, "mfa_secret"),
        "changed_cols must still name the redacted `mfa_secret` column"
    );

    // ... but neither value appears on either side of the diff.
    for side in [&before, &after] {
        assert!(side.get("name").is_none(), "name value leaked into diff");
        assert!(
            side.get("mfa_secret").is_none(),
            "mfa_secret value leaked into diff"
        );
    }

    assert_eq!(
        after.get("name_changed").and_then(|v| v.as_bool()),
        Some(true),
        "name_changed should report the rename"
    );
    assert_eq!(
        after.get("mfa_secret_changed").and_then(|v| v.as_bool()),
        Some(true),
        "mfa_secret_changed should report the credential being set"
    );
}

#[derive(QueryableByName)]
struct TriggerCount {
    #[diesel(sql_type = diesel::sql_types::BigInt)]
    n: i64,
}

/// Regression guard for the W4 login break: platform auth / identity
/// tables must NOT carry the audit_log trigger. They have no
/// workspace_id and are written outside any workspace context (login,
/// token issuance, password reset, OAuth, onboarding); audit_log's
/// workspace_id is NOT NULL, so an audit trigger on them defaults it to
/// NULL and 500s the operation (W4 attached these and broke every
/// login — migration 2026-05-26-140000 dropped them). Their
/// security-relevant events live in tier-2 security_events instead.
#[test]
fn auth_and_identity_tables_have_no_audit_trigger() {
    let db = TestDb::new();
    let mut conn = db.conn();

    const PLATFORM_TABLES: &[&str] = &[
        "active_sessions",
        "api_tokens",
        "refresh_tokens",
        "reset_tokens",
        "passkey_credentials",
        "user_emails",
        "user_auth_identities",
    ];

    for table in PLATFORM_TABLES {
        let row: TriggerCount = diesel::sql_query(
            "SELECT count(*) AS n FROM pg_trigger t \
             JOIN pg_class c ON c.oid = t.tgrelid \
             JOIN pg_proc p ON p.oid = t.tgfoid \
             WHERE p.proname = 'audit_log_trigger' \
               AND NOT t.tgisinternal AND c.relname = $1",
        )
        .bind::<Text, _>(*table)
        .get_result(&mut conn)
        .expect("trigger count query");
        assert_eq!(
            row.n, 0,
            "{table} must not have an audit_log trigger (it has no workspace_id \
             and is written outside workspace context; that 500s login/auth)"
        );
    }
}

#[derive(QueryableByName)]
struct Leaked {
    #[diesel(sql_type = Text)]
    snapshot: String,
}

/// Every write to the person store's audited tables records which identity
/// columns changed and no value of one: the trigger reads the data class
/// registry, so no table needs its own list.
#[test]
fn identity_columns_are_recorded_as_changed_never_valued() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let user = insert_user(&mut conn, "Audit Probe");
    let p = user.uuid.to_string();

    for statement in [
        "INSERT INTO user_phone_numbers (user_uuid, phone, phone_type, label) \
         VALUES ($1::uuid, 'auditprobe_phone', 'mobile', 'auditprobe_label')",
        "INSERT INTO user_addresses (user_uuid, address_type, street, city, postal_code) \
         VALUES ($1::uuid, 'home', 'auditprobe_street', 'auditprobe_city', 'auditprobe_postcode')",
        "INSERT INTO user_profiles (user_uuid, job_title, department, custom_fields) \
         VALUES ($1::uuid, 'auditprobe_title', 'auditprobe_dept', '{\"badge\": \"auditprobe_badge\"}')",
        "UPDATE user_phone_numbers SET phone = 'auditprobe_phone2' WHERE user_uuid = $1::uuid",
        "UPDATE user_addresses SET street = 'auditprobe_street2' WHERE user_uuid = $1::uuid",
        "UPDATE user_profiles SET job_title = 'auditprobe_title2' WHERE user_uuid = $1::uuid",
        "UPDATE users SET pronouns = 'auditprobe_pronouns', username = 'auditprobe_uname' \
         WHERE uuid = $1::uuid",
        "DELETE FROM user_phone_numbers WHERE user_uuid = $1::uuid",
        "DELETE FROM user_addresses WHERE user_uuid = $1::uuid",
        "DELETE FROM user_profiles WHERE user_uuid = $1::uuid",
    ] {
        diesel::sql_query(statement)
            .bind::<Text, _>(&p)
            .execute(&mut conn)
            .unwrap_or_else(|e| panic!("{statement}: {e}"));
    }

    let leaked: Vec<Leaked> = diesel::sql_query(
        "SELECT concat_ws(' ', table_name, op, before_jsonb::text, after_jsonb::text) AS snapshot \
         FROM audit_log \
         WHERE (before_jsonb::text LIKE '%auditprobe%' OR after_jsonb::text LIKE '%auditprobe%')",
    )
    .load(&mut conn)
    .expect("audit rows");
    assert!(
        leaked.is_empty(),
        "identity values in the audit trail: {:#?}",
        leaked.iter().map(|l| &l.snapshot).collect::<Vec<_>>()
    );

    let flagged: i64 = diesel::sql_query(
        "SELECT count(*) AS n FROM audit_log \
         WHERE table_name = 'user_phone_numbers' AND op = 'U' \
           AND (after_jsonb ->> 'phone_changed')::boolean \
           AND changed_cols @> ARRAY['phone']",
    )
    .get_result::<TriggerCount>(&mut conn)
    .expect("flag count")
    .n;
    assert!(
        flagged >= 1,
        "the phone change is recorded, without its value"
    );

    // What kind of record it is stays by value: record-keeping history, not
    // identity.
    let kept: i64 = diesel::sql_query(
        "SELECT count(*) AS n FROM audit_log \
         WHERE (table_name = 'user_phone_numbers' AND op = 'I' \
                AND after_jsonb ->> 'phone_type' = 'mobile') \
            OR (table_name = 'user_addresses' AND op = 'I' \
                AND after_jsonb ->> 'address_type' = 'home')",
    )
    .get_result::<TriggerCount>(&mut conn)
    .expect("kept count")
    .n;
    assert_eq!(kept, 2, "phone_type and address_type keep their values");
}
