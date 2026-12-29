//! Shared helpers for backup/restore integration tests.
//!
//! Strategy: per-test database cloned from a template. The
//! template is named for this build's migrations, built once per
//! migration set under an advisory lock, and reused by every test
//! binary until the migrations change; building a new one drops
//! the others no process is using. Each `TestDb::new()` runs `CREATE DATABASE ...
//! TEMPLATE`, which Postgres implements as a filesystem copy
//! (~100-300ms on a warm cluster, vs ~1-2s for a full migration
//! replay). Drop terminates open connections and drops the
//! per-test DB.
//!
//! Pattern follows `#[sqlx::test]` ([sqlx docs][1]). We hand-roll
//! it for Diesel since Diesel ships no equivalent.
//!
//! [1]: https://docs.rs/sqlx/latest/sqlx/attr.test.html

#![allow(dead_code)]

use diesel::pg::PgConnection;
use diesel::prelude::*;
use diesel::r2d2;
use diesel_migrations::MigrationHarness;
use std::sync::{Mutex, OnceLock};
use uuid::Uuid;

use backend::db::MIGRATIONS;

pub mod upgrade_1_0_12;

/// Customizer that seeds `app.workspace_id` on every fresh
/// connection. After the Phase 3d NOT-NULL flip, the
/// `workspace_id` column on every tenant table defaults to
/// `NULLIF(current_setting('app.workspace_id', true), '')::int`.
/// Integration tests connect outside the request middleware
/// chain, so without this seed every INSERT against a tenant
/// table fails the NOT-NULL check before the test body even
/// runs. The customizer sets the GUC to the bootstrap workspace
/// (id=1, present in every fresh template) so existing
/// fixtures keep working without per-test ceremony. Tests that
/// need to exercise multi-workspace behaviour can override the
/// GUC explicitly inside their own with_actor_context wrap.
#[derive(Debug)]
struct WorkspaceGucCustomizer;

impl r2d2::CustomizeConnection<PgConnection, r2d2::Error> for WorkspaceGucCustomizer {
    fn on_acquire(&self, conn: &mut PgConnection) -> Result<(), r2d2::Error> {
        diesel::sql_query("SELECT set_config('app.workspace_id', '1', false)")
            .execute(conn)
            .map_err(r2d2::Error::QueryError)?;
        Ok(())
    }
}

pub type TestPool = backend::db::Pool;
pub type TestPooledConn = backend::db::DbConnection;

/// Init the at-rest Keyring + JWT secret once per process.
/// `backend::test_helpers::ensure_test_keyring` is `#[cfg(test)]`-
/// gated inside the crate so it's invisible to integration tests
/// (separate crate). This helper is the integration-tests-side twin.
///
/// Idempotent under `Once`, safe to call from every test fn at the
/// top, even those that don't touch encryption (defensive against
/// future encrypted-column additions that would silently panic).
pub fn ensure_test_keyring() {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| {
        if std::env::var("MFA_KEK_V1").is_err() {
            std::env::set_var(
                "MFA_KEK_V1",
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            );
        }
        if std::env::var("JWT_SECRET").is_err() {
            std::env::set_var("JWT_SECRET", "test-jwt-secret-32-characters-min-for-tests");
        }
        if let Err(e) = backend::utils::encryption::init_keyring() {
            panic!("ensure_test_keyring: init_keyring failed: {e}");
        }
    });
}

/// Call before capturing events with `tracing::subscriber::set_default`, so
/// the capture sees every event its thread emits.
///
/// tracing caches, per callsite, whether any subscriber wants its events, and
/// works it out when the callsite is first hit. While only one subscriber is
/// registered, it asks the subscriber of the thread that hit the callsite. So
/// when another test's thread, with no subscriber, hits a callsite first while
/// a capture is the only one registered, "never" is cached and the capture
/// misses the event. A global subscriber that records nothing and answers
/// "sometimes" for every callsite keeps each cached answer at "sometimes" or
/// "always", and every event then reaches its own thread's subscriber.
/// Registering it recomputes any "never" already cached.
pub fn tracing_capture_ready() {
    use tracing::span::{Attributes, Id, Record};
    use tracing::subscriber::Interest;
    use tracing::{Event, Metadata};

    struct Undecided;
    impl tracing::Subscriber for Undecided {
        fn register_callsite(&self, _: &'static Metadata<'static>) -> Interest {
            Interest::sometimes()
        }
        fn enabled(&self, _: &Metadata<'_>) -> bool {
            false
        }
        fn new_span(&self, _: &Attributes<'_>) -> Id {
            Id::from_u64(1)
        }
        fn record(&self, _: &Id, _: &Record<'_>) {}
        fn record_follows_from(&self, _: &Id, _: &Id) {}
        fn event(&self, _: &Event<'_>) {}
        fn enter(&self, _: &Id) {}
        fn exit(&self, _: &Id) {}
    }

    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| {
        // Err only if this process already has a global subscriber, which
        // then answers for itself.
        let _ = tracing::subscriber::set_global_default(Undecided);
    });
}

/// Resolve the base test database URL from env. Same precedence
/// as `backend::test_helpers`: dedicated test DB preferred.
fn base_url() -> String {
    dotenvy::dotenv().ok();
    std::env::var("TEST_DATABASE_URL")
        .or_else(|_| std::env::var("DATABASE_URL"))
        .expect("TEST_DATABASE_URL or DATABASE_URL must be set for tests")
}

/// Swap the database name on a Postgres connection URL.
/// Format assumed: `postgres://user:pw@host:port/dbname[?params]`.
fn with_database(url: &str, db: &str) -> String {
    let q = url.find('?').unwrap_or(url.len());
    let path_end = q;
    let path_start = url[..path_end].rfind('/').expect("URL must have a path");
    format!("{}/{}{}", &url[..path_start], db, &url[path_end..])
}

pub fn admin_url() -> String {
    with_database(&base_url(), "postgres")
}

/// URL of database `db` on the test server.
pub fn database_url(db: &str) -> String {
    with_database(&base_url(), db)
}

/// This build's template. `build.rs` hashes `migrations/` into
/// `NOSDESK_SCHEMA_HASH`, so a branch with added or edited migrations builds
/// its own template instead of inheriting whichever branch ran first.
fn current_template() -> String {
    format!("nosdesk_test_template_{}", env!("NOSDESK_SCHEMA_HASH"))
}

/// Advisory lock serialising template builds across every test process on
/// the cluster. Taken on the `postgres` database (advisory locks are per
/// database), so it can't meet the app's job locks.
const TEMPLATE_LOCK: i64 = 0x6e6f_7364_746d_706c; // "nosdtmpl"

/// Run `f` on a fresh admin connection holding the template lock. The lock
/// is session-level, so a panic in `f` releases it with the connection.
fn with_template_lock<T>(f: impl FnOnce(&mut PgConnection) -> T) -> T {
    let mut admin = backend::db::establish(&admin_url()).expect("connect to admin DB (postgres)");
    diesel::sql_query(format!("SELECT pg_advisory_lock({TEMPLATE_LOCK})"))
        .execute(&mut admin)
        .expect("take the template lock");
    let out = f(&mut admin);
    let _ = diesel::sql_query(format!("SELECT pg_advisory_unlock({TEMPLATE_LOCK})"))
        .execute(&mut admin);
    out
}

#[derive(QueryableByName)]
struct DatabaseRow {
    #[diesel(sql_type = diesel::sql_types::Text)]
    datname: String,
    #[diesel(sql_type = diesel::sql_types::Bool)]
    datistemplate: bool,
}

/// Build template `name` with `populate` unless it's built already; true
/// when this call built it. Needs the template lock. `datistemplate` is set
/// only once `populate` returns, so it marks a finished build, and a
/// database a crashed build left behind is populated again.
fn build_template_locked(
    admin: &mut PgConnection,
    name: &str,
    populate: impl FnOnce(&mut PgConnection),
) -> bool {
    let existing =
        diesel::sql_query("SELECT datname, datistemplate FROM pg_database WHERE datname = $1")
            .bind::<diesel::sql_types::Text, _>(name)
            .get_result::<DatabaseRow>(admin)
            .optional()
            .expect("look up template DB");
    match existing {
        // Built. Don't connect: a clone fails while anything is connected.
        Some(row) if row.datistemplate => return false,
        Some(_) => {}
        None => {
            diesel::sql_query(format!("CREATE DATABASE \"{name}\""))
                .execute(admin)
                .expect("CREATE template DB");
        }
    }
    {
        let mut conn = backend::db::establish(&with_database(&base_url(), name))
            .expect("connect to template DB");
        populate(&mut conn);
    }
    diesel::sql_query(format!("ALTER DATABASE \"{name}\" IS_TEMPLATE TRUE"))
        .execute(admin)
        .expect("mark template DB");
    true
}

/// Build template `name` once, however many processes ask at the same time.
/// True when this call built it.
pub fn ensure_template(name: &str, populate: impl FnOnce(&mut PgConnection)) -> bool {
    with_template_lock(|admin| build_template_locked(admin, name, populate))
}

/// Advisory-lock key for the processes using a template: its name's hash
/// suffix. `None` for a name without one.
pub fn template_key(name: &str) -> Option<i64> {
    let hash = name.strip_prefix("nosdesk_test_template_")?;
    if hash.len() != 16 {
        return None;
    }
    // The hash is 64 bits; reinterpreting it as a signed key is lossless.
    u64::from_str_radix(hash, 16).ok().map(|key| key as i64)
}

/// Hold template `name`'s key shared for the rest of the process, on a
/// connection kept open for it, so a stale-template pass in another process
/// leaves the template alone while this one clones from it.
fn hold_template(name: &str) {
    static HOLD: OnceLock<Mutex<PgConnection>> = OnceLock::new();
    let key = template_key(name).expect("the template name carries its hash");
    let mut conn = backend::db::establish(&admin_url()).expect("connect to admin DB (postgres)");
    diesel::sql_query(format!("SELECT pg_advisory_lock_shared({key})"))
        .execute(&mut conn)
        .expect("hold the template");
    let _ = HOLD.set(Mutex::new(conn));
}

#[derive(QueryableByName)]
struct Locked {
    #[diesel(sql_type = diesel::sql_types::Bool)]
    locked: bool,
}

/// Drop the templates of other migration sets that no process is using.
/// Keeping only the newest is enough: switching branches costs one migration
/// replay. A process using a template holds its key shared (`hold_template`),
/// so a template whose key can't be taken here is in use and stays. The old
/// fixed-name template is left alone: processes on older code use it without
/// holding anything, so there's no telling whether it's in use.
fn drop_stale_templates(admin: &mut PgConnection, keep: &str) {
    let stale = diesel::sql_query(
        "SELECT datname, datistemplate FROM pg_database \
         WHERE datname ~ '^nosdesk_test_template_[0-9a-f]{16}$' AND datname <> $1",
    )
    .bind::<diesel::sql_types::Text, _>(keep)
    .load::<DatabaseRow>(admin)
    .unwrap_or_default();
    for DatabaseRow {
        datname,
        datistemplate,
    } in stale
    {
        let Some(key) = template_key(&datname) else {
            continue;
        };
        let free = diesel::sql_query(format!("SELECT pg_try_advisory_lock({key}) AS locked"))
            .get_result::<Locked>(admin)
            .is_ok_and(|row| row.locked);
        if !free {
            continue;
        }
        if datistemplate {
            let _ = diesel::sql_query(format!("ALTER DATABASE \"{datname}\" IS_TEMPLATE FALSE"))
                .execute(admin);
        }
        let dropped = diesel::sql_query(format!("DROP DATABASE \"{datname}\""))
            .execute(admin)
            .is_ok();
        // Put back only what was there: a half-built one stays unfinished.
        if !dropped && datistemplate {
            let _ = diesel::sql_query(format!("ALTER DATABASE \"{datname}\" IS_TEMPLATE TRUE"))
                .execute(admin);
        }
        let _ = diesel::sql_query(format!("SELECT pg_advisory_unlock({key})")).execute(admin);
    }
}

/// One stale-template pass now, as a new build runs it.
pub fn drop_stale_templates_now() {
    with_template_lock(|admin| drop_stale_templates(admin, &current_template()));
}

/// Ensure this build's template exists with every migration applied, hold
/// it for the rest of the process, and drop unused older ones when it's new.
/// Runs at most once per process.
fn ensure_template_ready() {
    static INIT: OnceLock<()> = OnceLock::new();
    INIT.get_or_init(|| {
        let name = current_template();
        with_template_lock(|admin| {
            let built = build_template_locked(admin, &name, |conn| {
                conn.run_pending_migrations(MIGRATIONS)
                    .expect("migrate template");
                allow_fixture_accounts(conn);
            });
            // Still under the template lock, so no stale pass can run
            // between finding the template and holding it.
            hold_template(&name);
            if built {
                drop_stale_templates(admin, &name);
            }
        });
    });
}

/// Let a test database's fixture people be accounts (`claim_reason =
/// 'fixture'`, see `insert_plain_user`) without the identity, password or
/// seat that is a real account's reason, so a fixture adds no row a test
/// would count. Production's rule (`account_reason_ok`) is otherwise as
/// migrated.
pub fn allow_fixture_accounts(conn: &mut PgConnection) {
    diesel::sql_query(
        "CREATE OR REPLACE FUNCTION public.account_reason_ok(p_user uuid, p_reason text) \
         RETURNS boolean LANGUAGE sql STABLE SECURITY DEFINER \
         SET search_path = pg_catalog, public AS \
         $$ SELECT p_reason = 'fixture' OR public.account_has_reason(p_user) $$",
    )
    .execute(conn)
    .expect("allow fixture accounts");
}

/// How long a test may keep its [`TestDb`] before the deadline watchdog ends
/// it. `NOSDESK_TEST_DEADLINE_SECS` overrides it. It stays below
/// [`FEED_SETTLE_TIMEOUT`], so a test holding the commit horizon is ended
/// before a neighbour's feed wait gives up on it.
pub const TEST_DEADLINE: std::time::Duration = std::time::Duration::from_secs(90);

/// A test still running this many deadlines after it started is aborted with
/// the whole process: 6 minutes at the default, inside CI's 10 minute step.
const ABORT_AFTER_DEADLINES: u32 = 4;

/// How often the watchdog looks at a test past its deadline.
const DEADLINE_RECHECK: std::time::Duration = std::time::Duration::from_secs(10);

fn test_deadline() -> std::time::Duration {
    std::env::var("NOSDESK_TEST_DEADLINE_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .map(std::time::Duration::from_secs)
        .unwrap_or(TEST_DEADLINE)
}

/// Per-test sandbox DB. Cloned from the template on construct,
/// dropped on Drop. Holds the URL so callers can establish their
/// own connections inside the test body.
///
/// Each one carries a deadline (see [`TEST_DEADLINE`]). A `tokio` timeout
/// can't end a test blocked in a synchronous Diesel call, so a watchdog
/// thread does. Past the deadline it names the test on stderr with the
/// sandbox's sessions and the horizon holders. When the same sandbox session
/// is blocked on a lock, or idle in a transaction, at two checks in a row,
/// the watchdog terminates the sandbox's sessions: the blocked call returns
/// an error and the test fails by name while the rest of the run goes on. A
/// test that is only slow, even one running a long statement, keeps its
/// sessions. A test still running [`ABORT_AFTER_DEADLINES`] deadlines
/// after it started is slow or stuck outside Postgres, and the watchdog
/// aborts the process.
pub struct TestDb {
    name: String,
    url: String,
    /// Dropping it disarms the watchdog.
    deadline: Option<std::sync::mpsc::Sender<()>>,
}

impl TestDb {
    pub fn new() -> Self {
        Self::with_deadline(test_deadline())
    }

    /// [`Self::new`] with a deadline of its own, for a test that runs longer
    /// than [`TEST_DEADLINE`] by design.
    pub fn with_deadline(deadline: std::time::Duration) -> Self {
        ensure_template_ready();
        // JWT_SECRET keys the erasure ledger, which a test of any
        // repository may reach. Only the variable: a test that boots the
        // server inits the keyring itself.
        if std::env::var("JWT_SECRET").is_err() {
            std::env::set_var("JWT_SECRET", "test-jwt-secret-32-characters-min-for-tests");
        }

        // 24 hex chars from a v4 UUID. v7's first 48 bits are a
        // timestamp, so tests starting in the same millisecond
        // collide if we truncate; v4 is fully random.
        let suffix: String = Uuid::new_v4().simple().to_string()[..24].to_string();
        let name = format!("nosdesk_test_{suffix}");
        let url = with_database(&base_url(), &name);

        let mut admin =
            backend::db::establish(&admin_url()).expect("connect to admin DB for sandbox CREATE");
        diesel::sql_query(format!(
            "CREATE DATABASE \"{name}\" TEMPLATE \"{}\"",
            current_template()
        ))
        .execute(&mut admin)
        .expect("CREATE sandbox DB from template");

        let deadline = Some(arm_deadline(name.clone(), deadline));
        Self {
            name,
            url,
            deadline,
        }
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    /// Single-connection r2d2 pool over the sandbox DB. Matches
    /// the shape `backend::db::DbConnection` (a
    /// `PooledConnection`), which is what backup_service and
    /// every repository fn expect.
    pub fn pool(&self) -> TestPool {
        self.pool_with_size(1)
    }

    /// Pool variant for tests that need to hold more than one
    /// connection at a time (e.g. an actix-test server handling
    /// concurrent requests). M5 integration tests use size 4 so
    /// the middleware stack can grab a conn for the idempotency
    /// cache check while the handler still owns its own.
    pub fn pool_with_size(&self, max_size: u32) -> TestPool {
        let manager = backend::db::ResettingManager::new(&self.url);
        r2d2::Pool::builder()
            .max_size(max_size)
            .connection_customizer(Box::new(WorkspaceGucCustomizer))
            // Integration tests seed app.workspace_id=1 per connection and
            // read it ambiently (they run outside the request middleware), so
            // keep the production per-checkout GUC scrub off this pool.
            .test_on_check_out(false)
            .build(manager)
            .expect("build sandbox pool")
    }

    pub fn conn(&self) -> TestPooledConn {
        self.pool().get().expect("pool.get")
    }

    /// A pool shaped like production's: sessions start as the
    /// NOBYPASSRLS `nosdesk_app` role (so the per-checkout `RESET ROLE`
    /// lands there rather than on the test superuser), every checkout
    /// scrubs `app.*`, and no workspace is seeded. A handler that forgets
    /// to pin its workspace sees no rows here, as it would in production.
    pub fn runtime_pool(&self, max_size: u32) -> TestPool {
        let sep = if self.url.contains('?') { '&' } else { '?' };
        let url = format!("{}{sep}options=-c%20role%3Dnosdesk_app", self.url);
        backend::db::build_runtime_pool(url, max_size, 0, 30).expect("build runtime pool")
    }

    /// The pool production's scheduled jobs and background workers run on,
    /// built by the same code (`backend::db::build_runtime_pool`): the
    /// `nosdesk_app` role, no workspace pinned, every checkout scrubbed. A
    /// job that writes an audited row without pinning a workspace fails
    /// here as it does in production, where on [`Self::pool_with_size`] the
    /// seeded workspace 1 would hide it.
    pub fn job_pool(&self) -> TestPool {
        self.runtime_pool(4)
    }
}

impl Drop for TestDb {
    fn drop(&mut self) {
        // Disarm first: the DROP DATABASE below can wait on a checkpoint.
        self.deadline.take();
        // PG refuses DROP DATABASE while sessions are connected;
        // terminate first. If admin connect fails (shutdown race),
        // we silently leak — better than panicking out of Drop.
        if let Ok(mut admin) = backend::db::establish(&admin_url()) {
            let _ = diesel::sql_query(format!(
                "SELECT pg_terminate_backend(pid) FROM pg_stat_activity \
                 WHERE datname = '{}' AND pid <> pg_backend_pid()",
                self.name
            ))
            .execute(&mut admin);
            let _ = diesel::sql_query(format!("DROP DATABASE IF EXISTS \"{}\"", self.name))
                .execute(&mut admin);
        }
    }
}

/// Start the deadline watchdog for sandbox `db`, created by the test on the
/// current thread. Dropping the returned sender disarms it.
fn arm_deadline(db: String, deadline: std::time::Duration) -> std::sync::mpsc::Sender<()> {
    use std::sync::mpsc::RecvTimeoutError;
    // libtest names each test's thread after the test.
    let test = match std::thread::current().name() {
        Some(name) if name != "main" => name.to_string(),
        _ => format!("the test using {db}"),
    };
    let (disarm, armed) = std::sync::mpsc::channel::<()>();
    std::thread::Builder::new()
        .name(format!("deadline {db}"))
        .spawn(move || {
            if armed.recv_timeout(deadline) != Err(RecvTimeoutError::Timeout) {
                return;
            }
            deadline_report(&format!(
                "test {test} ran past its {deadline:?} deadline.\nits sessions:\n{}\n{}",
                sandbox_sessions(&db),
                horizon_holders()
            ));
            // Room for two checks past the deadline, so a short test deadline
            // still sees a session stuck twice before the abort.
            let abort_at = (deadline * ABORT_AFTER_DEADLINES).max(deadline + DEADLINE_RECHECK * 2);
            let mut waited = deadline;
            let mut stuck_before = Vec::new();
            loop {
                let stuck = stuck_sessions(&db);
                if stuck.iter().any(|s| stuck_before.contains(s)) {
                    deadline_report(&format!(
                        "test {test}: a session stayed blocked on a lock or idle in a \
                         transaction across two checks past the deadline; ending its \
                         database sessions"
                    ));
                    terminate_sessions(&db);
                }
                stuck_before = stuck;
                if armed.recv_timeout(DEADLINE_RECHECK) != Err(RecvTimeoutError::Timeout) {
                    return;
                }
                waited += DEADLINE_RECHECK;
                if waited >= abort_at {
                    deadline_report(&format!(
                        "test {test} still runs {waited:?} after it started, slow or stuck \
                         outside Postgres; aborting the test process"
                    ));
                    std::process::abort();
                }
            }
        })
        .expect("spawn the test deadline watchdog");
    disarm
}

/// Write straight to stderr: `eprintln!` from a thread a test spawned goes
/// to the test's captured output, which an abort never prints.
fn deadline_report(message: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "\n{message}\n");
}

/// The sessions on database `db` that ending the sessions would unblock: one
/// blocked on a lock another session holds, or one idle in a transaction for
/// over five seconds. A session running a statement, however long, is not
/// stuck. Each is keyed by pid and start time, so the watchdog can tell the
/// same session seen twice from a new one that reused the pid.
fn stuck_sessions(db: &str) -> Vec<String> {
    #[derive(diesel::QueryableByName)]
    struct Stuck {
        #[diesel(sql_type = diesel::sql_types::Text)]
        key: String,
    }
    let Ok(mut admin) = backend::db::establish(&admin_url()) else {
        return Vec::new();
    };
    diesel::sql_query(
        "SELECT pid::text || '@' || backend_start::text AS key FROM pg_stat_activity \
         WHERE datname = $1 AND pid <> pg_backend_pid() \
           AND ((wait_event_type = 'Lock' AND cardinality(pg_blocking_pids(pid)) > 0) \
             OR (state LIKE 'idle in transaction%' \
                 AND state_change < now() - interval '5 seconds'))",
    )
    .bind::<diesel::sql_types::Text, _>(db)
    .load::<Stuck>(&mut admin)
    .map(|rows| rows.into_iter().map(|r| r.key).collect())
    .unwrap_or_default()
}

/// End every session on database `db` but this one.
fn terminate_sessions(db: &str) {
    if let Ok(mut admin) = backend::db::establish(&admin_url()) {
        let _ = diesel::sql_query(
            "SELECT pg_terminate_backend(pid) FROM pg_stat_activity \
             WHERE datname = $1 AND pid <> pg_backend_pid()",
        )
        .bind::<diesel::sql_types::Text, _>(db)
        .execute(&mut admin);
    }
}

/// The sessions on database `db`, one line each: what each waits on, how
/// long its transaction has been open, and its query.
fn sandbox_sessions(db: &str) -> String {
    use diesel::sql_types::Text;
    #[derive(diesel::QueryableByName)]
    struct Session {
        #[diesel(sql_type = Text)]
        line: String,
    }
    let Ok(mut admin) = backend::db::establish(&admin_url()) else {
        return "(could not connect to read pg_stat_activity)".to_string();
    };
    diesel::sql_query(
        "SELECT format('pid %s state=%s wait=%s/%s blocked_by=%s xid=%s open=%s query=%s', \
                pid, state, wait_event_type, wait_event, pg_blocking_pids(pid), backend_xid, \
                date_trunc('millisecond', now() - xact_start), left(query, 160)) AS line \
         FROM pg_stat_activity WHERE datname = $1 ORDER BY xact_start NULLS LAST",
    )
    .bind::<Text, _>(db)
    .load::<Session>(&mut admin)
    .map(|rows| {
        rows.into_iter()
            .map(|r| r.line)
            .collect::<Vec<_>>()
            .join("\n")
    })
    .unwrap_or_else(|e| format!("(could not read pg_stat_activity: {e})"))
}

/// Hash a table's row content for round-trip equality. Uses
/// `string_agg(t::text, ',' ORDER BY ctid)` so equality is
/// row-set-level: same rows, any order. md5 over the
/// concatenated text representation. NULL-safe via COALESCE on
/// the aggregate.
pub fn hash_table(conn: &mut PgConnection, table: &str) -> String {
    use diesel::deserialize::QueryableByName;
    use diesel::sql_types::Text;

    #[derive(QueryableByName)]
    struct HashRow {
        #[diesel(sql_type = Text)]
        hash: String,
    }

    // Two-step: hash inside PG to keep the wire payload tiny,
    // even for tables with thousands of rows.
    let q = format!(
        "SELECT COALESCE(md5(string_agg(t::text, ',' ORDER BY t::text)), 'empty') AS hash \
         FROM \"{table}\" t"
    );
    diesel::sql_query(q)
        .get_result::<HashRow>(conn)
        .unwrap_or_else(|e| panic!("hash_table {table} failed: {e}"))
        .hash
}

/// Count rows in `table`. Convenience wrapper used in basic
/// row-level assertions.
pub fn count_table(conn: &mut PgConnection, table: &str) -> i64 {
    use diesel::deserialize::QueryableByName;
    use diesel::sql_types::BigInt;

    #[derive(QueryableByName)]
    struct CountRow {
        #[diesel(sql_type = BigInt)]
        count: i64,
    }

    let q = format!("SELECT COUNT(*) AS count FROM \"{table}\"");
    diesel::sql_query(q)
        .get_result::<CountRow>(conn)
        .unwrap_or_else(|e| panic!("count_table {table} failed: {e}"))
        .count
}

// ---- Fixture helpers ---------------------------------------

/// Seed a user with a UUID PK. Returns the inserted row.
pub fn insert_user(conn: &mut PgConnection, name: &str) -> backend::models::User {
    use backend::models::NewUser;
    use backend::schema::users;
    let new_user = NewUser {
        uuid: Uuid::new_v4(),
        name: name.to_string(),
        pronouns: None,
        avatar_url: None,
        banner_url: None,
        avatar_thumb: None,
        microsoft_uuid: None,
        mfa_secret: None,
        mfa_secret_kek_id: None,
        mfa_enabled: false,
        // Bootstrap admin: `users.role` column was dropped in the
        // W2 cleanup; platform_admin + the workspace_members row
        // (seeded by the migration backfill) drive the legacy
        // projection.
        platform_role: Some("platform_admin".to_string()),
        claim_reason: Some("fixture".to_string()),
    };
    diesel::insert_into(users::table)
        .values(&new_user)
        .get_result(conn)
        .expect("insert user")
}

/// Seat `user` in `workspace_id` with `role` (an active membership). An API
/// token authenticates only while its holder holds a seat in the workspace it
/// was minted in, so a token fixture for an operator seats them first, as a
/// real install does (the bootstrap admin owns workspace 1).
pub fn seat(conn: &mut PgConnection, workspace_id: i32, user: Uuid, role: &str) {
    diesel::sql_query(
        "INSERT INTO workspace_members (workspace_id, user_uuid, role) VALUES ($1, $2, $3) \
         ON CONFLICT (workspace_id, user_uuid) DO UPDATE SET role = EXCLUDED.role, removed_at = NULL",
    )
    .bind::<diesel::sql_types::Integer, _>(workspace_id)
    .bind::<diesel::sql_types::Uuid, _>(user)
    .bind::<diesel::sql_types::Text, _>(role)
    .execute(conn)
    .expect("seat the user");
}

/// A signed-in session for `user`, as a bearer: for the account routes an API
/// token never reaches (`/api/me/workspaces`, a person's own addresses).
pub fn session_bearer(pool: &TestPool, user: &backend::models::User) -> String {
    let session = backend::repository::active_sessions::create_session(
        &mut pool.get().expect("conn"),
        backend::models::NewActiveSession {
            user_uuid: user.uuid,
            device_name: Some("test-session".into()),
            ip_address: None,
            user_agent: Some("nosdesk-test".into()),
            location: None,
            expires_at: (chrono::Utc::now() + chrono::Duration::hours(1)).naive_utc(),
            oidc_id_token: None,
            confirmed_at: None,
            provider_amr: None,
        },
        backend::models::ProvenBy::Account,
        None,
    )
    .expect("create session");
    backend::utils::jwt::JwtUtils::create_token(user, &session.session_id).expect("mint JWT")
}

/// Mint a full-scope user-bound `api_tokens` row directly. Returns the raw
/// token string for use in the Authorization header.
pub fn mint_api_token(conn: &mut PgConnection, user: &backend::models::User, name: &str) -> String {
    mint_scoped_api_token(conn, user, name, &["full"])
}

/// Mint a user-bound `api_tokens` row with an explicit scope set (e.g.
/// `["tickets:read"]`). Returns the raw token string.
pub fn mint_scoped_api_token(
    conn: &mut PgConnection,
    user: &backend::models::User,
    name: &str,
    scopes: &[&str],
) -> String {
    use backend::models::NewApiToken;
    use backend::repository::api_tokens::{get_token_prefix, hash_token};
    use backend::schema::api_tokens;
    let raw = format!("nsk_test_{}", Uuid::new_v4().simple());
    let new_token = NewApiToken {
        token_hash: hash_token(&raw),
        token_prefix: get_token_prefix(&raw),
        user_uuid: user.uuid,
        name: name.to_string(),
        scopes: Some(scopes.iter().map(|s| Some((*s).to_string())).collect()),
        created_by: user.uuid,
        expires_at: None,
        role_ceiling: None,
        platform_role_ceiling: None,
    };
    diesel::insert_into(api_tokens::table)
        .values(&new_token)
        .execute(conn)
        .expect("insert api_token");
    raw
}

// --- Platform provisioning (EdDSA JWT) test helpers --------------------
//
// The `/api/internal/v1/*` surface authenticates with an EdDSA JWT
// verified by `extractors::PlatformAuth`. These helpers configure the
// process env to trust a throwaway keypair and mint signed tokens, so
// the provisioning integration tests don't need the control plane.

/// Throwaway Ed25519 keypair, for tests only. NOT a production key.
pub const PLATFORM_TEST_PRIV: &str = "-----BEGIN PRIVATE KEY-----\n\
    MC4CAQAwBQYDK2VwBCIEIO6Su/YmjzEi0murpwXB/YjsQHnYIjRqJDJaxagBTQ88\n\
    -----END PRIVATE KEY-----\n";
pub const PLATFORM_TEST_PUB: &str = "-----BEGIN PUBLIC KEY-----\n\
    MCowBQYDK2VwAyEAbQxmQHWB+LZXvtyh54SrZM41ptz/WroW9djdAx1HPZQ=\n\
    -----END PUBLIC KEY-----\n";
pub const PLATFORM_TEST_ISS: &str = "https://control.test";

/// Put the process in hosted mode and configure platform verification
/// against the test keypair. Idempotent (every caller sets the same
/// values), so concurrent tests in one binary don't race on the value.
pub fn enable_platform_auth() {
    std::env::set_var("NOSDESK_DEPLOYMENT_MODE", "hosted");
    std::env::set_var("PLATFORM_PUBLIC_KEY", PLATFORM_TEST_PUB);
    std::env::set_var("PLATFORM_ISSUER", PLATFORM_TEST_ISS);
}

/// Sign a platform JWT with the test private key. `scope` /
/// `exp_offset` (seconds from now; negative = expired) are explicit so
/// tests can exercise the reject paths.
pub fn mint_platform_jwt(scope: &str, exp_offset: i64) -> String {
    use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
    #[derive(serde::Serialize)]
    struct Claims<'a> {
        iss: &'a str,
        scope: &'a str,
        exp: usize,
    }
    let exp = (chrono::Utc::now().timestamp() + exp_offset).max(0) as usize;
    encode(
        &Header::new(Algorithm::EdDSA),
        &Claims {
            iss: PLATFORM_TEST_ISS,
            scope,
            exp,
        },
        &EncodingKey::from_ed_pem(PLATFORM_TEST_PRIV.as_bytes()).expect("encode key"),
    )
    .expect("mint platform jwt")
}

/// Insert a workspaces row with a freshly-generated UUID. Returns
/// the inserted row's id.
pub fn mint_workspace(conn: &mut PgConnection, slug: &str, name: &str) -> i32 {
    use backend::models::NewWorkspace;
    use backend::schema::workspaces;
    let new_ws = NewWorkspace {
        uuid: Uuid::now_v7(),
        slug: slug.to_string(),
        name: name.to_string(),
        seat_limit: None,
    };
    diesel::insert_into(workspaces::table)
        .values(&new_ws)
        .returning(workspaces::id)
        .get_result::<i32>(conn)
        .expect("insert workspace")
}

/// Seed a stock-tracked asset with the Phase E columns set.
/// Exercises NUMERIC(12,3), jsonb attributes, and the generic
/// kind path. Returns the new row's id.
pub fn insert_stock_asset(conn: &mut PgConnection, name: &str) -> i32 {
    use backend::models::NewAsset;
    use backend::schema::assets;
    use bigdecimal::BigDecimal;
    use std::str::FromStr;
    let new = NewAsset {
        name: name.to_string(),
        serial_number: None,
        manufacturer: Some("Acme".to_string()),
        model: Some("Pipe".to_string()),
        location: Some("Warehouse A".to_string()),
        notes: None,
        primary_user_uuid: None,
        purchase_date: None,
        asset_tag: None,
        kind: "generic".to_string(),
        attributes: serde_json::json!({"warranty_status": "Active", "color": "blue"}),
        quantity: Some(BigDecimal::from_str("123.456").unwrap()),
        unit: Some("m".to_string()),
        external_sync_source: None,
        low_stock_threshold: Some(BigDecimal::from_str("10.000").unwrap()),
        created_by: None,
        purchase_cost_minor: None,
        purchase_cost_currency: None,
    };
    diesel::insert_into(assets::table)
        .values(&new)
        .returning(assets::id)
        .get_result(conn)
        .expect("insert asset")
}

/// Seed a backup_jobs row so `create_backup` has something to
/// update on completion. Mirrors what `handlers::backup` does.
pub fn seed_backup_job(conn: &mut backend::db::DbConnection) -> Uuid {
    use backend::models::NewBackupJob;
    use backend::repository::backup as backup_repo;
    backup_repo::create_backup_job(
        conn,
        NewBackupJob {
            job_type: "export".to_string(),
            status: "processing".to_string(),
            include_sensitive: true,
            created_by: None,
        },
    )
    .expect("seed backup_jobs row")
    .id
}

/// Process-wide upload root, set through the legacy `UPLOAD_DIR` name so
/// that fallback stays exercised (`NOSDESK_UPLOAD_DIR` would win over it;
/// this binary leaves it unset). Tests share one root because the env var
/// is global; per-test temp dirs would race each other under `cargo test`'s
/// parallel execution (test A's TempDir Drop would wipe test B's backup
/// file). Each `create_backup` call generates a timestamped filename so
/// backups don't collide. The shared tempdir lives in a `OnceLock` so it
/// cleans up when the test process exits.
pub fn with_upload_dir() {
    static UPLOAD_DIR: OnceLock<tempfile::TempDir> = OnceLock::new();
    let dir = UPLOAD_DIR.get_or_init(|| {
        let d = tempfile::tempdir().expect("tempdir");
        std::env::set_var("UPLOAD_DIR", d.path());
        d
    });
    // Defensive re-set: another test's overwrite would have
    // pointed UPLOAD_DIR somewhere else, leaving the OnceLock
    // path stale. Stamping again on every call is cheap and
    // makes the helper robust to call ordering.
    std::env::set_var("UPLOAD_DIR", dir.path());
}

/// One local storage root for the test binary, installed as the process
/// storage too, so handlers given it and scheduled jobs reading
/// `process_storage()` see the same files. Tests write under their own
/// random names, so sharing it is safe.
pub fn test_storage() -> std::sync::Arc<dyn backend::utils::storage::Storage> {
    use backend::utils::storage::{
        create_storage, process_storage, set_process_storage, StorageConfig,
    };
    static ROOT: OnceLock<tempfile::TempDir> = OnceLock::new();
    ROOT.get_or_init(|| {
        let root = tempfile::tempdir().expect("tempdir");
        set_process_storage(create_storage(StorageConfig::Local {
            base_path: root.path().to_string_lossy().into_owned(),
        }));
        root
    });
    process_storage()
}

/// Resolve a path inside `tests/fixtures/`. Tests use this so
/// `cargo test` invocations don't depend on the current working
/// directory.
pub fn fixture_path(rel: &str) -> std::path::PathBuf {
    let manifest =
        std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is set under `cargo test`");
    std::path::PathBuf::from(manifest)
        .join("tests")
        .join("fixtures")
        .join(rel)
}

// ---- Two-workspace isolation fixture (Border C / C0) -------
//
// Seeds two independent workspaces (A and B), each with its own
// admin + plain member, a webhook subscribed to a shared event
// type, and one installed plugin. The webhook event types
// deliberately OVERLAP across A and B so cross-tenant fan-out
// tests are meaningful: an event raised in A must never reach B's
// subscriber (C1), and vice versa. This is the verification
// substrate for C1 (cross-tenant webhook delivery), C2 (plugin
// event injection), and C3 (API-token role escalation).

/// The event type both workspaces' webhooks subscribe to. Shared
/// on purpose: cross-tenant isolation tests need an A-event that a
/// B-only subscriber would (wrongly) match on event type alone, so
/// the only thing keeping them apart is the workspace predicate.
pub const FIXTURE_WEBHOOK_EVENT: &str = "ticket.created";

/// The event a seeded plugin named `plugin_name` declares in its manifest:
/// one of its own, namespaced to it (`<plugin name>:<event>`), so a plugin
/// event emit with it is accepted (see `plugin_events_as_events`).
pub fn fixture_plugin_event(plugin_name: &str) -> String {
    format!("{plugin_name}:synced")
}

/// One workspace's seeded contents. All ids/uuids are captured so
/// later tests can pin a connection to this workspace and assert
/// what is (and isn't) visible from the other.
#[derive(Debug, Clone)]
pub struct WorkspaceSeed {
    pub workspace_id: i32,
    pub workspace_uuid: Uuid,
    pub slug: String,
    /// Workspace-role `admin` member (NOT a platform super-admin;
    /// `platform_role` is NULL, matching a real workspace admin).
    pub admin_uuid: Uuid,
    /// Workspace-role `member` (plain, non-privileged).
    pub member_uuid: Uuid,
    /// A webhook subscribed to [`FIXTURE_WEBHOOK_EVENT`], enabled.
    pub webhook_id: i32,
    pub webhook_uuid: Uuid,
    /// An installed (active) plugin whose manifest declares
    /// [`WorkspaceSeed::plugin_event`].
    pub plugin_id: i32,
    pub plugin_uuid: Uuid,
    pub plugin_name: String,
}

impl WorkspaceSeed {
    /// The event the seeded plugin declares.
    pub fn plugin_event(&self) -> String {
        fixture_plugin_event(&self.plugin_name)
    }
}

/// A+B, seeded and independent. Pass to isolation assertions.
#[derive(Debug, Clone)]
pub struct TwoWorkspaces {
    pub a: WorkspaceSeed,
    pub b: WorkspaceSeed,
}

/// Insert a plain (non-platform-admin) user. Fixture members are
/// workspace-scoped actors, so `platform_role` stays NULL — the
/// "admin" distinction is the workspace_members.role, not a
/// platform super-admin bit (unlike [`insert_user`], which mints a
/// bootstrap platform admin).
pub fn insert_plain_user(conn: &mut PgConnection, name: &str) -> Uuid {
    use backend::models::NewUser;
    use backend::schema::users;
    // A fixture person is an account, as every person was before contacts,
    // under a legacy reason (as the migration records for people from before
    // kinds), so no row is added that a test would count. Tests of contacts
    // make them with `insert_contact`.
    conn.transaction::<_, diesel::result::Error, _>(|conn| {
        let u: backend::models::User = diesel::insert_into(users::table)
            .values(&NewUser {
                uuid: Uuid::new_v4(),
                name: name.to_string(),
                pronouns: None,
                avatar_url: None,
                banner_url: None,
                avatar_thumb: None,
                microsoft_uuid: None,
                mfa_secret: None,
                mfa_secret_kek_id: None,
                mfa_enabled: false,
                platform_role: None,
                claim_reason: Some("fixture".to_string()),
            })
            .get_result(conn)?;
        Ok(u.uuid)
    })
    .expect("insert plain user")
}

/// A contact of `workspace_id`: one workspace's person, seated there as a
/// requester, with `email` as its mail address there when given.
pub fn insert_contact(
    conn: &mut PgConnection,
    workspace_id: i32,
    name: &str,
    email: Option<&str>,
) -> Uuid {
    diesel::sql_query("SELECT set_config('app.workspace_id', $1, false)")
        .bind::<diesel::sql_types::Text, _>(workspace_id.to_string())
        .execute(conn)
        .expect("pin the workspace");
    let uuid: Uuid = conn
        .transaction::<_, diesel::result::Error, _>(|conn| {
            #[derive(diesel::QueryableByName)]
            struct Made {
                #[diesel(sql_type = diesel::sql_types::Uuid)]
                uuid: Uuid,
            }
            let made: Made = diesel::sql_query(
                "INSERT INTO users (uuid, name) VALUES (gen_random_uuid(), $1) RETURNING uuid",
            )
            .bind::<diesel::sql_types::Text, _>(name)
            .get_result(conn)?;
            diesel::sql_query(
                "INSERT INTO workspace_members (workspace_id, user_uuid, role, accepted_at) \
                 VALUES ($1, $2, 'member', now())",
            )
            .bind::<diesel::sql_types::Integer, _>(workspace_id)
            .bind::<diesel::sql_types::Uuid, _>(made.uuid)
            .execute(conn)?;
            if let Some(email) = email {
                diesel::sql_query(
                    "INSERT INTO person_addresses \
                       (workspace_id, holder, user_uuid, email, kind, is_mail_address) \
                     VALUES ($1, 'person', $2, $3, 'typed', true)",
                )
                .bind::<diesel::sql_types::Integer, _>(workspace_id)
                .bind::<diesel::sql_types::Uuid, _>(made.uuid)
                .bind::<diesel::sql_types::Text, _>(email)
                .execute(conn)?;
            }
            Ok(made.uuid)
        })
        .expect("insert contact");
    diesel::sql_query("SELECT set_config('app.workspace_id', '1', false)")
        .execute(conn)
        .expect("restore the pin");
    uuid
}

/// Seed one workspace end-to-end and return its handle. `label` is
/// woven into the slug/name/plugin so A and B never collide.
pub fn seed_one_workspace(conn: &mut TestPooledConn, label: &str) -> WorkspaceSeed {
    use backend::models::{NewPlugin, NewWorkspace, PluginState};
    use backend::repository::webhooks::create_webhook;
    use backend::repository::workspaces::{add_membership, create_workspace, SeatWriteAuthority};
    use backend::schema::plugins;
    use backend::services::seed::seed_workspace_defaults;
    use backend::sync::actor::ActorContext;
    use backend::sync::session::with_actor_context;

    // Unique suffix so repeated fixture calls in one binary (each on
    // its own sandbox DB, but belt-and-braces) never trip the
    // workspaces.slug UNIQUE / retired-slug guards.
    let suffix = Uuid::new_v4().simple().to_string()[..8].to_string();
    let slug = format!("fixture-{label}-{suffix}");

    // Workspaces + users are global tables (no RLS workspace scope),
    // so they seed on the ambient GUC=1 connection.
    let ws = create_workspace(
        conn,
        &NewWorkspace {
            uuid: Uuid::now_v7(),
            slug: slug.clone(),
            name: format!("Fixture Workspace {label}"),
            seat_limit: None,
        },
    )
    .expect("create workspace");
    assert_ne!(ws.id, 1, "fixture must use a non-bootstrap workspace");

    let admin_uuid = insert_plain_user(conn, &format!("{label} Admin"));
    let member_uuid = insert_plain_user(conn, &format!("{label} Member"));

    // Everything below is workspace-scoped: run pinned to `ws.id` as
    // the workspace admin so the tenant-table `workspace_id` column
    // defaults (driven by the `app.workspace_id` GUC) stamp the right
    // workspace, RLS WITH CHECK passes, and audit triggers attribute
    // the writes. One transaction per workspace.
    let actor = ActorContext::user(admin_uuid, None).with_workspace(ws.id);
    let (webhook_id, webhook_uuid, plugin_id, plugin_uuid, plugin_name) =
        with_actor_context::<_, diesel::result::Error>(conn, &actor, |c| {
            // Usable defaults (workflow states / SLA / categories).
            seed_workspace_defaults(c, Some(admin_uuid))?;

            add_membership(
                c,
                ws.id,
                admin_uuid,
                "admin",
                SeatWriteAuthority::ControlPlane,
            )?;
            add_membership(
                c,
                ws.id,
                member_uuid,
                "member",
                SeatWriteAuthority::ControlPlane,
            )?;

            let webhook = create_webhook(
                c,
                format!("{label} webhook"),
                format!("https://sink.invalid/{label}"),
                format!("secret-{label}"),
                vec![FIXTURE_WEBHOOK_EVENT.to_string()],
                None,
                Some(admin_uuid),
            )?;

            // Insert the plugin row directly: the repository's
            // `create_plugin` demands an `InstallToken`, whose only
            // test constructor is `#[cfg(test)]`-gated inside the
            // crate and thus invisible to this integration-test crate.
            // A direct Insertable insert is the sanctioned test path;
            // `workspace_id` falls to the GUC-driven column default.
            let plugin_name = format!("fixture-plugin-{label}");
            // A manifest that parses (`PluginManifest`), declaring the event
            // an emit is checked against and one component shown to everyone,
            // so any member may use the plugin's endpoints.
            let manifest = serde_json::json!({
                "manifest_version": 1,
                "name": plugin_name,
                "displayName": format!("{label} Fixture Plugin"),
                "version": "1.0.0",
                "engines": { "nosdesk": ">=1.0.0", "plugin_api": "1" },
                "events": [fixture_plugin_event(&plugin_name)],
                "components": {
                    "panel": { "slot": "ticket-sidebar", "entry": "panel.js" }
                },
            });
            let new_plugin = NewPlugin {
                name: plugin_name.clone(),
                display_name: format!("{label} Fixture Plugin"),
                version: "1.0.0".to_string(),
                description: Some("Two-workspace isolation fixture plugin".to_string()),
                manifest,
                state: PluginState::Installed,
                trust_level: "verified".to_string(),
                installed_by: Some(admin_uuid),
                source: "provisioned".to_string(),
                signer_pubkey: None,
                signer_source: None,
                signature_metadata: None,
                icon_svg: None,
                consented_permissions: None,
                consented_at: None,
                consented_by: None,
            };
            let plugin: backend::models::Plugin = diesel::insert_into(plugins::table)
                .values(&new_plugin)
                .get_result(c)?;

            Ok((
                webhook.id,
                webhook.uuid,
                plugin.id,
                plugin.uuid,
                plugin_name,
            ))
        })
        .expect("seed workspace-scoped fixture rows");

    WorkspaceSeed {
        workspace_id: ws.id,
        workspace_uuid: ws.uuid,
        slug,
        admin_uuid,
        member_uuid,
        webhook_id,
        webhook_uuid,
        plugin_id,
        plugin_uuid,
        plugin_name,
    }
}

/// Seed two independent workspaces (A and B) with overlapping
/// webhook/plugin event subscriptions and distinct members. See the
/// module-level fixture comment for intent. Call on a connection
/// from a [`TestDb`] pool.
pub fn seed_two_workspaces(conn: &mut TestPooledConn) -> TwoWorkspaces {
    TwoWorkspaces {
        a: seed_one_workspace(conn, "a"),
        b: seed_one_workspace(conn, "b"),
    }
}

/// Give the pinned workspace a client that no one belongs to, so its sites
/// with no client are staff's alone (location 1.2, decision A8: they reach
/// requesters only while a workspace has no clients). For a test of what a
/// requester outside every client is given, which is no place.
pub fn serve_a_client(conn: &mut backend::db::DbConnection) {
    use backend::repository::places::{clients, PlaceReader};
    clients::create(
        conn,
        &PlaceReader::Staff,
        clients::ClientInput {
            name: "Unrelated client".into(),
            ..Default::default()
        },
    )
    .expect("a client");
}

/// Put `workspace_id`'s SLA back on its default, on, as a workspace upgraded
/// from before the shape has it. A newly seeded workspace starts with SLA
/// off; a test of the SLA engine itself starts here. Removes the choice
/// rather than switching it, so no open ticket is left untimed.
pub fn sla_on(conn: &mut backend::db::DbConnection, workspace_id: i32) {
    use backend::sync::actor::ActorContext;
    use backend::sync::session::with_actor_context;
    let actor = ActorContext::system("test:sla_on").with_workspace(workspace_id);
    with_actor_context::<_, diesel::result::Error>(conn, &actor, |c| {
        diesel::sql_query(
            "DELETE FROM workspace_features WHERE workspace_id = $1 AND feature = 'sla'",
        )
        .bind::<diesel::sql_types::Integer, _>(workspace_id)
        .execute(c)
    })
    .expect("turn SLA on");
}

/// Names of every user table (ordinary + partitioned parent,
/// excluding partition children and Diesel's migration ledger).
/// Match the writer's view from `backup_service::create_backup`.
pub fn user_tables(conn: &mut PgConnection) -> Vec<String> {
    use diesel::deserialize::QueryableByName;
    use diesel::sql_types::Text;

    #[derive(QueryableByName)]
    struct Row {
        #[diesel(sql_type = Text)]
        table_name: String,
    }

    diesel::sql_query(
        "SELECT c.relname AS table_name \
         FROM pg_class c \
         JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE n.nspname = 'public' \
           AND c.relkind IN ('r','p') \
           AND c.relispartition = false \
           AND c.relname <> '__diesel_schema_migrations' \
         ORDER BY c.relname",
    )
    .load::<Row>(conn)
    .expect("list user tables")
    .into_iter()
    .map(|r| r.table_name)
    .collect()
}

/// How long a test waits for the sync feed to serve its newest row.
///
/// The feed serves only rows below the commit horizon, the oldest
/// transaction still open anywhere on the Postgres server, so an open
/// transaction in any database holds back every test's feed. Locally
/// that is usually another suite on the shared dev Postgres (another
/// worktree's `cargo test`), often a finished test's `TestDb` drop:
/// `DROP DATABASE` keeps its transaction open while it waits for the
/// checkpoint it forces, and with many drops at once those queue. It
/// was seen holding the horizon for 17s, past the 10s the polls used to
/// allow. A wait returns as soon as the feed catches up, so the
/// deadline only bounds a real failure, which then names the holder.
pub const FEED_SETTLE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(120);

/// Paces a poll of the sync feed until it serves the action `newest`:
/// call [`FeedWait::pause`] after each poll that falls short. Past
/// [`FEED_SETTLE_TIMEOUT`] it panics, naming the transactions holding
/// the horizon.
pub struct FeedWait {
    newest: i64,
    deadline: std::time::Instant,
}

impl FeedWait {
    pub fn new(newest: i64) -> Self {
        Self {
            newest,
            deadline: std::time::Instant::now() + FEED_SETTLE_TIMEOUT,
        }
    }

    pub async fn pause(&self) {
        self.check_deadline();
        actix_web::rt::time::sleep(Self::INTERVAL).await;
    }

    /// [`Self::pause`] for a test outside an async runtime.
    pub fn pause_blocking(&self) {
        self.check_deadline();
        std::thread::sleep(Self::INTERVAL);
    }

    const INTERVAL: std::time::Duration = std::time::Duration::from_millis(50);

    fn check_deadline(&self) {
        if std::time::Instant::now() >= self.deadline {
            panic!(
                "the feed never reached the newest action ({}) in {:?}; {}",
                self.newest,
                FEED_SETTLE_TIMEOUT,
                horizon_holders()
            );
        }
    }
}

/// The open transactions holding the cluster's commit horizon back, oldest
/// first, as one line each: database, application, state, how long the
/// transaction has been open and its query. The sync feed serves only rows
/// below that horizon, and it spans every database on the server, so a
/// delta that never catches up names its holder here.
pub fn horizon_holders() -> String {
    use diesel::sql_types::Text;
    #[derive(diesel::QueryableByName)]
    struct Holder {
        #[diesel(sql_type = Text)]
        line: String,
    }
    let Ok(mut admin) = backend::db::establish(&admin_url()) else {
        return "(could not connect to read pg_stat_activity)".to_string();
    };
    let rows: Vec<Holder> = diesel::sql_query(
        "SELECT format('xid %s db=%s app=%s state=%s open=%s query=%s', \
                backend_xid, datname, application_name, state, \
                date_trunc('millisecond', now() - xact_start), left(query, 160)) AS line \
         FROM pg_stat_activity WHERE backend_xid IS NOT NULL \
         ORDER BY age(backend_xid) DESC LIMIT 10",
    )
    .load(&mut admin)
    .unwrap_or_default();
    let horizon: Vec<Holder> =
        diesel::sql_query("SELECT pg_snapshot_xmin(pg_current_snapshot())::text AS line")
            .load(&mut admin)
            .unwrap_or_default();
    format!(
        "horizon {}; holders:\n{}",
        horizon.first().map(|h| h.line.as_str()).unwrap_or("?"),
        rows.into_iter()
            .map(|h| h.line)
            .collect::<Vec<_>>()
            .join("\n")
    )
}

/// An import commit's context with no signed-in actor.
pub fn import_ctx() -> backend::services::imports::ImportContext {
    backend::services::imports::ImportContext {
        actor: None,
        job_id: Uuid::new_v4(),
        options: Default::default(),
    }
}

/// An [`import_ctx`] whose actor is a new admin of the bootstrap workspace,
/// for imports whose rows are gated on the importer's role (users).
pub fn workspace_admin_import_ctx(
    conn: &mut TestPooledConn,
) -> backend::services::imports::ImportContext {
    use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
    use backend::sync::actor::ActorContext;
    use backend::sync::session::with_actor_context;
    let admin = insert_plain_user(conn, "Import Admin");
    let pin = ActorContext::user(admin, None).with_workspace(1);
    with_actor_context::<_, diesel::result::Error>(conn, &pin, |c| {
        add_membership(c, 1, admin, "admin", SeatWriteAuthority::ControlPlane)
    })
    .expect("import admin membership");
    backend::services::imports::ImportContext {
        actor: Some(admin),
        job_id: Uuid::new_v4(),
        options: Default::default(),
    }
}

/// How many rows name a contact outside its home workspace, across every
/// user column the contact reference guard covers (`address_user_columns`),
/// seats and workspace-scoped identities. Zero after the contacts migration.
pub fn contacts_named_outside_home(conn: &mut PgConnection) -> i64 {
    #[derive(diesel::QueryableByName)]
    struct N {
        #[diesel(sql_type = diesel::sql_types::BigInt)]
        n: i64,
    }
    use diesel::connection::SimpleConnection;
    conn.batch_execute(
        "CREATE TEMP TABLE IF NOT EXISTS contact_home_breaches (n bigint); \
         TRUNCATE contact_home_breaches; \
         DO $$ \
         DECLARE c record; v_array boolean; v_n bigint; \
         BEGIN \
           FOR c IN SELECT table_name, column_name FROM public.address_user_columns() \
                    UNION ALL SELECT 'workspace_members', 'user_uuid' \
                    UNION ALL SELECT 'user_auth_identities', 'user_uuid' LOOP \
             SELECT a.atttypid = 'uuid[]'::regtype INTO v_array FROM pg_attribute a \
             WHERE a.attrelid = ('public.' || quote_ident(c.table_name))::regclass \
               AND a.attname = c.column_name; \
             IF v_array THEN \
               EXECUTE format('SELECT count(*) FROM public.%I t, unnest(t.%I) x \
                 JOIN public.users u ON u.uuid = x WHERE t.workspace_id IS NOT NULL \
                 AND u.home_workspace_id IS NOT NULL AND u.home_workspace_id <> t.workspace_id', \
                 c.table_name, c.column_name) INTO v_n; \
             ELSE \
               EXECUTE format('SELECT count(*) FROM public.%I t JOIN public.users u ON u.uuid = t.%I \
                 WHERE t.workspace_id IS NOT NULL AND u.home_workspace_id IS NOT NULL \
                 AND u.home_workspace_id <> t.workspace_id', c.table_name, c.column_name) INTO v_n; \
             END IF; \
             INSERT INTO contact_home_breaches VALUES (v_n); \
           END LOOP; \
         END $$;",
    )
    .expect("count contact home breaches");
    diesel::sql_query("SELECT coalesce(sum(n), 0)::bigint AS n FROM contact_home_breaches")
        .get_result::<N>(conn)
        .expect("breaches")
        .n
}

/// Give `user` a local password as setting one does: a contact is promoted
/// in place first (design §3.4, §3.5: a credential is an account event), in
/// the same transaction, so the account's reason exists at commit.
pub fn give_local_password(conn: &mut PgConnection, user: Uuid) {
    conn.transaction::<_, diesel::result::Error, _>(|c| {
        // The account event is the contact's home's (design 3.4).
        diesel::sql_query(
            "SELECT set_config('app.workspace_id', \
             coalesce((SELECT home_workspace_id::text FROM users WHERE uuid = $1), ''), true)",
        )
        .bind::<diesel::sql_types::Uuid, _>(user)
        .execute(c)?;
        diesel::sql_query("SELECT public.address_promote($1, 'credential')")
            .bind::<diesel::sql_types::Uuid, _>(user)
            .execute(c)?;
        diesel::sql_query(
            "INSERT INTO user_auth_identities (user_uuid, provider_type, external_id, password_hash) \
             VALUES ($1, 'local', $1::text, 'x')",
        )
        .bind::<diesel::sql_types::Uuid, _>(user)
        .execute(c)?;
        Ok(())
    })
    .expect("give a local password");
}

/// The person `workspace_id` maps `email` to: its record of the address
/// (design §3.1).
pub fn person_for(conn: &mut PgConnection, workspace_id: i32, email: &str) -> Uuid {
    #[derive(diesel::QueryableByName)]
    struct P {
        #[diesel(sql_type = diesel::sql_types::Uuid)]
        user_uuid: Uuid,
    }
    diesel::sql_query(
        "SELECT user_uuid FROM person_addresses \
         WHERE workspace_id = $1 AND email_key = lower($2) AND user_uuid IS NOT NULL",
    )
    .bind::<diesel::sql_types::Integer, _>(workspace_id)
    .bind::<diesel::sql_types::Text, _>(email)
    .get_result::<P>(conn)
    .expect("the workspace's person for the address")
    .user_uuid
}
