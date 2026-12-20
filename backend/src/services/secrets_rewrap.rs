//! Re-seal stored secrets under the keyring's current key (`nosdesk-cli
//! secrets rewrap`), and count stored values per key version (`--check`).
//!
//! Once every value is under the current key, older `MFA_KEK_V{n}` variables
//! can be removed. The run is safe while the app is live: each value is
//! decrypted with the key named in its own frame, sealed again under the
//! current key with the same additional data, and written back only if the
//! row still holds the value that was read. A value the app replaced in the
//! meantime is already under the current key, so skipping it loses nothing.
//! Running again once everything is current changes nothing.
//!
//! The columns come from [`encrypted_columns::REGISTRY`].

use std::collections::BTreeMap;

use diesel::QueryResult;

use crate::db::DbConnection;
use crate::repository::encrypted_columns::{
    self, EncryptedColumn, Resealed, Storage, StoredValue, REGISTRY,
};
use crate::utils::encryption::Keyring;

/// How many passes a column gets when values change underneath a run.
const MAX_PASSES: usize = 3;

#[derive(Debug, Clone, Copy)]
pub struct Options {
    /// Rows read and written per transaction.
    pub batch: i64,
    /// Decrypt and re-seal in memory, write nothing.
    pub dry_run: bool,
}

/// What a run found and did for one column.
#[derive(Debug, Clone, Default)]
pub struct ColumnReport {
    pub name: String,
    /// Stored values seen, by the key version in their frame.
    pub by_version: BTreeMap<u16, u64>,
    /// Values whose frame couldn't be read.
    pub malformed: u64,
    /// Values re-sealed under the current key (in a dry run: that would be).
    pub rewrapped: u64,
    /// Values the app replaced while the run was reading them, after the last
    /// pass. Each one already holds a newer value.
    pub changed_concurrently: u64,
    /// Values that couldn't be re-sealed, with the row and the reason.
    pub failures: Vec<String>,
}

impl ColumnReport {
    fn new(col: &EncryptedColumn) -> Self {
        Self {
            name: col.name(),
            ..Self::default()
        }
    }

    pub fn total(&self) -> u64 {
        self.by_version.values().sum::<u64>() + self.malformed
    }

    /// Key versions in use here that `keyring` can't open.
    pub fn unloaded_versions(&self, keyring: &Keyring) -> Vec<u16> {
        let loaded = keyring.versions();
        self.by_version
            .keys()
            .copied()
            .filter(|v| !loaded.contains(v))
            .collect()
    }

    /// Values not under `current`.
    pub fn not_current(&self, current: u16) -> u64 {
        self.by_version
            .iter()
            .filter(|(v, _)| **v != current)
            .map(|(_, n)| n)
            .sum::<u64>()
            + self.malformed
    }

    /// One line: `table.column: N values (v1 3, v2 5)`.
    pub fn usage_line(&self, keyring: &Keyring) -> String {
        let loaded = keyring.versions();
        let mut parts: Vec<String> = self
            .by_version
            .iter()
            .map(|(v, n)| {
                if loaded.contains(v) {
                    format!("v{v} {n}")
                } else {
                    format!("v{v} {n} (not loaded)")
                }
            })
            .collect();
        if self.malformed > 0 {
            parts.push(format!("unreadable {}", self.malformed));
        }
        if parts.is_empty() {
            format!("{}: no values", self.name)
        } else {
            format!(
                "{}: {} values ({})",
                self.name,
                self.total(),
                parts.join(", ")
            )
        }
    }
}

/// The value as stored, in bytes, or why it can't be read.
fn stored_bytes(col: &EncryptedColumn, row: &StoredValue) -> Result<Vec<u8>, String> {
    match col.storage {
        Storage::Bytea => row.blob.clone().ok_or_else(|| "value is empty".into()),
        Storage::HexJsonString => {
            let hex_text = row.blob_hex.as_deref().ok_or("value is empty")?;
            hex::decode(hex_text).map_err(|e| format!("value is not hex: {e}"))
        }
    }
}

/// What to do with one stored value.
pub enum Plan {
    /// Already under the current key.
    Current,
    /// Re-sealed under the current key, ready to write.
    Reseal(Resealed),
}

/// Decrypt `row`'s value with the key named in its frame and seal it again
/// under `keyring`'s current key with the same additional data.
pub fn reseal(keyring: &Keyring, col: &EncryptedColumn, row: &StoredValue) -> Result<Plan, String> {
    let bytes = stored_bytes(col, row)?;
    let kek = Keyring::read_kek_id(&bytes).map_err(|e| e.to_string())?;
    if col.kek_id_column.is_some() && row.kek_id_sidecar != Some(kek as i16) {
        return Err(format!(
            "key id column ({:?}) disagrees with the value's key ({kek})",
            row.kek_id_sidecar
        ));
    }
    if kek == keyring.current_version() {
        return Ok(Plan::Current);
    }
    let aad = (col.aad)(&row.aad_inputs()).ok_or("additional-data inputs are missing")?;
    let plaintext = keyring
        .decrypt(&bytes, &aad)
        .map_err(|e| format!("decrypt failed: {e}"))?;
    let sealed = keyring
        .encrypt(&plaintext, &aad)
        .map_err(|e| format!("encrypt failed: {e}"))?;
    Ok(Plan::Reseal(match col.storage {
        Storage::Bytea => Resealed::Bytea(sealed),
        Storage::HexJsonString => Resealed::Hex(hex::encode(sealed)),
    }))
}

/// Count every registered column's values per key version.
pub fn key_usage(conn: &mut DbConnection, batch: i64) -> QueryResult<Vec<ColumnReport>> {
    REGISTRY
        .iter()
        .map(|col| {
            let mut report = ColumnReport::new(col);
            let mut cursor: Option<String> = None;
            loop {
                let rows = encrypted_columns::with_rewrap_txn(conn, |c| {
                    encrypted_columns::scan_batch(c, col, cursor.as_deref(), batch)
                })?;
                let Some(last) = rows.last() else { break };
                cursor = Some(last.pk.clone());
                for row in &rows {
                    count(&mut report, col, row);
                }
                if (rows.len() as i64) < batch {
                    break;
                }
            }
            Ok(report)
        })
        .collect()
}

fn count(report: &mut ColumnReport, col: &EncryptedColumn, row: &StoredValue) {
    match stored_bytes(col, row).and_then(|b| Keyring::read_kek_id(&b).map_err(|e| e.to_string())) {
        Ok(kek) => *report.by_version.entry(kek).or_default() += 1,
        Err(_) => report.malformed += 1,
    }
}

/// Re-seal every registered column under `keyring`'s current key. Calls
/// `progress` after each batch and once more when a column is done.
pub fn rewrap(
    conn: &mut DbConnection,
    keyring: &Keyring,
    opts: Options,
    progress: &mut dyn FnMut(&ColumnReport, bool),
) -> QueryResult<Vec<ColumnReport>> {
    let mut reports = Vec::with_capacity(REGISTRY.len());
    for col in REGISTRY {
        let report = rewrap_column(conn, keyring, col, opts, progress)?;
        progress(&report, true);
        reports.push(report);
    }
    Ok(reports)
}

/// Re-seal one column. Public so tests can drive a single entry.
pub fn rewrap_column(
    conn: &mut DbConnection,
    keyring: &Keyring,
    col: &EncryptedColumn,
    opts: Options,
    progress: &mut dyn FnMut(&ColumnReport, bool),
) -> QueryResult<ColumnReport> {
    let mut report = ColumnReport::new(col);
    let current = keyring.current_version() as i16;
    for pass in 0..MAX_PASSES {
        let first_pass = pass == 0;
        report.changed_concurrently = 0;
        let mut cursor: Option<String> = None;
        loop {
            let (rows_seen, last) = encrypted_columns::with_rewrap_txn(conn, |c| {
                let rows = encrypted_columns::scan_batch(c, col, cursor.as_deref(), opts.batch)?;
                for row in &rows {
                    if first_pass {
                        count(&mut report, col, row);
                    }
                    match reseal(keyring, col, row) {
                        Ok(Plan::Current) => {}
                        Ok(Plan::Reseal(new)) => {
                            let written = opts.dry_run
                                || encrypted_columns::compare_and_swap(c, col, row, &new, current)?;
                            if written {
                                report.rewrapped += 1;
                            } else {
                                report.changed_concurrently += 1;
                            }
                        }
                        Err(reason) => {
                            if first_pass {
                                report.failures.push(format!(
                                    "{} {}: {reason}",
                                    col.name(),
                                    row.pk
                                ));
                            }
                        }
                    }
                }
                Ok((rows.len(), rows.last().map(|r| r.pk.clone())))
            })?;
            if rows_seen > 0 {
                progress(&report, false);
            }
            match last {
                Some(pk) if (rows_seen as i64) >= opts.batch => cursor = Some(pk),
                _ => break,
            }
        }
        if opts.dry_run || report.changed_concurrently == 0 {
            break;
        }
    }
    Ok(report)
}

#[cfg(test)]
mod registry_tests {
    //! The registry has to name every column the keyring writes. These read the
    //! source: `schema.rs` for key id columns, and every `.encrypt(` call for its
    //! `// encrypted-column:` marker.

    use std::collections::{BTreeSet, HashSet};
    use std::path::PathBuf;

    use super::REGISTRY;

    fn src_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src")
    }

    /// (table, column) for every column in `schema.rs`.
    fn schema_columns() -> Vec<(String, String)> {
        let schema = std::fs::read_to_string(src_dir().join("schema.rs")).expect("read schema.rs");
        let mut table: Option<String> = None;
        let mut out = Vec::new();
        for line in schema.lines() {
            let t = line.trim();
            if t.ends_with('{') && t.contains('(') && !t.starts_with("diesel::") {
                table = t.split_whitespace().next().map(str::to_string);
            } else if t == "}" {
                table = None;
            } else if let (Some(tb), Some((col, _))) = (&table, t.split_once(" -> ")) {
                out.push((tb.clone(), col.trim().to_string()));
            }
        }
        out
    }

    #[test]
    fn every_key_id_column_is_a_registered_sidecar() {
        let sidecars: HashSet<(&str, &str)> = REGISTRY
            .iter()
            .filter_map(|c| c.kek_id_column.map(|k| (c.table, k)))
            .collect();
        let columns = schema_columns();
        let key_id_columns = columns
            .iter()
            .filter(|(_, c)| c.ends_with("kek_id"))
            .count();
        assert!(
            key_id_columns >= 10,
            "found only {key_id_columns} key id columns in schema.rs; the parser is broken"
        );
        let missing: Vec<String> = columns
            .iter()
            .filter(|(_, c)| c.ends_with("kek_id"))
            .filter(|(t, c)| !sidecars.contains(&(t.as_str(), c.as_str())))
            .map(|(t, c)| format!("{t}.{c}"))
            .collect();
        assert!(
            missing.is_empty(),
            "key id columns with no entry in repository::encrypted_columns::REGISTRY: {missing:?}"
        );
        let registered: HashSet<(&str, &str)> =
            REGISTRY.iter().map(|c| (c.table, c.column)).collect();
        let unregistered: Vec<String> = columns
            .iter()
            .filter(|(_, c)| {
                (c.starts_with("encrypted_") || c.ends_with("_encrypted")) && !c.ends_with("kek_id")
            })
            .filter(|(t, c)| !registered.contains(&(t.as_str(), c.as_str())))
            .map(|(t, c)| format!("{t}.{c}"))
            .collect();
        assert!(
            unregistered.is_empty(),
            "encrypted columns with no entry in repository::encrypted_columns::REGISTRY: {unregistered:?}"
        );
        let known: HashSet<(String, String)> = columns.into_iter().collect();
        for col in REGISTRY {
            assert!(
                known.contains(&(col.table.to_string(), col.column.to_string())),
                "{} is registered but not in schema.rs",
                col.name()
            );
            if let Some(k) = col.kek_id_column {
                assert!(
                    known.contains(&(col.table.to_string(), k.to_string())),
                    "{}.{k} is registered but not in schema.rs",
                    col.table
                );
            }
        }
    }

    /// Files whose `.encrypt(` calls are not a column's writer: the keyring
    /// itself, and rewrap, which re-seals whatever the registry names.
    const EXEMPT: &[&str] = &["utils/encryption.rs", "services/secrets_rewrap.rs"];
    const MARKER: &str = "// encrypted-column:";
    /// How far above a call its marker may sit.
    const MARKER_REACH: usize = 12;

    #[test]
    fn every_keyring_encrypt_call_names_a_registered_column() {
        let registered: BTreeSet<String> = REGISTRY.iter().map(|c| c.name()).collect();
        let mut named: BTreeSet<String> = BTreeSet::new();
        let mut problems = Vec::new();
        for entry in walkdir::WalkDir::new(src_dir())
            .into_iter()
            .filter_map(Result::ok)
        {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let rel = path
                .strip_prefix(src_dir())
                .expect("under src")
                .to_string_lossy()
                .replace('\\', "/");
            if EXEMPT.contains(&rel.as_str()) {
                continue;
            }
            let text = std::fs::read_to_string(path).expect("read source");
            let lines: Vec<&str> = text.lines().collect();
            for (i, line) in lines.iter().enumerate() {
                if !line.contains(".encrypt(") || line.trim_start().starts_with("//") {
                    continue;
                }
                let from = i.saturating_sub(MARKER_REACH);
                let markers: Vec<&str> = lines[from..i]
                    .iter()
                    .filter_map(|l| l.trim_start().strip_prefix(MARKER))
                    .collect();
                if markers.is_empty() {
                    problems.push(format!(
                        "{rel}:{}: `.encrypt(` with no `{MARKER} table.column` marker above it",
                        i + 1
                    ));
                }
                for m in markers {
                    for name in m.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                        if !registered.contains(name) {
                            problems.push(format!(
                                "{rel}:{}: marker names {name}, which is not in the registry",
                                i + 1
                            ));
                        }
                        named.insert(name.to_string());
                    }
                }
            }
        }
        for name in registered.difference(&named) {
            problems.push(format!(
                "registry entry {name} is named by no `{MARKER}` marker"
            ));
        }
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use diesel::prelude::*;
    use diesel::sql_types::{Bytea, Int4, Text, Timestamptz, Uuid as SqlUuid};
    use uuid::Uuid;

    use super::*;
    use crate::repository::encrypted_columns::AadInputs;
    use crate::test_helpers::setup_test_connection;

    /// The test process's `MFA_KEK_V1` (see `test_helpers`), so rows other
    /// tests committed still open.
    const TEST_V1: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    /// `seed_all` writes singleton rows (`instance_settings`,
    /// `plugin_local_signing_key`) inside each test's transaction, so two of
    /// these tests running at once wait on each other's row lock until the
    /// lock timeout. Each test holds this for its whole run, taken before its
    /// connection so it is released after the transaction rolls back.
    fn singleton_rows() -> std::sync::MutexGuard<'static, ()> {
        static ROWS: std::sync::Mutex<()> = std::sync::Mutex::new(());
        ROWS.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn key(hex_str: &str) -> [u8; 32] {
        let mut k = [0u8; 32];
        hex::decode_to_slice(hex_str, &mut k).expect("hex key");
        k
    }

    fn v2() -> [u8; 32] {
        let mut k = [0u8; 32];
        for (i, b) in k.iter_mut().enumerate() {
            *b = 0x5a ^ (i as u8).wrapping_mul(7).wrapping_add(3);
        }
        k
    }

    fn v3() -> [u8; 32] {
        let mut k = [0u8; 32];
        for (i, b) in k.iter_mut().enumerate() {
            *b = 0xc3 ^ (i as u8).wrapping_mul(13).wrapping_add(1);
        }
        k
    }

    fn ring(keys: &[(u16, [u8; 32])], current: u16) -> Keyring {
        let map: HashMap<u16, [u8; 32]> = keys.iter().copied().collect();
        Keyring::from_keys(map, current).expect("keyring")
    }

    fn v1_ring() -> Keyring {
        ring(&[(1, key(TEST_V1))], 1)
    }

    fn rotated_ring() -> Keyring {
        ring(&[(1, key(TEST_V1)), (2, v2())], 2)
    }

    fn entry(name: &str) -> &'static EncryptedColumn {
        REGISTRY
            .iter()
            .find(|c| c.name() == name)
            .unwrap_or_else(|| panic!("no registry entry {name}"))
    }

    #[derive(QueryableByName)]
    struct IdRow {
        #[diesel(sql_type = Int4)]
        id: i32,
    }
    #[derive(QueryableByName)]
    struct PluginRow {
        #[diesel(sql_type = Int4)]
        id: i32,
        #[diesel(sql_type = SqlUuid)]
        uuid: Uuid,
    }
    #[derive(QueryableByName)]
    struct TsRow {
        #[diesel(sql_type = Timestamptz)]
        ts: chrono::DateTime<chrono::Utc>,
    }

    /// A seeded value: which entry, which row, the plaintext, the AAD inputs.
    struct Seeded {
        col: &'static EncryptedColumn,
        pk: String,
        plaintext: String,
        aad: AadInputs,
    }

    fn seal(kr: &Keyring, col: &EncryptedColumn, aad: &AadInputs, plaintext: &str) -> Vec<u8> {
        kr.encrypt(plaintext.as_bytes(), &(col.aad)(aad).expect("aad"))
            .expect("encrypt")
    }

    /// One row for every registry entry, sealed under `kr`'s current key, in
    /// workspace 1. Everything rolls back with the test transaction.
    fn seed_all(conn: &mut DbConnection, kr: &Keyring) -> Vec<Seeded> {
        let kek = kr.current_version() as i16;
        let mut out = Vec::new();
        encrypted_columns::with_rewrap_txn(conn, |c| {
            // users.mfa_secret
            let col = entry("users.mfa_secret");
            let uuid = Uuid::new_v4();
            let aad = AadInputs { uuid: Some(uuid), ..Default::default() };
            let pt = "JBSWY3DPEHPK3PXP";
            diesel::sql_query(
                "INSERT INTO users (uuid, name, mfa_secret, mfa_secret_kek_id) VALUES ($1, 'Rewrap Test', $2, $3)",
            )
            .bind::<SqlUuid, _>(uuid)
            .bind::<Bytea, _>(seal(kr, col, &aad, pt))
            .bind::<diesel::sql_types::Int2, _>(kek)
            .execute(c)?;
            out.push(Seeded { col, pk: uuid.to_string(), plaintext: pt.into(), aad });

            // channel_credentials.encrypted_value
            let col = entry("channel_credentials.encrypted_value");
            let channel: IdRow = diesel::sql_query(
                "INSERT INTO channels (provider, name, config, workspace_id) VALUES ('email', 'Rewrap test', '{}', 1) RETURNING id",
            )
            .get_result(c)?;
            let aad = AadInputs { int: Some(channel.id), text: Some("imap_password".into()), ..Default::default() };
            let pt = "imap-password";
            let cred: IdRow = diesel::sql_query(
                "INSERT INTO channel_credentials (channel_id, credential_type, encrypted_value, encrypted_kek_id, workspace_id) \
                 VALUES ($1, 'imap_password', $2, $3, 1) RETURNING id",
            )
            .bind::<Int4, _>(channel.id)
            .bind::<Bytea, _>(seal(kr, col, &aad, pt))
            .bind::<diesel::sql_types::Int2, _>(kek)
            .get_result(c)?;
            out.push(Seeded { col, pk: cred.id.to_string(), plaintext: pt.into(), aad });

            // workspace_email_settings: SMTP password and DKIM key.
            let ws = AadInputs { int: Some(1), ..Default::default() };
            let smtp = entry("workspace_email_settings.encrypted_smtp_password");
            let dkim = entry("workspace_email_settings.encrypted_dkim_private_key");
            diesel::sql_query(
                "INSERT INTO workspace_email_settings (workspace_id, encrypted_smtp_password, encrypted_kek_id, encrypted_dkim_private_key, dkim_kek_id) \
                 VALUES (1, $1, $3, $2, $3) ON CONFLICT (workspace_id) DO UPDATE SET \
                 encrypted_smtp_password = $1, encrypted_kek_id = $3, encrypted_dkim_private_key = $2, dkim_kek_id = $3",
            )
            .bind::<Bytea, _>(seal(kr, smtp, &ws, "smtp-password"))
            .bind::<Bytea, _>(seal(kr, dkim, &ws, "dkim-pem"))
            .bind::<diesel::sql_types::Int2, _>(kek)
            .execute(c)?;
            out.push(Seeded { col: smtp, pk: "1".into(), plaintext: "smtp-password".into(), aad: ws.clone() });
            out.push(Seeded { col: dkim, pk: "1".into(), plaintext: "dkim-pem".into(), aad: ws.clone() });

            // workspace_ldap_settings.encrypted_bind_password
            let col = entry("workspace_ldap_settings.encrypted_bind_password");
            diesel::sql_query(
                "INSERT INTO workspace_ldap_settings (workspace_id, encrypted_bind_password, encrypted_kek_id) VALUES (1, $1, $2) \
                 ON CONFLICT (workspace_id) DO UPDATE SET encrypted_bind_password = $1, encrypted_kek_id = $2",
            )
            .bind::<Bytea, _>(seal(kr, col, &ws, "bind-password"))
            .bind::<diesel::sql_types::Int2, _>(kek)
            .execute(c)?;
            out.push(Seeded { col, pk: "1".into(), plaintext: "bind-password".into(), aad: ws.clone() });

            // workspace_identity_providers.encrypted_client_secret
            let col = entry("workspace_identity_providers.encrypted_client_secret");
            let idp: IdRow = diesel::sql_query(
                "INSERT INTO workspace_identity_providers (workspace_id, kind, display_name, client_id, issuer_url, encrypted_client_secret, encrypted_kek_id) \
                 VALUES (1, 'oidc', 'Rewrap', 'client', 'https://idp.example.com', $1, $2) \
                 ON CONFLICT (workspace_id) DO UPDATE SET encrypted_client_secret = $1, encrypted_kek_id = $2 RETURNING id",
            )
            .bind::<Bytea, _>(seal(kr, col, &ws, "client-secret"))
            .bind::<diesel::sql_types::Int2, _>(kek)
            .get_result(c)?;
            out.push(Seeded { col, pk: idp.id.to_string(), plaintext: "client-secret".into(), aad: ws.clone() });

            // workspace_widget_settings: current and previous secret.
            let cur = entry("workspace_widget_settings.encrypted_secret");
            let prev = entry("workspace_widget_settings.encrypted_previous_secret");
            let widget: IdRow = diesel::sql_query(
                "INSERT INTO workspace_widget_settings (workspace_id, encrypted_secret, encrypted_kek_id, encrypted_previous_secret, previous_kek_id) \
                 VALUES (1, $1, $3, $2, $3) ON CONFLICT (workspace_id) DO UPDATE SET \
                 encrypted_secret = $1, encrypted_kek_id = $3, encrypted_previous_secret = $2, previous_kek_id = $3 RETURNING id",
            )
            .bind::<Bytea, _>(seal(kr, cur, &ws, "widget-secret"))
            .bind::<Bytea, _>(seal(kr, prev, &ws, "widget-previous"))
            .bind::<diesel::sql_types::Int2, _>(kek)
            .get_result(c)?;
            out.push(Seeded { col: cur, pk: widget.id.to_string(), plaintext: "widget-secret".into(), aad: ws.clone() });
            out.push(Seeded { col: prev, pk: widget.id.to_string(), plaintext: "widget-previous".into(), aad: ws.clone() });

            // instance_settings.license_key_encrypted
            let col = entry("instance_settings.license_key_encrypted");
            let none = AadInputs::default();
            diesel::sql_query(
                "INSERT INTO instance_settings (id, license_key_encrypted, license_key_kek_id, license_source) VALUES (true, $1, $2, 'pasted') \
                 ON CONFLICT (id) DO UPDATE SET license_key_encrypted = $1, license_key_kek_id = $2, license_source = 'pasted'",
            )
            .bind::<Bytea, _>(seal(kr, col, &none, "licence-token"))
            .bind::<diesel::sql_types::Int2, _>(kek)
            .execute(c)?;
            out.push(Seeded { col, pk: "true".into(), plaintext: "licence-token".into(), aad: none.clone() });

            // plugin_local_signing_key.encrypted_sk
            let col = entry("plugin_local_signing_key.encrypted_sk");
            diesel::sql_query(
                "INSERT INTO plugin_local_signing_key (id, pubkey, encrypted_sk, encrypted_sk_kek_id, fingerprint) VALUES (1, 'pub', $1, $2, 'fp') \
                 ON CONFLICT (id) DO UPDATE SET encrypted_sk = $1, encrypted_sk_kek_id = $2",
            )
            .bind::<Bytea, _>(seal(kr, col, &none, "pkcs8-bytes"))
            .bind::<diesel::sql_types::Int2, _>(kek)
            .execute(c)?;
            out.push(Seeded { col, pk: "1".into(), plaintext: "pkcs8-bytes".into(), aad: none.clone() });

            // plugin_data.value (a secret setting)
            let col = entry("plugin_data.value");
            let plugin: PluginRow = diesel::sql_query(
                "INSERT INTO plugins (name, display_name, version, manifest, workspace_id) \
                 VALUES ('rewrap-test-' || gen_random_uuid(), 'Rewrap test', '1.0.0', '{}', 1) RETURNING id, uuid",
            )
            .get_result(c)?;
            let aad = AadInputs { uuid: Some(plugin.uuid), text: Some("api_key".into()), ..Default::default() };
            let hex_blob = hex::encode(seal(kr, col, &aad, "plugin-api-key"));
            let data: IdRow = diesel::sql_query(
                "INSERT INTO plugin_data (plugin_id, data_type, key, value, is_secret, workspace_id) \
                 VALUES ($1, 'setting', 'api_key', to_jsonb($2::text), true, 1) RETURNING id",
            )
            .bind::<Int4, _>(plugin.id)
            .bind::<Text, _>(hex_blob)
            .get_result(c)?;
            out.push(Seeded { col, pk: data.id.to_string(), plaintext: "plugin-api-key".into(), aad });
            Ok(())
        })
        .expect("seed");
        assert_eq!(
            out.iter()
                .map(|s| s.col.name())
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            REGISTRY.len(),
            "seed one row for every registry entry"
        );
        out
    }

    /// The stored value for `s`, read back through the registry's own scan.
    fn read(conn: &mut DbConnection, s: &Seeded) -> StoredValue {
        let rows = encrypted_columns::with_rewrap_txn(conn, |c| {
            encrypted_columns::scan_batch(c, s.col, None, 100_000)
        })
        .expect("scan");
        rows.into_iter()
            .find(|r| r.pk == s.pk)
            .unwrap_or_else(|| panic!("{} {} not found", s.col.name(), s.pk))
    }

    fn open(kr: &Keyring, s: &Seeded, row: &StoredValue) -> (u16, String) {
        let bytes = super::stored_bytes(s.col, row).expect("bytes");
        let kek = Keyring::read_kek_id(&bytes).expect("frame");
        let pt = kr
            .decrypt(&bytes, &(s.col.aad)(&s.aad).expect("aad"))
            .expect("decrypt");
        (kek, String::from_utf8(pt.to_vec()).expect("utf8"))
    }

    #[derive(QueryableByName)]
    struct CountRow {
        #[diesel(sql_type = diesel::sql_types::BigInt)]
        n: i64,
    }

    fn has_updated_at(conn: &mut DbConnection, table: &str) -> bool {
        let row: CountRow = diesel::sql_query(
            "SELECT count(*) AS n FROM information_schema.columns \
             WHERE table_schema = 'public' AND table_name = $1 AND column_name = 'updated_at'",
        )
        .bind::<Text, _>(table)
        .get_result(conn)
        .expect("information_schema");
        row.n > 0
    }

    /// Set `updated_at` well in the past on every seeded row that has one, so
    /// a write that bumps it to now can't go unnoticed.
    fn backdate(conn: &mut DbConnection, seeded: &[Seeded]) {
        for s in seeded {
            if !has_updated_at(conn, s.col.table) {
                continue;
            }
            let sql = format!(
                "UPDATE {} SET updated_at = '2020-01-01T00:00:00Z' WHERE {} = CAST($1 AS {})",
                s.col.table, s.col.pk, s.col.pk_type
            );
            encrypted_columns::with_rewrap_txn(conn, |c| {
                diesel::sql_query(sql).bind::<Text, _>(&s.pk).execute(c)
            })
            .expect("backdate");
        }
    }

    fn updated_at(conn: &mut DbConnection, s: &Seeded) -> Option<chrono::DateTime<chrono::Utc>> {
        if !has_updated_at(conn, s.col.table) {
            return None;
        }
        let sql = format!(
            "SELECT updated_at AS ts FROM {} WHERE {} = CAST($1 AS {})",
            s.col.table, s.col.pk, s.col.pk_type
        );
        let row: TsRow = encrypted_columns::with_rewrap_txn(conn, |c| {
            diesel::sql_query(sql).bind::<Text, _>(&s.pk).get_result(c)
        })
        .expect("updated_at");
        Some(row.ts)
    }

    fn opts() -> Options {
        Options {
            batch: 2,
            dry_run: false,
        }
    }

    #[test]
    fn rewrap_moves_every_registered_column_to_the_current_key() {
        let _rows = singleton_rows();
        let mut conn = setup_test_connection();
        let seeded = seed_all(&mut conn, &v1_ring());
        backdate(&mut conn, &seeded);
        let before: Vec<_> = seeded.iter().map(|s| updated_at(&mut conn, s)).collect();
        let backdated = chrono::DateTime::parse_from_rfc3339("2020-01-01T00:00:00Z")
            .expect("date")
            .with_timezone(&chrono::Utc);
        assert!(
            before.iter().flatten().count() >= 6,
            "expected most registered tables to carry updated_at"
        );
        assert!(before.iter().flatten().all(|t| *t == backdated));

        // Before: every seeded value is v1 and opens under v1.
        for s in &seeded {
            let row = read(&mut conn, s);
            assert_eq!(
                open(&v1_ring(), s, &row),
                (1, s.plaintext.clone()),
                "{}",
                s.col.name()
            );
        }

        let kr = rotated_ring();
        let reports = rewrap(&mut conn, &kr, opts(), &mut |_, _| {}).expect("rewrap");
        for r in &reports {
            assert!(r.failures.is_empty(), "{}: {:?}", r.name, r.failures);
            assert!(r.rewrapped >= 1, "{} rewrapped nothing", r.name);
        }

        // After: v2 in the frame and the key id column, same plaintext, and
        // a keyring holding only v2 opens it.
        let v2_only = ring(&[(2, v2())], 2);
        for (s, ts) in seeded.iter().zip(&before) {
            let row = read(&mut conn, s);
            assert_eq!(
                open(&v2_only, s, &row),
                (2, s.plaintext.clone()),
                "{}",
                s.col.name()
            );
            if s.col.kek_id_column.is_some() {
                assert_eq!(
                    row.kek_id_sidecar,
                    Some(2),
                    "{} key id column",
                    s.col.name()
                );
            }
            assert_eq!(
                &updated_at(&mut conn, s),
                ts,
                "{} updated_at moved",
                s.col.name()
            );
        }

        // No value anywhere is left under v1.
        let usage = key_usage(&mut conn, 500).expect("usage");
        for r in &usage {
            assert_eq!(r.by_version.get(&1), None, "{}", r.usage_line(&kr));
            assert!(
                r.unloaded_versions(&v2_only).is_empty(),
                "{}",
                r.usage_line(&v2_only)
            );
        }

        // A second run finds nothing to do.
        let again = rewrap(&mut conn, &kr, opts(), &mut |_, _| {}).expect("rewrap again");
        for r in &again {
            assert_eq!(r.rewrapped, 0, "{} rewrapped again", r.name);
            assert_eq!(r.not_current(2), 0, "{}", r.name);
        }
    }

    #[test]
    fn dry_run_counts_and_writes_nothing() {
        let _rows = singleton_rows();
        let mut conn = setup_test_connection();
        let seeded = seed_all(&mut conn, &v1_ring());
        let kr = rotated_ring();
        let dry = Options {
            batch: 500,
            dry_run: true,
        };
        let reports = rewrap(&mut conn, &kr, dry, &mut |_, _| {}).expect("dry run");
        for r in &reports {
            assert!(r.rewrapped >= 1, "{} would rewrap nothing", r.name);
        }
        for s in &seeded {
            let row = read(&mut conn, s);
            assert_eq!(
                open(&v1_ring(), s, &row).0,
                1,
                "{} was written",
                s.col.name()
            );
        }
    }

    #[test]
    fn a_value_changed_mid_run_is_left_alone() {
        let _rows = singleton_rows();
        let mut conn = setup_test_connection();
        let seeded = seed_all(&mut conn, &v1_ring());
        let kr = rotated_ring();
        for s in &seeded {
            let row = read(&mut conn, s);
            let Plan::Reseal(new) = reseal(&kr, s.col, &row).expect("reseal") else {
                panic!("{} already current", s.col.name());
            };

            // The app writes a fresh value between the read and the write.
            let fresh = seal(&kr, s.col, &s.aad, "written by the app");
            let (set, bind): (String, Vec<u8>) = match s.col.storage {
                Storage::Bytea => (format!("{} = $1", s.col.column), fresh),
                Storage::HexJsonString => (
                    format!("{} = to_jsonb(convert_from($1, 'UTF8'))", s.col.column),
                    hex::encode(fresh).into_bytes(),
                ),
            };
            let sidecar = s
                .col
                .kek_id_column
                .map(|k| format!(", {k} = 2"))
                .unwrap_or_default();
            let sql = format!(
                "UPDATE {} SET {set}{sidecar} WHERE {} = CAST($2 AS {})",
                s.col.table, s.col.pk, s.col.pk_type
            );
            encrypted_columns::with_rewrap_txn(&mut conn, |c| {
                diesel::sql_query(sql)
                    .bind::<Bytea, _>(bind)
                    .bind::<Text, _>(&s.pk)
                    .execute(c)
            })
            .expect("app write");

            let swapped = encrypted_columns::with_rewrap_txn(&mut conn, |c| {
                encrypted_columns::compare_and_swap(c, s.col, &row, &new, 2)
            })
            .expect("cas");
            assert!(!swapped, "{} overwrote a newer value", s.col.name());
            let now = read(&mut conn, s);
            assert_eq!(
                open(&kr, s, &now).1,
                "written by the app",
                "{}",
                s.col.name()
            );
        }
    }

    #[test]
    fn key_usage_counts_versions_and_names_unloaded_ones() {
        let _rows = singleton_rows();
        let mut conn = setup_test_connection();
        let seeded = seed_all(&mut conn, &ring(&[(3, v3())], 3));
        let kr = rotated_ring();
        let before = key_usage(&mut conn, 500).expect("usage");
        for r in &before {
            let mine = seeded.iter().filter(|s| s.col.name() == r.name).count() as u64;
            assert!(
                r.by_version.get(&3).copied().unwrap_or(0) >= mine,
                "{}",
                r.usage_line(&kr)
            );
            assert_eq!(r.unloaded_versions(&kr), vec![3], "{}", r.usage_line(&kr));
            assert!(r.usage_line(&kr).contains("v3"), "{}", r.usage_line(&kr));
            assert!(
                r.usage_line(&kr).contains("(not loaded)"),
                "{}",
                r.usage_line(&kr)
            );
        }

        // A value under a key that isn't loaded can't be re-sealed: it's
        // reported, not dropped or overwritten.
        let reports = rewrap(&mut conn, &kr, opts(), &mut |_, _| {}).expect("rewrap");
        for r in &reports {
            assert!(!r.failures.is_empty(), "{} hid an unreadable value", r.name);
        }
        for s in &seeded {
            let row = read(&mut conn, s);
            assert_eq!(
                open(&ring(&[(3, v3())], 3), s, &row).0,
                3,
                "{}",
                s.col.name()
            );
        }
    }
}
