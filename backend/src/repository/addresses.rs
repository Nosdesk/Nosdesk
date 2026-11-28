//! Who an address stands for across the whole deployment, and the one way an
//! account's address gains standing.
//!
//! `user_emails.standing` is `unverified` (the person added it, or something
//! vouched for it in one workspace), `held` (an account's sign-in identifier,
//! not proven by its mailbox) or `proven` (proven by the account's mailbox, or
//! asserted by the control plane). At most one account holds an address as
//! held or proven, in any case: a partial unique index on `email_key`.
//!
//! Standing rises only in the database function `address_claim`, owned by the
//! NOLOGIN role `nosdesk_address_gate`; a trigger refuses every other write
//! that would put a row into held or proven, whatever role the connection
//! runs as. This module is its only caller (a lint holds that), and only an
//! account event calls it: a credential set, a staff seat granted, a link or
//! code the mailbox answered, a deployment-level OIDC login the provider
//! verified, the control plane's assertion. A vouch (a workspace's SSO or
//! directory) and a portal proof never do; they keep setting `is_verified`
//! and `proven_at`, which a workspace's own decisions read.
//!
//! [`resolve_global`] answers "whose account is this address" for sign-in,
//! password reset and projection. The per-workspace resolvers (inbound mail,
//! the request form, imports, directory links) still live in `user_helpers`
//! and `user_emails`.

use diesel::prelude::*;
use diesel::result::{DatabaseErrorInformation, DatabaseErrorKind, Error as DieselError};
use diesel::sql_types::{Array, Text, Uuid as SqlUuid};
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::{User, UserEmail};
use crate::schema::{user_emails, users};

/// The account event a claim comes from. A proof (`Mailbox`, `Oidc`,
/// `ControlPlane`) makes the address `proven`; the others make it `held`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    /// A password or passkey set, by the person or by staff.
    Credential,
    /// A staff seat granted.
    StaffSeat,
    /// A link or code the mailbox answered: a password reset, an invitation,
    /// an address confirmation.
    Mailbox,
    /// A deployment-level OIDC login whose provider verified the address.
    Oidc,
    /// The control plane asserts the address for the account.
    ControlPlane,
}

impl How {
    fn as_str(self) -> &'static str {
        match self {
            Self::Credential => "credential",
            Self::StaffSeat => "staff_seat",
            Self::Mailbox => "mailbox",
            Self::Oidc => "oidc",
            Self::ControlPlane => "control_plane",
        }
    }
}

/// What a claim did, as `address_claim` reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Claim {
    /// Nobody held the address; the account does now.
    Claimed,
    /// The account held it and a proof made it proven.
    Raised,
    /// The account already held it at least this strongly.
    Unchanged,
    /// The control plane asserted it; the other account's held claim was
    /// demoted and logged.
    Outranked,
    /// The account has no row for the address.
    NoRow,
    /// The account is deleted; nothing changed.
    ClaimantDeleted,
    /// The person has no account reason (`address_is_account`): nobody but
    /// an account holds an address, so nothing changed. Not a refusal: a
    /// workspace's own records (`is_verified`, `proven_at`) still apply.
    NotAccount,
    /// Another account holds it, and the event was a credential or a staff
    /// seat (D2). Logged.
    InUse,
    /// Another account holds it, and the event was a proof (D4). Logged.
    NotVerified,
    /// The control plane asserted an address another account has proven.
    /// Logged.
    Conflict,
}

impl Claim {
    fn from_db(outcome: &str) -> Self {
        match outcome {
            "claimed" => Self::Claimed,
            "raised" => Self::Raised,
            "unchanged" => Self::Unchanged,
            "outranked" => Self::Outranked,
            "no_row" => Self::NoRow,
            "claimant_deleted" => Self::ClaimantDeleted,
            "not_account" => Self::NotAccount,
            "in_use" => Self::InUse,
            "conflict" => Self::Conflict,
            _ => Self::NotVerified,
        }
    }

    /// Why the claim was refused, when it was.
    pub fn refusal(self) -> Option<Refusal> {
        match self {
            Self::InUse => Some(Refusal::InUse),
            Self::NotVerified | Self::Conflict | Self::ClaimantDeleted => {
                Some(Refusal::NotVerified)
            }
            _ => None,
        }
    }

    /// The account holds the address (held or proven) after the claim.
    pub fn holds(self) -> bool {
        matches!(
            self,
            Self::Claimed | Self::Raised | Self::Unchanged | Self::Outranked
        )
    }
}

/// A refused claim, as a caller answers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// "Address in use": a staff-set credential or a staff seat on an address
    /// another account holds (D2).
    InUse,
    /// A neutral "couldn't verify": a proof against an address another
    /// account holds (D4). The operator can reassign it.
    NotVerified,
}

impl Refusal {
    fn constraint(self) -> &'static str {
        match self {
            Self::InUse => "address_in_use",
            Self::NotVerified => "address_not_verified",
        }
    }

    fn message(self) -> &'static str {
        match self {
            Self::InUse => "This email address belongs to another account.",
            Self::NotVerified => "This email address couldn't be verified.",
        }
    }
}

/// A refusal carried as a database error, so a writer inside a transaction
/// rolls back and a handler can still tell it apart ([`refusal`]).
#[derive(Debug)]
struct Refused(Refusal);

impl DatabaseErrorInformation for Refused {
    fn message(&self) -> &str {
        self.0.message()
    }
    fn details(&self) -> Option<&str> {
        None
    }
    fn hint(&self) -> Option<&str> {
        None
    }
    fn table_name(&self) -> Option<&str> {
        Some("user_emails")
    }
    fn column_name(&self) -> Option<&str> {
        Some("standing")
    }
    fn constraint_name(&self) -> Option<&str> {
        Some(self.0.constraint())
    }
    fn statement_position(&self) -> Option<i32> {
        None
    }
}

/// The error a refused claim becomes in [`require`].
pub fn refused_error(refusal: Refusal) -> DieselError {
    DieselError::DatabaseError(DatabaseErrorKind::Unknown, Box::new(Refused(refusal)))
}

/// The refusal `err` carries, when it is one [`require`] made.
pub fn refusal(err: &DieselError) -> Option<Refusal> {
    match err {
        DieselError::DatabaseError(_, info) => match info.constraint_name() {
            Some("address_in_use") => Some(Refusal::InUse),
            Some("address_not_verified") => Some(Refusal::NotVerified),
            _ => None,
        },
        _ => None,
    }
}

/// The user-facing text for a refusal.
pub fn refusal_message(refusal: Refusal) -> &'static str {
    refusal.message()
}

/// `claim` as an error when it was refused, for a writer whose whole write
/// must fail with it.
pub fn require(claim: QueryResult<Claim>) -> QueryResult<Claim> {
    let claim = claim?;
    match claim.refusal() {
        Some(r) => Err(refused_error(r)),
        None => Ok(claim),
    }
}

#[derive(QueryableByName)]
struct Outcome {
    #[diesel(sql_type = Text)]
    outcome: String,
}

/// Take the address lock on each of `emails`, in one sorted pass, for the
/// rest of the transaction. An account event that writes several addresses
/// (reconcile) takes them all first, so two such events can't deadlock. A
/// claim takes its own address's lock again, which is a no-op for the holder.
// sync-audit-only: an advisory lock, no row written
pub fn lock(conn: &mut DbConnection, emails: &[&str]) -> QueryResult<()> {
    if emails.is_empty() {
        return Ok(());
    }
    let emails: Vec<String> = emails.iter().map(|e| e.to_string()).collect();
    diesel::sql_query("SELECT 'locked' AS outcome FROM (SELECT public.address_lock($1)) AS l")
        .bind::<Array<Text>, _>(emails)
        .get_result::<Outcome>(conn)
        .map(|_| ())
}

/// Claim `email`, one of `user`'s own addresses, for an account event. The
/// only call of `address_claim`.
// sync-audit-only: user_emails has no sync aggregate; the refusals and demotions it settles go to address_claim_log
pub fn claim(conn: &mut DbConnection, user: Uuid, email: &str, how: How) -> QueryResult<Claim> {
    let row = diesel::sql_query("SELECT public.address_claim($1, $2, $3) AS outcome")
        .bind::<SqlUuid, _>(user)
        .bind::<Text, _>(email)
        .bind::<Text, _>(how.as_str())
        .get_result::<Outcome>(conn)?;
    let claim = Claim::from_db(&row.outcome);
    if claim.refusal().is_some() {
        tracing::warn!(user_uuid = %user, outcome = row.outcome.as_str(), "address claim refused for an account event ({})", how.as_str());
    } else if claim == Claim::Outranked {
        tracing::warn!(user_uuid = %user, "address claim outranked another account's held claim");
    }
    Ok(claim)
}

/// [`claim`] on `user`'s primary address; [`Claim::NoRow`] when it has none.
// sync-audit-only: see claim
pub fn claim_primary(conn: &mut DbConnection, user: Uuid, how: How) -> QueryResult<Claim> {
    match crate::repository::user_helpers::get_primary_email(&user, conn) {
        Some(email) => claim(conn, user, &email, how),
        None => Ok(Claim::NoRow),
    }
}

/// How a staff seat grant answers when another account holds the person's
/// address (D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeatClaim {
    /// Someone granting it can be answered: refuse the grant as "address in
    /// use".
    Refuse,
    /// Nobody to answer (an import, a directory's role mapping, the control
    /// plane's projection, which claims the address its own way next): grant
    /// the seat anyway, leave the address unverified, and keep the refusal in
    /// the claim log.
    LogAndGrant,
}

/// A staff seat granted to `user` as `role`, already written: claim their
/// primary address, held. Nothing for a requester seat. Called by the seat
/// writers in `repository::workspaces`, so every path that grants owner,
/// admin or agent claims.
// sync-audit-only: see claim
pub fn claim_staff_seat(
    conn: &mut DbConnection,
    user: Uuid,
    role: &str,
    on_refusal: SeatClaim,
) -> QueryResult<()> {
    if !crate::repository::workspaces::admits_agent_surface(role) {
        return Ok(());
    }
    let claim = claim_primary(conn, user, How::StaffSeat);
    match on_refusal {
        SeatClaim::Refuse => require(claim).map(|_| ()),
        SeatClaim::LogAndGrant => claim.map(|_| ()),
    }
}

/// A refusal as the person setting their own credential sees it: the neutral
/// "couldn't verify", never "belongs to another account" (D2's text is for
/// staff setting someone else's). Any other error passes through.
pub fn as_own_credential(err: DieselError) -> DieselError {
    match refusal(&err) {
        Some(Refusal::InUse) => refused_error(Refusal::NotVerified),
        _ => err,
    }
}

/// Whether `user` has a credential of their own: a local password or a
/// passkey.
pub fn has_credential(conn: &mut DbConnection, user: Uuid) -> QueryResult<bool> {
    use crate::schema::{passkey_credentials, user_auth_identities};
    let passwords: i64 = user_auth_identities::table
        .filter(user_auth_identities::user_uuid.eq(user))
        .filter(user_auth_identities::provider_type.eq("local"))
        .filter(user_auth_identities::workspace_id.is_null())
        .filter(user_auth_identities::password_hash.is_not_null())
        .count()
        .get_result(conn)?;
    if passwords > 0 {
        return Ok(true);
    }
    let passkeys: i64 = passkey_credentials::table
        .filter(passkey_credentials::user_uuid.eq(user))
        .count()
        .get_result(conn)?;
    Ok(passkeys > 0)
}

/// The address a reset or invitation link proves when it completes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenAddress {
    /// The address the link was mailed to, still one of the account's rows
    /// (its exact text).
    Bound(String),
    /// The link names an address the account no longer has: it proves
    /// nothing about the account's addresses now, and is answered neutrally.
    Gone,
}

/// The address `user`'s token proves: the `address` its metadata recorded
/// when it was mailed, compared with the account's rows in SQL's fold, or for
/// a token minted before tokens recorded it, the account's primary address.
/// `None` when there is neither.
pub fn token_address(
    conn: &mut DbConnection,
    user: Uuid,
    metadata: Option<&serde_json::Value>,
) -> QueryResult<Option<TokenAddress>> {
    let recorded = metadata
        .and_then(|m| m.get("address"))
        .and_then(serde_json::Value::as_str);
    match recorded {
        Some(address) => Ok(Some(
            user_emails::table
                .filter(user_emails::user_uuid.eq(user))
                .filter(user_emails::email_key.eq(lower(address.trim())))
                .select(user_emails::email)
                .first::<String>(conn)
                .optional()?
                .map_or(TokenAddress::Gone, TokenAddress::Bound),
        )),
        None => Ok(
            crate::repository::user_helpers::get_primary_email(&user, conn)
                .map(TokenAddress::Bound),
        ),
    }
}

/// The address a token's link will prove, read before the token is spent,
/// for the address lock that comes first.
pub fn token_lock_address(
    conn: &mut DbConnection,
    user: Uuid,
    metadata: Option<&serde_json::Value>,
) -> Option<String> {
    metadata
        .and_then(|m| m.get("address"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
        .or_else(|| crate::repository::user_helpers::get_primary_email(&user, conn))
}

/// An address's global trusted holder, with the row it holds it by.
#[derive(Debug)]
pub struct GlobalHolder {
    pub user: User,
    pub address: UserEmail,
}

diesel::define_sql_function! {
    /// Postgres's `lower`, the fold `email_key` is generated with. Every
    /// comparison with a key folds in SQL on both sides, never with Rust's
    /// `to_lowercase` (which folds a final sigma differently).
    fn lower(x: Text) -> Text;
}

/// `resolve(Global)`: the live account holding `email` as held or proven,
/// compared case-insensitively. At most one can (the partial unique index).
/// For sign-in, password reset and the control plane's projection.
pub fn resolve_global(conn: &mut DbConnection, email: &str) -> QueryResult<Option<GlobalHolder>> {
    resolve_with(conn, email, &["held", "proven"])
}

/// The account signing in as `email`: [`resolve_global`]'s holder, else
/// `NotFound`. Any held or proven address of the account signs it in, not
/// only its primary one.
pub fn sign_in_account(conn: &mut DbConnection, email: &str) -> QueryResult<User> {
    resolve_global(conn, email)?
        .map(|holder| holder.user)
        .ok_or(DieselError::NotFound)
}

/// [`resolve_global`], limited to a `proven` holder: the only account the
/// control plane's projection links a new identity onto.
pub fn resolve_global_proven(
    conn: &mut DbConnection,
    email: &str,
) -> QueryResult<Option<GlobalHolder>> {
    resolve_with(conn, email, &["proven"])
}

fn resolve_with(
    conn: &mut DbConnection,
    email: &str,
    standings: &[&str],
) -> QueryResult<Option<GlobalHolder>> {
    if email.trim().is_empty() {
        return Ok(None);
    }
    Ok(user_emails::table
        .inner_join(users::table.on(users::uuid.eq(user_emails::user_uuid)))
        .filter(user_emails::email_key.eq(lower(email.trim())))
        .filter(user_emails::standing.eq_any(standings))
        .filter(users::deleted_at.is_null())
        .select((users::all_columns, user_emails::all_columns))
        .first::<(User, UserEmail)>(conn)
        .optional()?
        .map(|(user, address)| GlobalHolder { user, address }))
}

/// The one live account holding `email` as its primary address, compared
/// case-insensitively, when no account holds it as held or proven and no
/// second account holds it as a primary. Slice 1a's stand-in for 1b's
/// `resolve(W)` contact lookup, for password reset (a passwordless requester
/// sets a first password by "forgot password") and a deployment's own
/// sign-in provider linking onto an account it hasn't seen yet.
/// The control plane's projection uses it only through [`contact_in`].
pub fn sole_primary_holder(conn: &mut DbConnection, email: &str) -> QueryResult<Option<User>> {
    if email.trim().is_empty() {
        return Ok(None);
    }
    let rows: Vec<(UserEmail, Option<chrono::DateTime<chrono::Utc>>)> = user_emails::table
        .inner_join(users::table.on(users::uuid.eq(user_emails::user_uuid)))
        .filter(user_emails::email_key.eq(lower(email.trim())))
        .select((user_emails::all_columns, users::deleted_at))
        .load(conn)?;
    if rows.iter().any(|(row, _)| row.standing != "unverified") {
        return Ok(None);
    }
    let mut primaries = rows
        .iter()
        .filter(|(row, deleted)| row.is_primary && deleted.is_none())
        .map(|(row, _)| row.user_uuid)
        .collect::<Vec<_>>();
    primaries.dedup();
    match primaries.as_slice() {
        [only] => crate::repository::users::find_active_by_uuid(only, conn).map(Some),
        _ => Ok(None),
    }
}

/// Who a password reset or an operator command for `email` reaches: the
/// global holder, else [`sole_primary_holder`].
pub fn resolve_for_recovery(conn: &mut DbConnection, email: &str) -> QueryResult<Option<User>> {
    if let Some(holder) = resolve_global(conn, email)? {
        return Ok(Some(holder.user));
    }
    sole_primary_holder(conn, email)
}

/// Whether `user` is an account by the reasons slice 1a derives from today's
/// tables (Query 2's): a global identity other than a Graph-written
/// `microsoft` one, a local password, a passkey, a platform role, or a staff
/// seat in any workspace, current or removed. Everyone else is what slice 1b
/// calls a contact. The database's `address_is_account`, which
/// `address_claim` itself checks, so there is one definition.
// sync-audit-only: read-only (calls the address_is_account SQL function)
pub fn is_account(conn: &mut DbConnection, user: &User) -> QueryResult<bool> {
    #[derive(QueryableByName)]
    struct Is {
        #[diesel(sql_type = diesel::sql_types::Bool)]
        account: bool,
    }
    diesel::sql_query("SELECT public.address_is_account($1) AS account")
        .bind::<SqlUuid, _>(user.uuid)
        .get_result::<Is>(conn)
        .map(|r| r.account)
}

/// Design 3.4 projection step 3 on today's tables: the contact `workspace_id`
/// maps `email` to, which the control plane's projection into that workspace
/// promotes in place and links. It is the one live user holding `email` as
/// its primary when nobody holds it as held or proven
/// ([`sole_primary_holder`]), with no account reason ([`is_account`]) and
/// seat rows in `workspace_id` alone (at least one there, none elsewhere,
/// removed seats counted). Anyone else stays out of reach of the projection,
/// which links onto a `proven` holder only.
pub fn contact_in(
    conn: &mut DbConnection,
    workspace_id: i32,
    email: &str,
) -> QueryResult<Option<User>> {
    let Some(user) = sole_primary_holder(conn, email)? else {
        return Ok(None);
    };
    if is_account(conn, &user)? {
        return Ok(None);
    }
    let seats = crate::repository::workspaces::seat_rows_of_user(conn, user.uuid)?;
    if seats.is_empty() || seats.iter().any(|(ws, _)| *ws != workspace_id) {
        return Ok(None);
    }
    Ok(Some(user))
}

/// Whether another live or deleted account holds `email`'s exact text, which
/// the exact `UNIQUE(email)` gives to one row only. Slice 1a can't move that
/// row, so a claim for a different account stops here.
pub fn exact_text_elsewhere(conn: &mut DbConnection, user: Uuid, email: &str) -> QueryResult<bool> {
    let n: i64 = user_emails::table
        .filter(user_emails::email.eq(email))
        .filter(user_emails::user_uuid.ne(user))
        .count()
        .get_result(conn)?;
    Ok(n > 0)
}

/// Log a claim the caller couldn't make at all (the address's exact text is
/// another account's row), beside the refusals `address_claim` logs.
/// `claimant` is `None` for an account not created because of it (a
/// projection that can't link and can't create).
// sync-audit-only: writes the address claim log, which nothing syncs
pub fn log_blocked(
    conn: &mut DbConnection,
    claimant: Option<Uuid>,
    email: &str,
    how: How,
    detail: &str,
) -> QueryResult<()> {
    let holder: Option<Uuid> = user_emails::table
        .filter(user_emails::email.eq(email))
        .filter(user_emails::user_uuid.ne(claimant.unwrap_or_else(Uuid::nil)))
        .select(user_emails::user_uuid)
        .first(conn)
        .optional()?;
    tracing::warn!(outcome = "blocked", "address claim blocked for an account event ({}): another account's row holds the exact address", how.as_str());
    log_entry(conn, claimant, holder, email, how, "blocked", detail)
}

/// Log a refusal whose claim was rolled back with the write it came from (a
/// password the reset or invitation couldn't keep), so the operator still
/// sees it: `outcome` against the address's trusted holder.
// sync-audit-only: writes the address claim log, which nothing syncs
pub fn log_refused(
    conn: &mut DbConnection,
    claimant: Uuid,
    email: &str,
    how: How,
    refusal: Refusal,
) -> QueryResult<()> {
    let holder = resolve_global(conn, email)?.map(|h| h.user.uuid);
    let (outcome, detail) = match refusal {
        Refusal::InUse => ("in_use", "another account holds this address"),
        Refusal::NotVerified => (
            "not_verified",
            "another account holds this address; the operator can reassign it to the account that proved it",
        ),
    };
    log_entry(conn, Some(claimant), holder, email, how, outcome, detail)
}

/// Log a contact the control plane's projection promoted in place and linked
/// ([`contact_in`]).
// sync-audit-only: writes the address claim log, which nothing syncs
pub fn log_promoted_contact(
    conn: &mut DbConnection,
    contact: Uuid,
    email: &str,
    workspace_id: i32,
) -> QueryResult<()> {
    tracing::info!(user_uuid = %contact, workspace_id, outcome = "promoted_contact", "control plane projection promoted the workspace's contact in place");
    log_entry(
        conn,
        Some(contact),
        Some(contact),
        email,
        How::ControlPlane,
        "promoted_contact",
        &format!(
            "the control plane projected the address into workspace {workspace_id}, whose contact held it; the contact was linked and became the account"
        ),
    )
}

fn log_entry(
    conn: &mut DbConnection,
    claimant: Option<Uuid>,
    holder: Option<Uuid>,
    email: &str,
    how: How,
    outcome: &str,
    detail: &str,
) -> QueryResult<()> {
    use crate::schema::address_claim_log;
    diesel::insert_into(address_claim_log::table)
        .values((
            address_claim_log::email_key.eq(lower(email.trim())),
            address_claim_log::claimant_uuid.eq(claimant),
            address_claim_log::holder_uuid.eq(holder),
            address_claim_log::how.eq(how.as_str()),
            address_claim_log::outcome.eq(outcome),
            address_claim_log::detail.eq(detail),
        ))
        .execute(conn)
        .map(|_| ())
}

/// The address migration's review log, as (action, rows), for the startup
/// summary, with the newest row's id.
pub fn migration_review_counts(conn: &mut DbConnection) -> QueryResult<(Vec<(String, i64)>, i64)> {
    use crate::schema::address_migration_review;
    use diesel::dsl::{count_star, max};
    let counts = address_migration_review::table
        .group_by(address_migration_review::action)
        .select((address_migration_review::action, count_star()))
        .order(address_migration_review::action.asc())
        .load(conn)?;
    let newest: Option<i64> = address_migration_review::table
        .select(max(address_migration_review::id))
        .first(conn)?;
    Ok((counts, newest.unwrap_or(0)))
}

/// The `system_meta` key holding the newest review row a boot has reported.
const REVIEW_SEEN_KEY: &str = "address_migration_review_seen_id";

/// Whether the review log has rows newer than the last boot reported, and
/// record that this boot has seen up to `newest`. Best effort: a mark that
/// can't be read counts as unseen, one that can't be written is retried next
/// boot.
// sync-audit-only: system bookkeeping in system_meta, which nothing syncs
pub fn review_rows_unseen(conn: &mut DbConnection, newest: i64) -> bool {
    let seen = crate::sync::system_meta::get(conn, REVIEW_SEEN_KEY)
        .ok()
        .flatten()
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    if newest > seen {
        let _ = crate::sync::system_meta::put(conn, REVIEW_SEEN_KEY, &serde_json::json!(newest));
        return true;
    }
    false
}
