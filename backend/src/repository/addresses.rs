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
//! directory) and a proof in a workspace (a portal link or code, a request
//! confirmation) never do: they raise that workspace's trust in its own row
//! for the address ([`raise_trust`], [`prove_here`]), which its decisions
//! read.
//!
//! [`resolve_global`] answers "whose account is this address" for sign-in,
//! password reset and projection. Everything a workspace decides, it decides
//! from its own records ([`resolve`], [`resolve_inbound`], [`ensure_contact`],
//! [`mail_address`]), in the second half of this module: contacts, accounts
//! and `person_addresses` (design slice 1b). A lint keeps every other file
//! off `user_emails`, `person_addresses` and `absorb_pending`.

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
    let primary: Option<String> = user_emails::table
        .filter(user_emails::user_uuid.eq(user))
        .filter(user_emails::is_primary.eq(true))
        .select(user_emails::email)
        .first(conn)
        .optional()?;
    match primary {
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

/// [`claim_staff_seat`] for `user`'s current role in `workspace_id`, after a
/// writer that loads seats generically (a workspace import).
// sync-audit-only: see claim
pub fn claim_staff_seat_in(
    conn: &mut DbConnection,
    workspace_id: i32,
    user: Uuid,
    on_refusal: SeatClaim,
) -> QueryResult<()> {
    match crate::repository::workspaces::get_membership_role(conn, workspace_id, user)? {
        Some(role) => claim_staff_seat(conn, user, &role, on_refusal),
        None => Ok(()),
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
        Some(address) => {
            let home: Option<Option<i32>> = users::table
                .find(user)
                .select(users::home_workspace_id)
                .first(conn)
                .optional()?;
            let found = match home.flatten() {
                // A contact's addresses are its home's.
                Some(home) => person_addresses::table
                    .filter(person_addresses::workspace_id.eq(home))
                    .filter(person_addresses::user_uuid.eq(user))
                    .filter(person_addresses::email_key.eq(lower(address.trim())))
                    .select(person_addresses::email)
                    .first::<String>(conn)
                    .optional()?,
                None => user_emails::table
                    .filter(user_emails::user_uuid.eq(user))
                    .filter(user_emails::email_key.eq(lower(address.trim())))
                    .select(user_emails::email)
                    .first::<String>(conn)
                    .optional()?,
            };
            Ok(Some(found.map_or(TokenAddress::Gone, TokenAddress::Bound)))
        }
        None => Ok(own_address(conn, user)
            .ok()
            .flatten()
            .map(TokenAddress::Bound)),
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
        .or_else(|| own_address(conn, user).ok().flatten())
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

/// Who a password reset or an operator command for `email` reaches: the
/// person `workspace_id` maps it to when asked on a workspace's host (a
/// contact resetting is promoted when the reset completes), else the
/// address's global holder.
pub fn resolve_for_recovery(
    conn: &mut DbConnection,
    workspace_id: Option<i32>,
    email: &str,
) -> QueryResult<Option<User>> {
    if let Some(ws) = workspace_id {
        if let Some(user) = resolve(conn, ws, email)?.and_then(Party::into_person) {
            return Ok(Some(user));
        }
    }
    Ok(resolve_global(conn, email)?.map(|h| h.user))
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

// sync-audit-only: writes the address claim log, which nothing syncs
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

// =====================================================================
// Contacts, accounts and what a workspace knows (slice 1b)
// =====================================================================
//
// Every person is a contact (one workspace's, `users.home_workspace_id`) or
// an account (`users.claimed_at`). A workspace's knowledge of an address is
// its `person_addresses` row: one party per address there, a person or the
// workspace itself (`ours`), with a trust earned there and at most one mail
// address per person. The database holds the rules (kinds, homes, the one
// party, an account's own address mirrored into each workspace it is seated
// in, the interim move); this module is the one place that reads and writes
// those rows, and a lint keeps every other file off `user_emails` and
// `person_addresses`.

use std::collections::HashMap;

use crate::models::PersonAddress;
use crate::schema::{absorb_pending, person_addresses, workspace_members};

/// Run `f` with `workspace_id` pinned, in a savepoint, then put the caller's
/// pin back: the workspace's rows are read and written under its own row
/// security whatever the connection was pinned to.
fn in_workspace<T>(
    conn: &mut DbConnection,
    workspace_id: i32,
    f: impl FnOnce(&mut DbConnection) -> QueryResult<T>,
) -> QueryResult<T> {
    conn.transaction(|conn| crate::sync::session::with_workspace_pinned(conn, workspace_id, f))
}

/// Whether `user` is an account (not a contact). The kind is stored, so this
/// is the one definition `address_claim` also reads.
pub fn is_account(user: &User) -> bool {
    !user.is_contact()
}

/// Who an address stands for in one workspace.
#[derive(Debug, Clone)]
pub enum Party {
    /// One of the workspace's people, by `row`.
    Person { user: User, row: PersonAddress },
    /// One of the workspace's own addresses (a channel's mailbox, its sending
    /// identity): never a participant and never a mail address.
    Ours(PersonAddress),
}

impl Party {
    /// The person, when the address is one.
    pub fn person(&self) -> Option<&User> {
        match self {
            Self::Person { user, .. } => Some(user),
            Self::Ours(_) => None,
        }
    }

    pub fn into_person(self) -> Option<User> {
        match self {
            Self::Person { user, .. } => Some(user),
            Self::Ours(_) => None,
        }
    }

    /// The row the address resolved through.
    pub fn row(&self) -> &PersonAddress {
        match self {
            Self::Person { row, .. } | Self::Ours(row) => row,
        }
    }

    /// Whether the address stands for someone whose identity is worth
    /// claiming in this workspace: an account, or a contact whose address the
    /// workspace has proven or vouched for.
    pub fn is_trusted(&self) -> bool {
        match self {
            Self::Person { user, row } => is_account(user) || row.trust != TRUST_NONE,
            Self::Ours(_) => false,
        }
    }
}

/// How a workspace came to know an address (`person_addresses.kind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recorded {
    /// Recorded by the workspace's staff, its request form, inbound mail or
    /// an import.
    Typed,
    /// From the workspace's SSO, Graph or LDAP.
    Directory,
}

impl Recorded {
    fn kind(self) -> &'static str {
        match self {
            Self::Typed => "typed",
            Self::Directory => "directory",
        }
    }
}

/// Trust a workspace has earned in an address (`person_addresses.trust`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Trust {
    None,
    /// The workspace's SSO or directory vouched for it.
    Vouched,
    /// The mailbox answered a link or code in the workspace.
    ProvenHere,
    /// The account's own address, proven by its mailbox.
    OwnProven,
}

const TRUST_NONE: &str = "none";

impl Trust {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => TRUST_NONE,
            Self::Vouched => "vouched",
            Self::ProvenHere => "proven_here",
            Self::OwnProven => "own_proven",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "vouched" => Self::Vouched,
            "proven_here" => Self::ProvenHere,
            "own_proven" => Self::OwnProven,
            _ => Self::None,
        }
    }
}

/// `emails` trimmed and folded as SQL's `lower` folds them, the fold
/// `email_key` is generated with.
// sync-audit-only: a read (SQL folds the strings), no row written
pub fn fold(conn: &mut DbConnection, emails: &[String]) -> QueryResult<Vec<String>> {
    #[derive(QueryableByName)]
    struct Key {
        #[diesel(sql_type = Text)]
        k: String,
    }
    if emails.is_empty() {
        return Ok(Vec::new());
    }
    let trimmed: Vec<String> = emails.iter().map(|e| e.trim().to_string()).collect();
    Ok(
        diesel::sql_query("SELECT lower(x) AS k FROM unnest($1::text[]) AS x")
            .bind::<Array<Text>, _>(trimmed)
            .load::<Key>(conn)?
            .into_iter()
            .map(|k| k.k)
            .collect(),
    )
}

/// The row for `email` in `workspace_id`, whoever holds it, live or not.
fn row_for(
    conn: &mut DbConnection,
    workspace_id: i32,
    email: &str,
) -> QueryResult<Option<PersonAddress>> {
    in_workspace(conn, workspace_id, |conn| {
        if email.trim().is_empty() {
            return Ok(None);
        }
        person_addresses::table
            .filter(person_addresses::workspace_id.eq(workspace_id))
            .filter(person_addresses::email_key.eq(lower(email.trim())))
            .select(PersonAddress::as_select())
            .first(conn)
            .optional()
    })
}

/// `resolve(W)`: who `email` stands for in `workspace_id`, from that
/// workspace's records alone, compared case-insensitively. A deleted
/// person's row stands for nobody. The workspace is named explicitly, so the
/// answer is the same whatever the connection is pinned to.
pub fn resolve(
    conn: &mut DbConnection,
    workspace_id: i32,
    email: &str,
) -> QueryResult<Option<Party>> {
    let Some(row) = row_for(conn, workspace_id, email)? else {
        return Ok(None);
    };
    match row.user_uuid {
        None => Ok(Some(Party::Ours(row))),
        Some(uuid) => {
            let user: User = users::table.find(uuid).first(conn)?;
            if user.deleted_at.is_some() {
                return Ok(None);
            }
            Ok(Some(Party::Person { user, row }))
        }
    }
}

/// [`resolve`] for many addresses at once, keyed by `lower(email)` as SQL
/// folds it. Addresses nobody holds are absent.
pub fn resolve_many(
    conn: &mut DbConnection,
    workspace_id: i32,
    emails: &[String],
) -> QueryResult<HashMap<String, Party>> {
    in_workspace(conn, workspace_id, |conn| {
        if emails.is_empty() {
            return Ok(HashMap::new());
        }
        let keys = fold(conn, emails)?;
        let rows: Vec<PersonAddress> = person_addresses::table
            .filter(person_addresses::workspace_id.eq(workspace_id))
            .filter(person_addresses::email_key.eq_any(&keys))
            .select(PersonAddress::as_select())
            .load(conn)?;
        let uuids: Vec<Uuid> = rows.iter().filter_map(|r| r.user_uuid).collect();
        let people: HashMap<Uuid, User> = users::table
            .filter(users::uuid.eq_any(&uuids))
            .filter(users::deleted_at.is_null())
            .load::<User>(conn)?
            .into_iter()
            .map(|u| (u.uuid, u))
            .collect();
        let mut out = HashMap::new();
        for row in rows {
            let key = row.email_key.clone();
            match row.user_uuid {
                None => {
                    out.insert(key, Party::Ours(row));
                }
                Some(uuid) => {
                    if let Some(user) = people.get(&uuid).cloned() {
                        out.insert(key, Party::Person { user, row });
                    }
                }
            }
        }
        Ok(out)
    })
}

/// Inbound attribution (D8): who mail From `email` in `workspace_id` is
/// from. The workspace's records first; when they hold nothing, an account
/// that is one of the workspace's people (an active seat there) and has
/// proven `email` as its own. That second step runs only here, at lookup, and
/// is never listed, so the workspace learns an alias only when its owner
/// sends from it.
pub fn resolve_inbound(
    conn: &mut DbConnection,
    workspace_id: i32,
    email: &str,
) -> QueryResult<Option<Party>> {
    if let Some(party) = resolve(conn, workspace_id, email)? {
        return Ok(Some(party));
    }
    let Some(holder) = resolve_global_proven(conn, email)? else {
        return Ok(None);
    };
    let seated: i64 = workspace_members::table
        .filter(workspace_members::workspace_id.eq(workspace_id))
        .filter(workspace_members::user_uuid.eq(holder.user.uuid))
        .filter(workspace_members::removed_at.is_null())
        .count()
        .get_result(conn)?;
    if seated == 0 {
        return Ok(None);
    }
    // The account's own row stands in for the workspace's: trusted, never a
    // mail address of anyone else.
    let row = PersonAddress {
        id: 0,
        workspace_id,
        holder: "person".to_string(),
        user_uuid: Some(holder.user.uuid),
        email: holder.address.email.clone(),
        email_key: holder.address.email_key.clone(),
        kind: "own".to_string(),
        trust: Trust::OwnProven.as_str().to_string(),
        is_mail_address: false,
        added_by: None,
        source: Some("account".to_string()),
        created_at: holder.address.created_at.and_utc(),
        updated_at: holder.address.updated_at.and_utc(),
    };
    Ok(Some(Party::Person {
        user: holder.user,
        row,
    }))
}

/// The people whose mail reads another person's in `workspace_id`: a contact
/// with a pending absorb reads its account's (design 3.7).
fn mail_redirects(
    conn: &mut DbConnection,
    workspace_id: i32,
    people: &[Uuid],
) -> QueryResult<HashMap<Uuid, Uuid>> {
    in_workspace(conn, workspace_id, |conn| {
        Ok(absorb_pending::table
            .filter(absorb_pending::workspace_id.eq(workspace_id))
            .filter(absorb_pending::contact_uuid.eq_any(people))
            .select((absorb_pending::contact_uuid, absorb_pending::account_uuid))
            .load::<(Uuid, Uuid)>(conn)?
            .into_iter()
            .collect())
    })
}

/// `mail_address(W, person)`: where `workspace_id` writes to `person`, the
/// person's mail address row there. Every reader that mails or shows a
/// person's address in a workspace asks this.
pub fn mail_address(
    conn: &mut DbConnection,
    workspace_id: i32,
    person: Uuid,
) -> QueryResult<Option<String>> {
    Ok(mail_addresses(conn, workspace_id, &[person])?.remove(&person))
}

/// [`mail_address`] for many people at once. People with none are absent.
pub fn mail_addresses(
    conn: &mut DbConnection,
    workspace_id: i32,
    people: &[Uuid],
) -> QueryResult<HashMap<Uuid, String>> {
    in_workspace(conn, workspace_id, |conn| {
        if people.is_empty() {
            return Ok(HashMap::new());
        }
        let redirects = mail_redirects(conn, workspace_id, people)?;
        let mut wanted: Vec<Uuid> = people.to_vec();
        wanted.extend(redirects.values().copied());
        wanted.sort();
        wanted.dedup();
        let rows: HashMap<Uuid, String> = person_addresses::table
            .filter(person_addresses::workspace_id.eq(workspace_id))
            .filter(person_addresses::user_uuid.eq_any(&wanted))
            .filter(person_addresses::is_mail_address.eq(true))
            .select((person_addresses::user_uuid, person_addresses::email))
            .load::<(Option<Uuid>, String)>(conn)?
            .into_iter()
            .filter_map(|(u, e)| u.map(|u| (u, e)))
            .collect();
        Ok(people
            .iter()
            .filter_map(|p| {
                let source = redirects.get(p).unwrap_or(p);
                rows.get(source).map(|e| (*p, e.clone()))
            })
            .collect())
    })
}

/// [`mail_addresses`] in the workspace the connection is pinned to; empty
/// when nothing is pinned. For a writer that already runs pinned and names no
/// workspace of its own.
pub fn mail_addresses_here(
    conn: &mut DbConnection,
    people: &[Uuid],
) -> QueryResult<HashMap<Uuid, String>> {
    match crate::sync::session::current_workspace_id(conn)? {
        Some(ws) => mail_addresses(conn, ws, people),
        None => Ok(HashMap::new()),
    }
}

/// [`mail_address`] in the workspace the connection is pinned to.
pub fn mail_address_here(conn: &mut DbConnection, person: Uuid) -> QueryResult<Option<String>> {
    Ok(mail_addresses_here(conn, &[person])?.remove(&person))
}

/// The person's own address outside any workspace: an account's primary
/// address, or a contact's mail address at home. For what belongs to the
/// person rather than to a workspace: their own sign-in, reset and account
/// mail, their own profile page.
pub fn own_address(conn: &mut DbConnection, person: Uuid) -> QueryResult<Option<String>> {
    let user: Option<User> = users::table.find(person).first(conn).optional()?;
    let Some(user) = user else {
        return Ok(None);
    };
    match user.home_workspace_id {
        Some(home) => mail_address(conn, home, person),
        None => user_emails::table
            .filter(user_emails::user_uuid.eq(person))
            .filter(user_emails::is_primary.eq(true))
            .select(user_emails::email)
            .first::<String>(conn)
            .optional(),
    }
}

/// [`own_address`] for many people at once.
pub fn own_addresses(
    conn: &mut DbConnection,
    people: &[Uuid],
) -> QueryResult<HashMap<Uuid, String>> {
    if people.is_empty() {
        return Ok(HashMap::new());
    }
    let mut out: HashMap<Uuid, String> = user_emails::table
        .filter(user_emails::user_uuid.eq_any(people))
        .filter(user_emails::is_primary.eq(true))
        .select((user_emails::user_uuid, user_emails::email))
        .load::<(Uuid, String)>(conn)?
        .into_iter()
        .collect();
    let homes: Vec<(Uuid, Option<i32>)> = users::table
        .filter(users::uuid.eq_any(people))
        .filter(users::home_workspace_id.is_not_null())
        .select((users::uuid, users::home_workspace_id))
        .load(conn)?;
    let mut by_home: HashMap<i32, Vec<Uuid>> = HashMap::new();
    for (uuid, home) in homes {
        if let Some(home) = home {
            by_home.entry(home).or_default().push(uuid);
        }
    }
    for (home, uuids) in by_home {
        out.extend(mail_addresses(conn, home, &uuids)?);
    }
    Ok(out)
}

/// Every address `workspace_id` holds for `person`, mail address first.
pub fn addresses_of(
    conn: &mut DbConnection,
    workspace_id: i32,
    person: Uuid,
) -> QueryResult<Vec<PersonAddress>> {
    in_workspace(conn, workspace_id, |conn| {
        person_addresses::table
            .filter(person_addresses::workspace_id.eq(workspace_id))
            .filter(person_addresses::user_uuid.eq(person))
            .order((
                person_addresses::is_mail_address.desc(),
                person_addresses::created_at.asc(),
                person_addresses::id.asc(),
            ))
            .select(PersonAddress::as_select())
            .load(conn)
    })
}

/// `person`'s mail address in `workspace_id` when the workspace's trust in it
/// is at least `at_least`: share-by-domain asks for vouched, branding for
/// proven (design 3.9).
pub fn trusted_mail_address(
    conn: &mut DbConnection,
    workspace_id: i32,
    person: Uuid,
    at_least: Trust,
) -> QueryResult<Option<String>> {
    Ok(addresses_of(conn, workspace_id, person)?
        .into_iter()
        .find(|r| r.is_mail_address && Trust::from_db(&r.trust) >= at_least)
        .map(|r| r.email))
}

/// An account's own addresses (`user_emails`), primary first: what the person
/// manages on their own account page.
pub fn own_rows(conn: &mut DbConnection, account: Uuid) -> QueryResult<Vec<UserEmail>> {
    user_emails::table
        .filter(user_emails::user_uuid.eq(account))
        .order((user_emails::is_primary.desc(), user_emails::id.asc()))
        .load(conn)
}

/// A person's row in a workspace that someone deleted still holds the
/// address there; a writer that needs it takes it over.
// sync-audit-only: the person is deleted; nothing shows their rows
fn release_if_stale(conn: &mut DbConnection, workspace_id: i32, email: &str) -> QueryResult<()> {
    in_workspace(conn, workspace_id, |conn| {
        if let Some(row) = row_for(conn, workspace_id, email)? {
            if let Some(uuid) = row.user_uuid {
                let deleted: Option<Option<chrono::NaiveDateTime>> = users::table
                    .find(uuid)
                    .select(users::deleted_at)
                    .first(conn)
                    .optional()?;
                if matches!(deleted, Some(Some(_))) {
                    diesel::delete(person_addresses::table.find(row.id)).execute(conn)?;
                }
            }
        }
        Ok(())
    })
}

/// What [`add_address`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Added {
    /// The workspace now holds the address for the person.
    Added,
    /// It already did.
    Already,
    /// Another of the workspace's people holds it there.
    HeldByOther(Uuid),
    /// It is one of the workspace's own addresses.
    Ours,
}

/// Record `email` for `person` in `workspace_id`, as `recorded` at `trust`,
/// making it their mail address when `mail` or when they have none. The
/// workspace's own data: it changes nothing outside it, and nothing global.
// sync-audit-only: the caller sends the person's update (users::emit_user_updated_in)
#[allow(clippy::too_many_arguments)]
pub fn add_address(
    conn: &mut DbConnection,
    workspace_id: i32,
    person: Uuid,
    email: &str,
    recorded: Recorded,
    trust: Trust,
    added_by: Option<Uuid>,
    mail: bool,
) -> QueryResult<Added> {
    let added = in_workspace(conn, workspace_id, |conn| {
        let email = email.trim();
        release_if_stale(conn, workspace_id, email)?;
        if let Some(row) = row_for(conn, workspace_id, email)? {
            return Ok(match row.user_uuid {
                None => Added::Ours,
                Some(u) if u == person => {
                    if trust > Trust::from_db(&row.trust) && row.kind != "own" {
                        set_trust(conn, row.id, trust)?;
                    }
                    if mail && !row.is_mail_address {
                        make_mail_address(conn, workspace_id, person, row.id)?;
                    }
                    Added::Already
                }
                Some(u) => Added::HeldByOther(u),
            });
        }
        let has_mail: i64 = person_addresses::table
            .filter(person_addresses::workspace_id.eq(workspace_id))
            .filter(person_addresses::user_uuid.eq(person))
            .filter(person_addresses::is_mail_address.eq(true))
            .count()
            .get_result(conn)?;
        let inserted: Option<i64> = diesel::insert_into(person_addresses::table)
            .values((
                person_addresses::workspace_id.eq(workspace_id),
                person_addresses::holder.eq("person"),
                person_addresses::user_uuid.eq(person),
                person_addresses::email.eq(email),
                person_addresses::kind.eq(recorded.kind()),
                person_addresses::trust.eq(trust.as_str()),
                person_addresses::is_mail_address.eq(false),
                person_addresses::added_by.eq(added_by),
            ))
            .on_conflict_do_nothing()
            .returning(person_addresses::id)
            .get_result(conn)
            .optional()?;
        let Some(id) = inserted else {
            // A racing writer took it: read who.
            return Ok(
                match row_for(conn, workspace_id, email)?.and_then(|r| r.user_uuid) {
                    Some(u) if u == person => Added::Already,
                    Some(u) => Added::HeldByOther(u),
                    None => Added::Ours,
                },
            );
        };
        if mail || has_mail == 0 {
            make_mail_address(conn, workspace_id, person, id)?;
        }
        Ok(Added::Added)
    })?;
    if trust >= Trust::Vouched && matches!(added, Added::Added | Added::Already) {
        trust_earned(conn, workspace_id, person)?;
    }
    Ok(added)
}

/// The workspace now trusts one of `person`'s addresses at `vouched` or
/// better: the client whose domain their mail address is at takes them in,
/// when they have none (`places::clients::assign_by_domain`, decision A5).
/// Every write that raises trust that far ends here; inbound mail alone
/// never does.
fn trust_earned(conn: &mut DbConnection, workspace_id: i32, person: Uuid) -> QueryResult<()> {
    crate::repository::places::clients::assign_by_domain(
        conn,
        &crate::repository::places::PlaceReader::System,
        workspace_id,
        person,
    )
    .map(|_| ())
}

// sync-audit-only: see add_address
fn set_trust(conn: &mut DbConnection, id: i64, trust: Trust) -> QueryResult<()> {
    diesel::update(person_addresses::table.find(id))
        .set(person_addresses::trust.eq(trust.as_str()))
        .execute(conn)
        .map(|_| ())
}

// sync-audit-only: see add_address
fn make_mail_address(
    conn: &mut DbConnection,
    workspace_id: i32,
    person: Uuid,
    id: i64,
) -> QueryResult<()> {
    diesel::update(
        person_addresses::table
            .filter(person_addresses::workspace_id.eq(workspace_id))
            .filter(person_addresses::user_uuid.eq(person))
            .filter(person_addresses::is_mail_address.eq(true))
            .filter(person_addresses::id.ne(id)),
    )
    .set(person_addresses::is_mail_address.eq(false))
    .execute(conn)?;
    diesel::update(person_addresses::table.find(id))
        .set(person_addresses::is_mail_address.eq(true))
        .execute(conn)
        .map(|_| ())
}

/// Make the person's row for `email` in `workspace_id` their mail address
/// there. `false` when the person holds no such row.
// sync-audit-only: the caller sends the person's update
pub fn set_mail_address(
    conn: &mut DbConnection,
    workspace_id: i32,
    person: Uuid,
    email: &str,
) -> QueryResult<bool> {
    in_workspace(conn, workspace_id, |conn| {
        match row_for(conn, workspace_id, email)? {
            Some(row) if row.user_uuid == Some(person) => {
                make_mail_address(conn, workspace_id, person, row.id)?;
                Ok(true)
            }
            _ => Ok(false),
        }
    })
}

/// Remove the person's row for `email` in `workspace_id`. An account's own
/// mirror can't be removed here (it follows the account's own addresses);
/// when the mail address goes, the person's oldest other row takes its place.
/// `false` when there was no such removable row.
// sync-audit-only: the caller sends the person's update
pub fn remove_address(
    conn: &mut DbConnection,
    workspace_id: i32,
    person: Uuid,
    email: &str,
) -> QueryResult<bool> {
    in_workspace(conn, workspace_id, |conn| {
        let Some(row) = row_for(conn, workspace_id, email)? else {
            return Ok(false);
        };
        if row.user_uuid != Some(person) || row.kind == "own" {
            return Ok(false);
        }
        diesel::delete(person_addresses::table.find(row.id)).execute(conn)?;
        if row.is_mail_address {
            let next: Option<i64> = person_addresses::table
                .filter(person_addresses::workspace_id.eq(workspace_id))
                .filter(person_addresses::user_uuid.eq(person))
                .order((
                    person_addresses::created_at.asc(),
                    person_addresses::id.asc(),
                ))
                .select(person_addresses::id)
                .first(conn)
                .optional()?;
            if let Some(id) = next {
                make_mail_address(conn, workspace_id, person, id)?;
            }
        }
        Ok(true)
    })
}

/// Record what made the workspace's row for `email` (`person_addresses.source`).
// sync-audit-only: the source is in no projection
pub fn set_source(
    conn: &mut DbConnection,
    workspace_id: i32,
    email: &str,
    source: &str,
) -> QueryResult<()> {
    in_workspace(conn, workspace_id, |conn| {
        diesel::update(
            person_addresses::table
                .filter(person_addresses::workspace_id.eq(workspace_id))
                .filter(person_addresses::email_key.eq(lower(email.trim()))),
        )
        .set(person_addresses::source.eq(source))
        .execute(conn)
        .map(|_| ())
    })
}

/// Raise the workspace's trust in `email` for whoever it stands for there,
/// as a vouch (the workspace's SSO or directory) or a proof does. Never
/// lowers it, never touches global standing.
// sync-audit-only: trust is the workspace's own and in no projection
pub fn raise_trust(
    conn: &mut DbConnection,
    workspace_id: i32,
    email: &str,
    trust: Trust,
) -> QueryResult<()> {
    in_workspace(conn, workspace_id, |conn| {
        if let Some(row) = row_for(conn, workspace_id, email)? {
            if let Some(person) = row.user_uuid.filter(|_| trust > Trust::from_db(&row.trust)) {
                let trust = if trust == Trust::OwnProven && row.kind != "own" {
                    Trust::ProvenHere
                } else {
                    trust
                };
                set_trust(conn, row.id, trust)?;
                if trust >= Trust::Vouched {
                    trust_earned(conn, workspace_id, person)?;
                }
            }
        }
        Ok(())
    })
}

/// The trust `workspace_id` has in `email`, `Trust::None` when it holds no row.
pub fn trust_in(conn: &mut DbConnection, workspace_id: i32, email: &str) -> QueryResult<Trust> {
    Ok(row_for(conn, workspace_id, email)?
        .map(|r| Trust::from_db(&r.trust))
        .unwrap_or(Trust::None))
}

/// The best trust `workspace_id` has in any of `person`'s addresses there.
pub fn person_trust(
    conn: &mut DbConnection,
    workspace_id: i32,
    person: Uuid,
) -> QueryResult<Trust> {
    Ok(addresses_of(conn, workspace_id, person)?
        .iter()
        .map(|r| Trust::from_db(&r.trust))
        .max()
        .unwrap_or(Trust::None))
}

/// A new contact of `workspace_id` named `name`, seated there as a requester
/// (`seat` false: no seat, one of its people by its home alone), with
/// `email` as its mail address when given. The insert is pinned to the
/// workspace, which makes it a contact (the `users` default); the caller
/// sends `user.created`.
// sync-audit-only: the caller sends user.created (emit_person_created) with the address it chose
pub fn create_contact(
    conn: &mut DbConnection,
    workspace_id: i32,
    name: &str,
    email: Option<&str>,
    recorded: Recorded,
    trust: Trust,
    added_by: Option<Uuid>,
    seat: bool,
) -> QueryResult<User> {
    crate::sync::session::with_workspace_pinned(conn, workspace_id, |conn| {
        let user: User = crate::repository::users::create_user(
            crate::models::NewUser {
                uuid: Uuid::now_v7(),
                name: name.trim().to_string(),
                pronouns: None,
                avatar_url: None,
                banner_url: None,
                avatar_thumb: None,
                microsoft_uuid: None,
                mfa_secret: None,
                mfa_secret_kek_id: None,
                mfa_enabled: false,
                platform_role: None,
                claim_reason: None,
            },
            conn,
        )?;
        if seat {
            crate::repository::workspaces::seat_contact(conn, workspace_id, user.uuid)?;
        }
        if let Some(email) = email {
            match add_address(
                conn,
                workspace_id,
                user.uuid,
                email,
                recorded,
                trust,
                added_by,
                true,
            )? {
                Added::Added | Added::Already => {}
                // The caller checked the address was free; a race lost it.
                Added::HeldByOther(_) | Added::Ours => return Err(held_in_workspace_error()),
            }
        }
        Ok(user)
    })
}

/// The projection `user.created` carries for a new person of the pinned
/// workspace, with their mail address there.
pub fn emit_person_created(
    conn: &mut DbConnection,
    user: &User,
    email: Option<&str>,
    workspace_role: Option<&str>,
) -> QueryResult<()> {
    use crate::models::{SyncAggregate, SyncOp};
    use crate::sync::emit::{self, SyncEmit};
    emit::record(
        conn,
        SyncEmit {
            aggregate: SyncAggregate::User,
            aggregate_id: user.uuid.to_string(),
            op: SyncOp::Insert,
            event_type: "user.created",
            data: serde_json::json!({
                "uuid": user.uuid,
                "name": user.name,
                "email": email.unwrap_or_default(),
                "platform_role": user.platform_role,
                "workspace_role": workspace_role,
                "pronouns": user.pronouns,
                "avatar_url": user.avatar_url,
                "avatar_thumb": user.avatar_thumb,
            }),
            groups: crate::sync::groups::workspace(),
            causation_id: None,
        },
    )
    .map(|_| ())
}

/// What [`ensure_contact`] found or made.
#[derive(Debug, Clone)]
pub enum Ensured {
    /// The workspace already maps the address to this person (a contact or
    /// an account).
    Existing(User),
    /// A new contact, seated as a requester, holding the address.
    Created(User),
    /// One of the workspace's own addresses: nobody to create.
    Ours,
}

impl Ensured {
    pub fn person(self) -> Option<User> {
        match self {
            Self::Existing(u) | Self::Created(u) => Some(u),
            Self::Ours => None,
        }
    }
}

/// `ensure_contact(W)`: the person `email` stands for in `workspace_id`, or a
/// new contact there holding it. It reads and writes `workspace_id` alone, so
/// every address gets the same answer whatever other workspaces know, and it
/// takes no address lock: the workspace's unique settles a race (the loser
/// reads the winner's row). Sends `user.created` for a new contact; the
/// caller's observer (search) runs after commit.
pub fn ensure_contact(
    conn: &mut DbConnection,
    workspace_id: i32,
    email: &str,
    name: &str,
    recorded: Recorded,
    added_by: Option<Uuid>,
) -> QueryResult<Ensured> {
    if let Some(party) = resolve(conn, workspace_id, email)? {
        return Ok(match party {
            Party::Person { user, .. } => Ensured::Existing(user),
            Party::Ours(_) => Ensured::Ours,
        });
    }
    let name = if name.trim().is_empty() {
        email.trim()
    } else {
        name.trim()
    };
    let created = conn.transaction(|conn| {
        let user = create_contact(
            conn,
            workspace_id,
            name,
            Some(email),
            recorded,
            Trust::None,
            added_by,
            true,
        )?;
        crate::sync::session::with_workspace_pinned(conn, workspace_id, |conn| {
            emit_person_created(conn, &user, Some(email.trim()), Some("member"))
        })?;
        Ok::<_, DieselError>(user)
    });
    match created {
        Ok(user) => Ok(Ensured::Created(user)),
        Err(DieselError::DatabaseError(DatabaseErrorKind::UniqueViolation, _)) => {
            match resolve(conn, workspace_id, email)? {
                Some(Party::Person { user, .. }) => Ok(Ensured::Existing(user)),
                Some(Party::Ours(_)) => Ok(Ensured::Ours),
                None => Err(DieselError::NotFound),
            }
        }
        Err(e) => Err(e),
    }
}

/// Whether a proof of `row`'s address in its workspace moves it away from
/// `user` (see [`prove_here`]): an account's typed or directory row does,
/// unless the account is a legacy multi-workspace person, whose rows came
/// from its own addresses.
pub fn proof_moves_row(user: &User, row: &PersonAddress) -> bool {
    !user.is_contact()
        && row.kind != "own"
        && user.claim_reason.as_deref() != Some("legacy-multi-workspace")
}

/// W-local proof (design 3.4): the mailbox `email` answered a link or code in
/// `workspace_id` (the portal's Continue or code, a request confirmation, a
/// requester invitation accepted without a credential). Raises that
/// workspace's trust in the address and nothing else: no global standing, no
/// account, no absorb. Returns who the prover is, for a session bound to the
/// workspace:
/// - a contact holding it: that contact;
/// - an account holding it as its own address: that account;
/// - an account holding it only as a typed or directory row: the prover owns
///   the mailbox, so the row moves to a new contact for them, and the
///   account keeps no claim to it there. A legacy multi-workspace account,
///   whose rows came from its own addresses, keeps it instead;
/// - nobody, or one of the workspace's own addresses: `None`, and the flow's
///   own rules decide.
// sync-audit-only: a moved row sends user.created and user.updated through emit_person_created and users::emit_user_updated_in; a raised trust is in no projection
pub fn prove_here(
    conn: &mut DbConnection,
    workspace_id: i32,
    email: &str,
) -> QueryResult<Option<User>> {
    let Some(party) = resolve(conn, workspace_id, email)? else {
        return Ok(None);
    };
    let Party::Person { user, row } = party else {
        return Ok(None);
    };
    if !proof_moves_row(&user, &row) {
        raise_trust(conn, workspace_id, email, Trust::ProvenHere)?;
        return Ok(Some(user));
    }
    // An account's typed or directory row: the address is the prover's.
    let contact = in_workspace(conn, workspace_id, |conn| {
        let contact = create_contact(
            conn,
            workspace_id,
            row.email.split('@').next().unwrap_or(&row.email),
            None,
            Recorded::Typed,
            Trust::None,
            None,
            true,
        )?;
        diesel::update(person_addresses::table.find(row.id))
            .set((
                person_addresses::user_uuid.eq(contact.uuid),
                person_addresses::kind.eq("typed"),
                person_addresses::trust.eq(Trust::ProvenHere.as_str()),
                person_addresses::is_mail_address.eq(false),
                person_addresses::added_by.eq(None::<Uuid>),
            ))
            .execute(conn)?;
        make_mail_address(conn, workspace_id, contact.uuid, row.id)?;
        if row.is_mail_address {
            let next: Option<i64> = person_addresses::table
                .filter(person_addresses::workspace_id.eq(workspace_id))
                .filter(person_addresses::user_uuid.eq(user.uuid))
                .order((
                    person_addresses::created_at.asc(),
                    person_addresses::id.asc(),
                ))
                .select(person_addresses::id)
                .first(conn)
                .optional()?;
            if let Some(id) = next {
                make_mail_address(conn, workspace_id, user.uuid, id)?;
            }
        }
        crate::sync::session::with_workspace_pinned(conn, workspace_id, |conn| {
            emit_person_created(conn, &contact, Some(&row.email), Some("member"))?;
            crate::repository::users::emit_user_updated_in(conn, workspace_id, user.uuid)
        })?;
        trust_earned(conn, workspace_id, contact.uuid)?;
        Ok::<_, DieselError>(contact)
    })?;
    tracing::info!(workspace_id, user_uuid = %contact.uuid, "a proof moved account {}'s typed address to the contact that proved it", user.uuid);
    Ok(Some(contact))
}

/// Promote contact `user` in place to the account an account event makes
/// (`reason`: `credential`, `passkey`, `staff_seat`, `global_identity`), in
/// the event's transaction. Returns the address it brought along as its own
/// (its mail address at home), for the event's claim. `None` for an account
/// already, or a contact with no mail address. A shared contact is refused by
/// the database.
// sync-audit-only: address_promote writes the persona and the account's own address; the caller sends the person's update
pub fn promote(conn: &mut DbConnection, user: Uuid, reason: &str) -> QueryResult<Option<String>> {
    #[derive(QueryableByName)]
    struct Promoted {
        #[diesel(sql_type = diesel::sql_types::Nullable<Text>)]
        email: Option<String>,
    }
    diesel::sql_query("SELECT public.address_promote($1, $2) AS email")
        .bind::<SqlUuid, _>(user)
        .bind::<Text, _>(reason)
        .get_result::<Promoted>(conn)
        .map(|p| p.email)
}

/// Promote `user` when it is a contact (see [`promote`]), then claim its own
/// primary address for the event. For an account event whose subject may be
/// a workspace's contact: a credential set, a sign-in provider linking, the
/// control plane's projection.
// sync-audit-only: see promote and claim
pub fn promote_and_claim(
    conn: &mut DbConnection,
    user: Uuid,
    reason: &str,
    how: How,
) -> QueryResult<Claim> {
    promote(conn, user, reason)?;
    claim_primary(conn, user, how)
}

/// Whether a database error is one of the kind rules refusing a write: a
/// contact seated, referenced or given an identity outside its home, an
/// account turned back into a contact, an account without a reason. A
/// handler answers it as a 4xx with [`contact_rule_message`].
pub fn contact_rule(err: &DieselError) -> bool {
    matches!(
        err,
        DieselError::DatabaseError(_, info) if matches!(
            info.constraint_name(),
            Some("contact_home")
                | Some("users_kind_check")
                | Some("users_claim_reason")
                | Some("users_shared_is_contact_check")
                | Some("absorb_pending_contact")
        )
    )
}

/// The user-facing text for a refused kind rule.
pub fn contact_rule_message(err: &DieselError) -> String {
    match err {
        DieselError::DatabaseError(_, info) => info.message().to_string(),
        _ => "This person belongs to one workspace only.".to_string(),
    }
}

// ---------- Our addresses ----------

/// One of a workspace's own addresses and where it comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OurAddress {
    pub email: String,
    /// `channel:<id>`, `sending_identity`, `managed`, `instance`.
    pub source: String,
}

/// Whether a staff member of `workspace_id` holds `email` as their own
/// address: their primary, or a trusted or verified row (an unverified
/// secondary speaks for nobody). Design 3.10, decided 2026-11-30: such an
/// address is that person's mailbox even when the workspace sends from it,
/// so their mail From it opens tickets and only the origin marker holds a
/// loop.
pub fn is_staff_own_address(
    conn: &mut DbConnection,
    workspace_id: i32,
    email: &str,
) -> QueryResult<bool> {
    let holders: Vec<Uuid> = user_emails::table
        .inner_join(users::table.on(users::uuid.eq(user_emails::user_uuid)))
        .filter(users::deleted_at.is_null())
        .filter(user_emails::email_key.eq(lower(email.trim())))
        .filter(
            user_emails::is_primary
                .eq(true)
                .or(user_emails::is_verified.eq(true))
                .or(user_emails::standing.ne("unverified")),
        )
        .select(user_emails::user_uuid)
        .load(conn)?;
    for holder in holders {
        if crate::repository::workspaces::get_membership_role(conn, workspace_id, holder)?
            .is_some_and(|r| crate::repository::workspaces::admits_agent_surface(&r))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The workspace's own addresses it holds as rows.
pub fn ours(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<Vec<OurAddress>> {
    in_workspace(conn, workspace_id, |conn| {
        Ok(person_addresses::table
            .filter(person_addresses::workspace_id.eq(workspace_id))
            .filter(person_addresses::holder.eq("workspace"))
            .order(person_addresses::email_key.asc())
            .select((person_addresses::email, person_addresses::source))
            .load::<(String, Option<String>)>(conn)?
            .into_iter()
            .map(|(email, source)| OurAddress {
                email,
                source: source.unwrap_or_default(),
            })
            .collect())
    })
}

/// What connecting one of the workspace's own addresses would do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Connect {
    /// Recorded (or already ours).
    Ours,
    /// A person of the workspace holds the address there. Nothing changed:
    /// the admin decides. `staff` says they will stop getting the
    /// workspace's mail there.
    PersonHolds { person: Uuid, staff: bool },
}

/// Record `email` as one of `workspace_id`'s own addresses, from `source`
/// (`channel:<id>`, `sending_identity`). When a person of the workspace holds
/// it there, nothing changes unless `take_over`: then the person keeps it
/// for sign-in (an account's own address is untouched) and loses it in the
/// workspace, which is logged. Never fails on a collision.
// sync-audit-only: the workspace's own addresses are in no projection; a taken-over person's update is sent here
pub fn connect_ours(
    conn: &mut DbConnection,
    workspace_id: i32,
    email: &str,
    source: &str,
    take_over: bool,
) -> QueryResult<Connect> {
    in_workspace(conn, workspace_id, |conn| {
        let email = email.trim();
        if email.is_empty() || !email.contains('@') {
            return Ok(Connect::Ours);
        }
        release_if_stale(conn, workspace_id, email)?;
        if let Some(row) = row_for(conn, workspace_id, email)? {
            match row.user_uuid {
                // Ours already, from whichever source recorded it first.
                None => return Ok(Connect::Ours),
                Some(person) => {
                    if !take_over {
                        let staff = crate::repository::workspaces::get_membership_role(
                            conn,
                            workspace_id,
                            person,
                        )?
                        .is_some_and(|r| crate::repository::workspaces::admits_agent_surface(&r));
                        return Ok(Connect::PersonHolds { person, staff });
                    }
                    diesel::delete(person_addresses::table.find(row.id)).execute(conn)?;
                    if row.is_mail_address {
                        let next: Option<i64> = person_addresses::table
                            .filter(person_addresses::workspace_id.eq(workspace_id))
                            .filter(person_addresses::user_uuid.eq(person))
                            .order((
                                person_addresses::created_at.asc(),
                                person_addresses::id.asc(),
                            ))
                            .select(person_addresses::id)
                            .first(conn)
                            .optional()?;
                        if let Some(id) = next {
                            make_mail_address(conn, workspace_id, person, id)?;
                        }
                    }
                    log_review(
                    conn,
                    "ours_took_address",
                    person,
                    Some(workspace_id),
                    email,
                    "an admin connected this address as one of the workspace's own; the person keeps it for sign-in and has no mail address there by it",
                )?;
                    crate::sync::session::with_workspace_pinned(conn, workspace_id, |conn| {
                        crate::repository::users::emit_user_updated_in(conn, workspace_id, person)
                    })?;
                }
            }
        }
        diesel::insert_into(person_addresses::table)
            .values((
                person_addresses::workspace_id.eq(workspace_id),
                person_addresses::holder.eq("workspace"),
                person_addresses::email.eq(email),
                person_addresses::kind.eq("ours"),
                person_addresses::source.eq(source),
            ))
            .on_conflict_do_nothing()
            .execute(conn)?;
        Ok(Connect::Ours)
    })
}

/// Forget `email` as one of `workspace_id`'s own addresses for `source`
/// (`channel:<id>`) going: the row for that address, when `source` recorded
/// it. Another channel or the sending identity naming the same address keeps
/// it, now under that source.
// sync-audit-only: the workspace's own addresses are in no projection
pub fn disconnect_ours(
    conn: &mut DbConnection,
    workspace_id: i32,
    email: &str,
    source: &str,
) -> QueryResult<usize> {
    #[derive(QueryableByName)]
    struct Other {
        #[diesel(sql_type = Text)]
        source: String,
    }
    in_workspace(conn, workspace_id, |conn| {
        let Some(row) = row_for(conn, workspace_id, email)? else {
            return Ok(0);
        };
        if row.user_uuid.is_some() || row.source.as_deref() != Some(source) {
            return Ok(0);
        }
        // Who else names the address: another channel's mailbox, or the
        // sending identity.
        let other: Option<Other> = diesel::sql_query(
            "SELECT 'channel:' || c.id AS source FROM channels c \
             WHERE c.workspace_id = $1 AND c.provider = 'email_imap' \
               AND lower(btrim(c.config ->> 'username')) = lower(btrim($2)) \
               AND 'channel:' || c.id <> $3 \
             UNION ALL \
             SELECT 'sending_identity' FROM workspace_email_settings s \
             WHERE s.workspace_id = $1 AND lower(btrim(s.from_email)) = lower(btrim($2)) \
             ORDER BY 1 LIMIT 1",
        )
        .bind::<diesel::sql_types::Integer, _>(workspace_id)
        .bind::<Text, _>(email)
        .bind::<Text, _>(source)
        .get_result(conn)
        .optional()?;
        match other {
            Some(other) => diesel::update(person_addresses::table.find(row.id))
                .set(person_addresses::source.eq(other.source))
                .execute(conn),
            None => diesel::delete(person_addresses::table.find(row.id)).execute(conn),
        }
    })
}

/// Keep the rows from `source` equal to `emails`: connect each (never taking
/// one a person holds, which is logged and left), forget the rest.
// sync-audit-only: see connect_ours
pub fn sync_ours(
    conn: &mut DbConnection,
    workspace_id: i32,
    source: &str,
    emails: &[String],
) -> QueryResult<()> {
    in_workspace(conn, workspace_id, |conn| {
        let keys = fold(conn, emails)?;
        diesel::delete(
            person_addresses::table
                .filter(person_addresses::workspace_id.eq(workspace_id))
                .filter(person_addresses::holder.eq("workspace"))
                .filter(person_addresses::source.eq(source))
                .filter(person_addresses::email_key.ne_all(&keys)),
        )
        .execute(conn)?;
        for email in emails {
            if let Connect::PersonHolds { person, .. } =
                connect_ours(conn, workspace_id, email, source, false)?
            {
                tracing::warn!(workspace_id, user_uuid = %person, source, "one of the workspace's own addresses is a person's there; left to the admin");
            }
        }
        Ok(())
    })
}

/// Log a change to a person's addresses that someone may want to review.
// sync-audit-only: writes the review log, which nothing syncs
fn log_review(
    conn: &mut DbConnection,
    action: &str,
    person: Uuid,
    workspace_id: Option<i32>,
    email: &str,
    reason: &str,
) -> QueryResult<()> {
    use crate::schema::address_migration_review as r;
    let key = fold(conn, &[email.to_string()])?.pop();
    diesel::insert_into(r::table)
        .values((
            r::action.eq(action),
            r::user_uuid.eq(person),
            r::workspace_id.eq(workspace_id),
            r::email.eq(email),
            r::email_key.eq(key),
            r::reason.eq(reason),
        ))
        .execute(conn)
        .map(|_| ())
}

/// A directory's addresses for `person` in `workspace_id` (Graph, LDAP): each
/// listed address becomes a directory row there (vouched when the directory
/// marks it verified), unless the workspace maps it to someone else or to
/// itself; the person's directory rows from `source` it no longer lists go.
/// Their mail address is kept, or the first listed address becomes it.
/// Writes the workspace's records only, never an account's own addresses.
// sync-audit-only: the caller sends the person's update
pub fn sync_directory_addresses(
    conn: &mut DbConnection,
    workspace_id: i32,
    person: Uuid,
    emails: &[(String, bool)],
    source: &str,
) -> QueryResult<usize> {
    in_workspace(conn, workspace_id, |conn| {
        let listed: Vec<String> = emails.iter().map(|(e, _)| e.clone()).collect();
        let keys = fold(conn, &listed)?;
        diesel::delete(
            person_addresses::table
                .filter(person_addresses::workspace_id.eq(workspace_id))
                .filter(person_addresses::user_uuid.eq(person))
                .filter(person_addresses::kind.eq("directory"))
                .filter(person_addresses::source.eq(source))
                .filter(person_addresses::is_mail_address.eq(false))
                .filter(person_addresses::email_key.ne_all(&keys)),
        )
        .execute(conn)?;
        let mut held = 0;
        for (email, verified) in emails {
            let email = email.trim();
            if email.is_empty() {
                continue;
            }
            let trust = if *verified {
                Trust::Vouched
            } else {
                Trust::None
            };
            match add_address(
                conn,
                workspace_id,
                person,
                email,
                Recorded::Directory,
                trust,
                None,
                false,
            )? {
                Added::Added => {
                    diesel::update(
                        person_addresses::table
                            .filter(person_addresses::workspace_id.eq(workspace_id))
                            .filter(person_addresses::email_key.eq(lower(email))),
                    )
                    .set(person_addresses::source.eq(source))
                    .execute(conn)?;
                    held += 1;
                }
                Added::Already => held += 1,
                Added::HeldByOther(_) | Added::Ours => {}
            }
        }
        Ok(held)
    })
}

// ---------- Reads other modules build on ----------

/// The people of `workspace_id` whose address there contains `pattern` (an
/// `ILIKE` pattern), for a people search: the workspace's own records only,
/// so an address another workspace knows is never searchable here.
pub fn people_with_address_like(
    conn: &mut DbConnection,
    workspace_id: i32,
    pattern: &str,
) -> QueryResult<Vec<Uuid>> {
    in_workspace(conn, workspace_id, |conn| {
        Ok(person_addresses::table
            .filter(person_addresses::workspace_id.eq(workspace_id))
            .filter(person_addresses::email.ilike(pattern))
            .select(person_addresses::user_uuid)
            .distinct()
            .load::<Option<Uuid>>(conn)?
            .into_iter()
            .flatten()
            .collect())
    })
}

/// The people of `workspace_id` whose mail address there is at `domain` or
/// a subdomain of it, each with whether the workspace trusts that address at
/// `vouched` or better: who a client's domain brings in, and who waits for
/// trust. `domain` is a checked domain (letters, digits, hyphens and dots),
/// so it holds no pattern character.
pub fn people_at_domain(
    conn: &mut DbConnection,
    workspace_id: i32,
    domain: &str,
) -> QueryResult<Vec<(Uuid, bool)>> {
    let domain = domain.trim().to_ascii_lowercase();
    in_workspace(conn, workspace_id, |conn| {
        let rows: Vec<(Option<Uuid>, String)> = person_addresses::table
            .filter(person_addresses::workspace_id.eq(workspace_id))
            .filter(person_addresses::is_mail_address.eq(true))
            .filter(
                person_addresses::email_key
                    .like(format!("%@{domain}"))
                    .or(person_addresses::email_key.like(format!("%@%.{domain}"))),
            )
            .select((person_addresses::user_uuid, person_addresses::trust))
            .load(conn)?;
        Ok(rows
            .into_iter()
            .filter_map(|(u, trust)| u.map(|u| (u, Trust::from_db(&trust) >= Trust::Vouched)))
            .collect())
    })
}

/// SQL for a person's mail address in `workspace_id`, as a scalar subquery
/// on `users.uuid`, for a list that sorts or filters by it. `workspace_id` is
/// an `i32`, so interpolating it is injection-safe.
pub fn mail_address_sql(workspace_id: i32) -> String {
    format!(
        "(SELECT pa.email FROM person_addresses pa \
          WHERE pa.workspace_id = {workspace_id} AND pa.user_uuid = users.uuid \
            AND pa.is_mail_address LIMIT 1)"
    )
}

/// The pinned workspace's active, live members with their mail address
/// there, for matching a person by address (an import's people). Members
/// with none are left out.
pub fn members_with_mail_addresses(
    conn: &mut DbConnection,
) -> QueryResult<Vec<(Uuid, String, String)>> {
    let Some(workspace_id) = crate::sync::session::current_workspace_id(conn)? else {
        return Ok(Vec::new());
    };
    let members: Vec<(Uuid, String)> = workspace_members::table
        .inner_join(users::table)
        .filter(workspace_members::workspace_id.eq(workspace_id))
        .filter(workspace_members::removed_at.is_null())
        .filter(users::deleted_at.is_null())
        .select((workspace_members::user_uuid, users::name))
        .load(conn)?;
    let uuids: Vec<Uuid> = members.iter().map(|(u, _)| *u).collect();
    let addresses = mail_addresses(conn, workspace_id, &uuids)?;
    let mut out: Vec<(Uuid, String, String)> = members
        .into_iter()
        .filter_map(|(u, name)| addresses.get(&u).map(|e| (u, name, e.clone())))
        .collect();
    out.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.2.cmp(&b.2)));
    Ok(out)
}

/// Every address `person` is known by: their own (an account's) and every
/// workspace's records of them. For a purge, which forgets them all. Reads
/// every workspace, so the caller runs elevated.
pub fn every_address_of(conn: &mut DbConnection, person: Uuid) -> QueryResult<Vec<String>> {
    let mut out: Vec<String> = user_emails::table
        .filter(user_emails::user_uuid.eq(person))
        .select(user_emails::email)
        .load(conn)?;
    out.extend(
        person_addresses::table
            .filter(person_addresses::user_uuid.eq(person))
            .select(person_addresses::email)
            .load::<String>(conn)?,
    );
    Ok(out)
}

/// A purge forgetting `person`'s addresses: the rows naming them as who
/// added an address let go of them, and their own addresses go. Their
/// workspaces' records of them go with their seats (cascade). Elevated.
// sync-audit-only: a purge; the person's delete event carries it
pub fn forget_person(conn: &mut DbConnection, person: Uuid) -> QueryResult<()> {
    diesel::update(user_emails::table.filter(user_emails::created_by.eq(person)))
        .set(user_emails::created_by.eq(None::<Uuid>))
        .execute(conn)?;
    diesel::update(person_addresses::table.filter(person_addresses::added_by.eq(person)))
        .set(person_addresses::added_by.eq(None::<Uuid>))
        .execute(conn)?;
    diesel::delete(person_addresses::table.filter(person_addresses::user_uuid.eq(person)))
        .execute(conn)?;
    diesel::delete(user_emails::table.filter(user_emails::user_uuid.eq(person))).execute(conn)?;
    Ok(())
}

/// The error a write gets when the workspace already maps an address to
/// someone else: a unique violation, as the database would raise it.
pub fn held_in_workspace_error() -> DieselError {
    DieselError::DatabaseError(
        DatabaseErrorKind::UniqueViolation,
        Box::new(String::from("an address means one party in a workspace")),
    )
}

/// One address as a person's address list shows it: a workspace's record of
/// them, or one of an account's own addresses.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AddressRow {
    pub id: i64,
    pub user_uuid: Option<Uuid>,
    pub email: String,
    pub email_type: String,
    /// Their mail address in the workspace, or an account's primary.
    pub is_primary: bool,
    /// The workspace vouched for or saw it proven, or (an account's own) it
    /// is held or proven.
    pub is_verified: bool,
    pub source: Option<String>,
    /// `own`, `typed`, `directory`; `account` for an account's own list.
    pub kind: String,
    pub trust: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<&PersonAddress> for AddressRow {
    fn from(row: &PersonAddress) -> Self {
        Self {
            id: row.id,
            user_uuid: row.user_uuid,
            email: row.email.clone(),
            email_type: "personal".to_string(),
            is_primary: row.is_mail_address,
            is_verified: row.trust != TRUST_NONE,
            source: row.source.clone(),
            kind: row.kind.clone(),
            trust: row.trust.clone(),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

impl From<&UserEmail> for AddressRow {
    fn from(row: &UserEmail) -> Self {
        Self {
            id: i64::from(row.id),
            user_uuid: Some(row.user_uuid),
            email: row.email.clone(),
            email_type: row.email_type.clone(),
            is_primary: row.is_primary,
            is_verified: row.standing != "unverified" || row.is_verified,
            source: row.source.clone(),
            kind: "account".to_string(),
            trust: row.standing.clone(),
            created_at: row.created_at.and_utc(),
            updated_at: row.updated_at.and_utc(),
        }
    }
}

/// `person`'s address list: an account's own addresses when `own` (the
/// account itself asking), else what `workspace_id` knows of them (design
/// P3: an address the person hasn't used in a workspace is never shown
/// there).
pub fn address_list(
    conn: &mut DbConnection,
    workspace_id: Option<i32>,
    person: Uuid,
    own: bool,
) -> QueryResult<Vec<AddressRow>> {
    if own {
        return Ok(own_rows(conn, person)?
            .iter()
            .map(AddressRow::from)
            .collect());
    }
    match workspace_id {
        Some(ws) => Ok(addresses_of(conn, ws, person)?
            .iter()
            .map(AddressRow::from)
            .collect()),
        None => Ok(Vec::new()),
    }
}
