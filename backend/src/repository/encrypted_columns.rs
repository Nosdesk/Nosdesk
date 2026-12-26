//! Every column whose values are sealed under the at-rest keyring
//! (`utils::encryption::Keyring`), and the SQL that reads and re-seals them.
//!
//! [`REGISTRY`] is the one list of encrypted columns. `secrets rewrap` walks it
//! to move every value onto the current key, and `secrets rewrap --check`
//! counts values per key version from it. A column missing here would keep an
//! old key alive forever, so the tests in `services::secrets_rewrap` fail when:
//!
//! - a `*kek_id` column in `schema.rs` is not the sidecar of an entry, or
//! - a keyring `.encrypt(` call site has no `// encrypted-column: table.column`
//!   marker naming an entry, or an entry is named by no marker.
//!
//! Each entry builds its additional data (AAD) through the same function the
//! owning module seals with, so a rewrapped value opens exactly where the old
//! one did.
//!
//! Reads and writes here span every workspace, so they run on the BYPASSRLS
//! role inside [`with_rewrap_txn`]. Writes are compare-and-swap on the old
//! ciphertext: a value the app replaced since it was read is left alone.

use diesel::prelude::*;
use diesel::sql_types::{Bytea, Int2, Int4, Nullable, Text, Uuid as SqlUuid};
use uuid::Uuid;

use crate::db::DbConnection;

/// How a column stores its sealed value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Storage {
    /// The framed blob as `BYTEA`.
    Bytea,
    /// The framed blob hex-encoded inside a JSONB string (`plugin_data.value`).
    HexJsonString,
}

/// The row values an entry's AAD is built from. Which fields are set depends
/// on the entry (see `aad_sql`).
#[derive(Debug, Clone, Default)]
pub struct AadInputs {
    pub int: Option<i32>,
    pub text: Option<String>,
    pub uuid: Option<Uuid>,
}

/// One encrypted column.
pub struct EncryptedColumn {
    /// Table holding the value. Aliased `t` in `from`.
    pub table: &'static str,
    pub column: &'static str,
    /// The `kek_id` mirror column updated alongside the value, if any.
    pub kek_id_column: Option<&'static str>,
    /// Primary key column of `table`, and its SQL type (for the cursor cast).
    pub pk: &'static str,
    pub pk_type: &'static str,
    /// `FROM` clause; `table` is aliased `t`.
    pub from: &'static str,
    /// Predicate selecting rows that hold a value.
    pub present: &'static str,
    /// Select list producing `aad_int`, `aad_text`, `aad_uuid`.
    pub aad_sql: &'static str,
    /// Builds the AAD from the selected inputs; `None` when an input is missing.
    pub aad: fn(&AadInputs) -> Option<Vec<u8>>,
    /// What the AAD binds, for operators and reviewers.
    pub aad_description: &'static str,
    pub storage: Storage,
    /// The table has the `set_updated_at` trigger, which would stamp a fresh
    /// `updated_at` on any change; the write nudges it back.
    pub updated_at_trigger: bool,
}

impl EncryptedColumn {
    pub fn name(&self) -> String {
        format!("{}.{}", self.table, self.column)
    }
}

fn aad_mfa(i: &AadInputs) -> Option<Vec<u8>> {
    Some(crate::utils::mfa::mfa_aad(i.uuid.as_ref()?))
}
fn aad_channel_credential(i: &AadInputs) -> Option<Vec<u8>> {
    Some(crate::repository::channels::channel_cred_aad(
        i.int?,
        i.text.as_deref()?,
    ))
}
fn aad_smtp_password(i: &AadInputs) -> Option<Vec<u8>> {
    Some(crate::repository::workspace_email_settings::ws_email_aad(
        i.int?,
    ))
}
fn aad_dkim_key(i: &AadInputs) -> Option<Vec<u8>> {
    Some(crate::repository::workspace_email_settings::ws_dkim_aad(
        i.int?,
    ))
}
fn aad_ldap_bind_password(i: &AadInputs) -> Option<Vec<u8>> {
    Some(crate::repository::workspace_ldap_settings::ws_ldap_aad(
        i.int?,
    ))
}
fn aad_requester_sso_secret(i: &AadInputs) -> Option<Vec<u8>> {
    Some(crate::repository::workspace_identity_providers::aad(i.int?))
}
fn aad_widget_secret(i: &AadInputs) -> Option<Vec<u8>> {
    Some(crate::repository::workspace_widget_settings::aad(i.int?))
}
fn aad_license(_: &AadInputs) -> Option<Vec<u8>> {
    Some(crate::repository::instance_settings::LICENSE_AAD.to_vec())
}
fn aad_local_signing_key(_: &AadInputs) -> Option<Vec<u8>> {
    Some(crate::services::plugins::local_key::AAD_CONTEXT.to_vec())
}
fn aad_plugin_secret(i: &AadInputs) -> Option<Vec<u8>> {
    Some(crate::handlers::plugins::plugin_secret_aad(
        i.uuid.as_ref()?,
        i.text.as_deref()?,
    ))
}

const NO_AAD_INPUTS: &str = "NULL::int4 AS aad_int, NULL::text AS aad_text, NULL::uuid AS aad_uuid";

/// Every column sealed under the keyring.
pub static REGISTRY: &[EncryptedColumn] = &[
    EncryptedColumn {
        table: "users",
        column: "mfa_secret",
        kek_id_column: Some("mfa_secret_kek_id"),
        pk: "uuid",
        pk_type: "uuid",
        from: "users t",
        present: "t.mfa_secret IS NOT NULL",
        aad_sql: "NULL::int4 AS aad_int, NULL::text AS aad_text, t.uuid AS aad_uuid",
        aad: aad_mfa,
        aad_description: "user uuid || \".nosdesk.mfa.totp.v1\"",
        storage: Storage::Bytea,
        updated_at_trigger: true,
    },
    EncryptedColumn {
        table: "channel_credentials",
        column: "encrypted_value",
        kek_id_column: Some("encrypted_kek_id"),
        pk: "id",
        pk_type: "int4",
        from: "channel_credentials t",
        present: "t.encrypted_value IS NOT NULL",
        aad_sql: "t.channel_id AS aad_int, t.credential_type::text AS aad_text, NULL::uuid AS aad_uuid",
        aad: aad_channel_credential,
        aad_description: "channel_id (be32) || ':' || credential_type || \".nosdesk.channel.cred.v1\"",
        storage: Storage::Bytea,
        updated_at_trigger: false,
    },
    EncryptedColumn {
        table: "workspace_email_settings",
        column: "encrypted_smtp_password",
        kek_id_column: Some("encrypted_kek_id"),
        pk: "workspace_id",
        pk_type: "int4",
        from: "workspace_email_settings t",
        present: "t.encrypted_smtp_password IS NOT NULL",
        aad_sql: "t.workspace_id AS aad_int, NULL::text AS aad_text, NULL::uuid AS aad_uuid",
        aad: aad_smtp_password,
        aad_description: "workspace_id (be32) || \".nosdesk.workspace.email.v1\"",
        storage: Storage::Bytea,
        updated_at_trigger: false,
    },
    EncryptedColumn {
        table: "workspace_email_settings",
        column: "encrypted_dkim_private_key",
        kek_id_column: Some("dkim_kek_id"),
        pk: "workspace_id",
        pk_type: "int4",
        from: "workspace_email_settings t",
        present: "t.encrypted_dkim_private_key IS NOT NULL",
        aad_sql: "t.workspace_id AS aad_int, NULL::text AS aad_text, NULL::uuid AS aad_uuid",
        aad: aad_dkim_key,
        aad_description: "workspace_id (be32) || \".nosdesk.workspace.dkim.v1\"",
        storage: Storage::Bytea,
        updated_at_trigger: false,
    },
    EncryptedColumn {
        table: "workspace_ldap_settings",
        column: "encrypted_bind_password",
        kek_id_column: Some("encrypted_kek_id"),
        pk: "workspace_id",
        pk_type: "int4",
        from: "workspace_ldap_settings t",
        present: "t.encrypted_bind_password IS NOT NULL",
        aad_sql: "t.workspace_id AS aad_int, NULL::text AS aad_text, NULL::uuid AS aad_uuid",
        aad: aad_ldap_bind_password,
        aad_description: "workspace_id (be32) || \".nosdesk.workspace.ldap.v1\"",
        storage: Storage::Bytea,
        updated_at_trigger: true,
    },
    EncryptedColumn {
        table: "workspace_identity_providers",
        column: "encrypted_client_secret",
        kek_id_column: Some("encrypted_kek_id"),
        pk: "id",
        pk_type: "int4",
        from: "workspace_identity_providers t",
        present: "t.encrypted_client_secret IS NOT NULL",
        aad_sql: "t.workspace_id AS aad_int, NULL::text AS aad_text, NULL::uuid AS aad_uuid",
        aad: aad_requester_sso_secret,
        aad_description: "workspace_id (be32) || \".nosdesk.workspace.requester_sso.v1\"",
        storage: Storage::Bytea,
        updated_at_trigger: false,
    },
    EncryptedColumn {
        table: "workspace_widget_settings",
        column: "encrypted_secret",
        kek_id_column: Some("encrypted_kek_id"),
        pk: "id",
        pk_type: "int4",
        from: "workspace_widget_settings t",
        present: "t.encrypted_secret IS NOT NULL",
        aad_sql: "t.workspace_id AS aad_int, NULL::text AS aad_text, NULL::uuid AS aad_uuid",
        aad: aad_widget_secret,
        aad_description: "workspace_id (be32) || \".nosdesk.workspace.widget_secret.v1\"",
        storage: Storage::Bytea,
        updated_at_trigger: false,
    },
    EncryptedColumn {
        table: "workspace_widget_settings",
        column: "encrypted_previous_secret",
        kek_id_column: Some("previous_kek_id"),
        pk: "id",
        pk_type: "int4",
        from: "workspace_widget_settings t",
        present: "t.encrypted_previous_secret IS NOT NULL",
        aad_sql: "t.workspace_id AS aad_int, NULL::text AS aad_text, NULL::uuid AS aad_uuid",
        aad: aad_widget_secret,
        aad_description: "workspace_id (be32) || \".nosdesk.workspace.widget_secret.v1\" (same as the current secret)",
        storage: Storage::Bytea,
        updated_at_trigger: false,
    },
    EncryptedColumn {
        table: "instance_settings",
        column: "license_key_encrypted",
        kek_id_column: Some("license_key_kek_id"),
        pk: "id",
        pk_type: "bool",
        from: "instance_settings t",
        present: "t.license_key_encrypted IS NOT NULL",
        aad_sql: NO_AAD_INPUTS,
        aad: aad_license,
        aad_description: "\"instance_settings.license_key\"",
        storage: Storage::Bytea,
        updated_at_trigger: false,
    },
    EncryptedColumn {
        table: "plugin_local_signing_key",
        column: "encrypted_sk",
        kek_id_column: Some("encrypted_sk_kek_id"),
        pk: "id",
        pk_type: "int4",
        from: "plugin_local_signing_key t",
        present: "t.encrypted_sk IS NOT NULL",
        aad_sql: NO_AAD_INPUTS,
        aad: aad_local_signing_key,
        aad_description: "\"nosdesk.plugin.local_sk.v1\"",
        storage: Storage::Bytea,
        updated_at_trigger: false,
    },
    EncryptedColumn {
        table: "plugin_data",
        column: "value",
        kek_id_column: None,
        pk: "id",
        pk_type: "int4",
        from: "plugin_data t JOIN plugins p ON p.id = t.plugin_id",
        present: "t.is_secret AND jsonb_typeof(t.value) = 'string'",
        aad_sql: "NULL::int4 AS aad_int, t.key::text AS aad_text, p.uuid AS aad_uuid",
        aad: aad_plugin_secret,
        aad_description: "plugin uuid || ':' || setting key || \".nosdesk.plugin.setting.v1\" (rows with is_secret)",
        storage: Storage::HexJsonString,
        updated_at_trigger: true,
    },
];

/// One stored value as read for rewrap.
#[derive(Debug, Clone, QueryableByName)]
pub struct StoredValue {
    /// Primary key as text; cast back to `pk_type` when writing.
    #[diesel(sql_type = Text)]
    pub pk: String,
    #[diesel(sql_type = Nullable<Bytea>)]
    pub blob: Option<Vec<u8>>,
    #[diesel(sql_type = Nullable<Text>)]
    pub blob_hex: Option<String>,
    #[diesel(sql_type = Nullable<Int2>)]
    pub kek_id_sidecar: Option<i16>,
    #[diesel(sql_type = Nullable<Int4>)]
    pub aad_int: Option<i32>,
    #[diesel(sql_type = Nullable<Text>)]
    pub aad_text: Option<String>,
    #[diesel(sql_type = Nullable<SqlUuid>)]
    pub aad_uuid: Option<Uuid>,
}

impl StoredValue {
    pub fn aad_inputs(&self) -> AadInputs {
        AadInputs {
            int: self.aad_int,
            text: self.aad_text.clone(),
            uuid: self.aad_uuid,
        }
    }
}

/// A re-sealed value ready to write back.
pub enum Resealed {
    Bytea(Vec<u8>),
    Hex(String),
}

/// Up to `limit` rows of `col` holding a value, in primary-key order after
/// `after` (the last `pk` of the previous batch; `None` for the first).
// sync-audit-only: read only; the SQL is a SELECT of stored ciphertext.
pub fn scan_batch(
    conn: &mut DbConnection,
    col: &EncryptedColumn,
    after: Option<&str>,
    limit: i64,
) -> QueryResult<Vec<StoredValue>> {
    let blob_sql = match col.storage {
        Storage::Bytea => format!("t.{} AS blob, NULL::text AS blob_hex", col.column),
        Storage::HexJsonString => {
            format!(
                "NULL::bytea AS blob, t.{} #>> '{{}}' AS blob_hex",
                col.column
            )
        }
    };
    let sidecar_sql = match col.kek_id_column {
        Some(c) => format!("t.{c} AS kek_id_sidecar"),
        None => "NULL::int2 AS kek_id_sidecar".to_string(),
    };
    let sql = format!(
        "SELECT t.{pk}::text AS pk, {blob_sql}, {sidecar_sql}, {aad} \
         FROM {from} \
         WHERE {present} AND ($1::text IS NULL OR t.{pk} > CAST($1 AS {pk_type})) \
         ORDER BY t.{pk} LIMIT $2",
        pk = col.pk,
        aad = col.aad_sql,
        from = col.from,
        present = col.present,
        pk_type = col.pk_type,
    );
    diesel::sql_query(sql)
        .bind::<Nullable<Text>, _>(after)
        .bind::<diesel::sql_types::BigInt, _>(limit)
        .load(conn)
}

/// Replace `old`'s value with `new` (and set the `kek_id` sidecar to
/// `kek_id`) only if the row still holds exactly the value that was read.
/// Returns `false` when the row changed or went away in between; the newer
/// value stands.
///
/// `updated_at` is left as it was: on a table with the `set_updated_at`
/// trigger the write moves it back a microsecond, which the trigger respects,
/// and a second statement moves it forward again.
// sync-audit-only: re-seals ciphertext under the current key; the plaintext and every synced field are unchanged, and the caller suppresses the audit trigger.
pub fn compare_and_swap(
    conn: &mut DbConnection,
    col: &EncryptedColumn,
    old: &StoredValue,
    new: &Resealed,
    kek_id: i16,
) -> QueryResult<bool> {
    let nudge = if col.updated_at_trigger {
        ", updated_at = updated_at - interval '1 microsecond'"
    } else {
        ""
    };
    let sidecar = match col.kek_id_column {
        Some(c) => format!(", {c} = $4"),
        None => String::new(),
    };
    let (set_value, where_value) = match col.storage {
        Storage::Bytea => (
            format!("{} = $1", col.column),
            format!("{} = $2", col.column),
        ),
        Storage::HexJsonString => (
            format!("{} = to_jsonb($1::text)", col.column),
            format!("{} = to_jsonb($2::text)", col.column),
        ),
    };
    let sql = format!(
        "UPDATE {table} SET {set_value}{sidecar}{nudge} \
         WHERE {pk} = CAST($3 AS {pk_type}) AND {where_value}",
        table = col.table,
        pk = col.pk,
        pk_type = col.pk_type,
    );
    let query = diesel::sql_query(sql).into_boxed();
    let query = match (new, col.storage) {
        (Resealed::Bytea(b), Storage::Bytea) => query
            .bind::<Bytea, _>(b.clone())
            .bind::<Bytea, _>(old.blob.clone().unwrap_or_default()),
        (Resealed::Hex(h), Storage::HexJsonString) => query
            .bind::<Text, _>(h.clone())
            .bind::<Text, _>(old.blob_hex.clone().unwrap_or_default()),
        _ => {
            return Err(diesel::result::Error::QueryBuilderError(
                format!(
                    "{}: resealed value does not match the column storage",
                    col.name()
                )
                .into(),
            ))
        }
    };
    let query = query.bind::<Text, _>(old.pk.clone());
    let query = if col.kek_id_column.is_some() {
        query.bind::<Int2, _>(kek_id)
    } else {
        query
    };
    let changed = query.execute(conn)?;
    if changed == 0 {
        return Ok(false);
    }
    if col.updated_at_trigger {
        diesel::sql_query(format!(
            "UPDATE {table} SET updated_at = updated_at + interval '1 microsecond' \
             WHERE {pk} = CAST($1 AS {pk_type})",
            table = col.table,
            pk = col.pk,
            pk_type = col.pk_type,
        ))
        .bind::<Text, _>(&old.pk)
        .execute(conn)?;
    }
    Ok(true)
}

/// Run `f` in one transaction on the BYPASSRLS role, with the audit triggers
/// suppressed and a bounded lock wait.
///
/// Rewrap reads and writes rows of every workspace, so it can't run pinned to
/// one. The audit trigger is suppressed the way the workspace import and
/// archive loads do it (`nosdesk.in_audit_read`): a re-seal changes no
/// plaintext and no visible field, so an audit row per value would be noise,
/// and with no workspace pinned the trigger would refuse the write anyway.
// sync-audit-only: transaction setup only (role, audit suppression, lock timeout); the writes inside carry their own marker.
pub fn with_rewrap_txn<T>(
    conn: &mut DbConnection,
    f: impl FnOnce(&mut DbConnection) -> QueryResult<T>,
) -> QueryResult<T> {
    let actor = crate::sync::actor::ActorContext::system("cli:secrets_rewrap");
    // cross-tenant: re-sealing stored secrets covers every workspace's rows and the instance-wide ones.
    crate::sync::session::with_actor_bypass_context(conn, &actor, |conn| {
        diesel::sql_query("SET LOCAL nosdesk.in_audit_read = 'true'").execute(conn)?;
        diesel::sql_query("SET LOCAL lock_timeout = '5s'").execute(conn)?;
        f(conn)
    })
}
