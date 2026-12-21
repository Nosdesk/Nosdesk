//! A person's copies: the mail, notifications and searches kept about them
//! outside the person store, found by their key and their addresses.
//!
//! [`forget`] runs inside an erasure (`person_erasure::erase_in_place`,
//! pinned to the workspace, so row security keeps it there) and inside an
//! account's purge (`users::purge_user_with_mail`, elevated, so it reaches
//! every workspace). It removes:
//! - mail queued to any of their addresses, or naming one in its headers;
//! - the sender address and headers of mail they sent, and their messages
//!   still held for review;
//! - dead letters from their addresses (the table belongs to no workspace);
//! - notifications sent to them, and those about something they did;
//! - their searches, and searches holding an address of theirs or their full
//!   name as a phrase (two words, or one of five letters or more);
//! - the stored original of each message they sent, whose keys it returns
//!   for deletion after commit ([`RawMail`]).
//!
//! A suppression made by a bounce goes. One the address asked for (a stop
//! link, a complaint) or an admin made stays, so no more mail goes to the
//! address, with the address kept only as a keyed hash
//! ([`crate::repository::person_erasure::address_hash`]) that
//! [`crate::repository::email_suppressions`] still matches.

use diesel::prelude::*;
use diesel::sql_types::{Array, BigInt, Integer, Nullable, Text, Uuid as SqlUuid};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::DbConnection;

/// A stored original message: its workspace and its path in that
/// workspace's storage (`comments.raw_source_uri`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, QueryableByName)]
pub struct RawMail {
    #[diesel(sql_type = Integer)]
    pub workspace_id: i32,
    #[diesel(sql_type = Text)]
    pub path: String,
}

/// What [`forget`] removed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Forgotten {
    /// Mail queued to them, mail they sent and dead letters from them.
    pub mail: i64,
    pub notifications: i64,
    pub searches: i64,
    /// Suppressions kept as a keyed hash.
    pub suppressions_kept: i64,
    /// Originals to delete from storage once the transaction commits.
    pub raw_mail: Vec<RawMail>,
}

/// A name a search is matched against as a whole phrase: two words or
/// more, or one of at least this many characters. A shorter single word
/// ("Sam") names too many other things.
const MIN_SINGLE_NAME_CHARS: usize = 5;

#[derive(QueryableByName)]
struct Count {
    #[diesel(sql_type = BigInt)]
    n: i64,
}

fn count(conn: &mut DbConnection, sql: &str, person: Uuid, terms: &[String]) -> QueryResult<i64> {
    Ok(diesel::sql_query(sql)
        .bind::<SqlUuid, _>(person)
        .bind::<Array<Text>, _>(terms)
        .get_result::<Count>(conn)?
        .n)
}

/// The names `person` goes by: their own and each workspace persona the
/// connection can read, normalised as searches are.
fn names_of(conn: &mut DbConnection, person: Uuid) -> QueryResult<Vec<String>> {
    #[derive(QueryableByName)]
    struct Name {
        #[diesel(sql_type = Nullable<Text>)]
        name: Option<String>,
    }
    let names: Vec<Name> = diesel::sql_query(
        "SELECT name FROM users WHERE uuid = $1 \
         UNION SELECT display_name FROM user_profiles WHERE user_uuid = $1",
    )
    .bind::<SqlUuid, _>(person)
    .load(conn)?;
    let mut out: Vec<String> = names
        .into_iter()
        .filter_map(|n| n.name)
        .map(|n| crate::repository::search_query_log::normalise_query(&n))
        .filter(|n| n.split(' ').count() >= 2 || n.chars().count() >= MIN_SINGLE_NAME_CHARS)
        .collect();
    out.sort();
    out.dedup();
    Ok(out)
}

/// Remove `person`'s copies, as the module says, given every address of
/// theirs the connection can read. Run before their names, addresses and
/// comments go: it reads them.
// sync-audit-only: copies outside the synced pool (mail queues, notification rows, search log); clients refetch them
pub fn forget(
    conn: &mut DbConnection,
    person: Uuid,
    addresses: &[String],
) -> QueryResult<Forgotten> {
    let addresses: Vec<String> = addresses
        .iter()
        .map(|a| a.trim().to_lowercase())
        .filter(|a| !a.is_empty())
        .collect();
    let mut out = Forgotten::default();

    // The originals of the messages they sent, and their messages still
    // held for review (which have no ticket and go whole).
    out.raw_mail = crate::repository::comments::take_originals_of(conn, person)?;
    let held: Vec<RawMail> = diesel::sql_query(
        "DELETE FROM channel_messages \
         WHERE ticket_id IS NULL AND raw_metadata ? 'held' AND NOT (raw_metadata ? 'released') \
           AND (author_user_uuid = $1 OR lower(from_address) = ANY($2)) \
         RETURNING workspace_id, COALESCE(raw_metadata -> 'held' ->> 'raw_source_uri', '') AS path",
    )
    .bind::<SqlUuid, _>(person)
    .bind::<Array<Text>, _>(&addresses)
    .load(conn)?;
    out.mail += held.len() as i64;
    out.raw_mail
        .extend(held.into_iter().filter(|m| !m.path.is_empty()));

    // Mail they sent: the sender address and headers go; the row stays, as
    // the thread's record of the message.
    out.mail += count(
        conn,
        &format!(
            "WITH scrubbed AS ( \
               UPDATE channel_messages SET from_address = NULL, raw_metadata = {} \
               WHERE author_user_uuid = $1 OR lower(from_address) = ANY($2) RETURNING 1) \
             SELECT count(*) AS n FROM scrubbed",
            crate::repository::channels::RAW_METADATA_WITHOUT_HEADERS
        ),
        person,
        &addresses,
    )?;

    if !addresses.is_empty() {
        // Mail queued to them goes.
        out.mail += count(
            conn,
            "WITH gone AS ( \
               DELETE FROM outbound_emails \
               WHERE lower(recipient) = ANY($2) OR lower(bounce_recipient) = ANY($2) \
               RETURNING 1) \
             SELECT count(*) AS n FROM gone",
            person,
            &addresses,
        )?;
        // Mail to someone else that named them in its headers (a Cc) is
        // that person's record: it lets go of its body and headers, as the
        // retention job does, once it is done sending. The address must
        // stand alone, so a longer address that ends in theirs is no match.
        out.mail += count(
            conn,
            &format!(
                "WITH scrubbed AS ( \
                   UPDATE outbound_emails \
                   SET body_text = '', body_html = NULL, headers_json = '{{}}'::jsonb, \
                       bounce_diagnostic = NULL, last_error = NULL, body_pruned_at = now() \
                   WHERE body_pruned_at IS NULL AND status IN {FINISHED_MAIL} \
                     AND EXISTS (SELECT 1 FROM unnest($2::text[]) a \
                                 WHERE lower(headers_json::text) ~ \
                                       ('(^|[^a-z0-9._%+-])' \
                                        || regexp_replace(a, '([^a-z0-9@])', '\\\\\\1', 'g') \
                                        || '($|[^a-z0-9._-])')) \
                   RETURNING 1) \
                 SELECT count(*) AS n FROM scrubbed",
                FINISHED_MAIL = crate::repository::retention::FINISHED_MAIL,
            ),
            person,
            &addresses,
        )?;
        // Dead letters belong to no workspace; those from their addresses go.
        out.mail += count(
            conn,
            "WITH gone AS ( \
               DELETE FROM inbound_dead_letters \
               WHERE lower(from_address) = ANY($2) OR lower(envelope_recipient) = ANY($2) \
               RETURNING 1) \
             SELECT count(*) AS n FROM gone",
            person,
            &addresses,
        )?;
        out.suppressions_kept = forget_suppressions(conn, &addresses)?;
    }

    out.notifications = count(
        conn,
        "WITH gone AS ( \
           DELETE FROM notifications WHERE user_uuid = $1 OR actor_uuid = $1 RETURNING 1) \
         SELECT count(*) AS n FROM gone",
        person,
        &addresses,
    )?;

    // Their own searches; searches holding one of their addresses whole;
    // searches holding their full name as a phrase. Nothing looser: a
    // search that only shares letters with them is someone else's, and the
    // 90-day prune takes it in time.
    let names = names_of(conn, person)?;
    out.searches = diesel::sql_query(
        "WITH gone AS ( \
           DELETE FROM search_query_log \
           WHERE user_uuid = $1 \
              OR EXISTS (SELECT 1 FROM unnest($2::text[]) a \
                         WHERE query_norm ~ ('(^|[^a-z0-9._%+-])' \
                                             || regexp_replace(a, '([^a-z0-9@])', '\\\\\\1', 'g') \
                                             || '($|[^a-z0-9._-])')) \
              OR EXISTS (SELECT 1 FROM unnest($3::text[]) n \
                         WHERE query_norm ~ ('(^|[^[:alnum:]])' \
                                             || regexp_replace(n, '([^[:alnum:] ])', '\\\\\\1', 'g') \
                                             || '($|[^[:alnum:]])')) \
           RETURNING 1) \
         SELECT count(*) AS n FROM gone",
    )
    .bind::<SqlUuid, _>(person)
    .bind::<Array<Text>, _>(&addresses)
    .bind::<Array<Text>, _>(&names)
    .get_result::<Count>(conn)?
    .n;
    Ok(out)
}

/// The suppressions of `addresses` (lowercased): a bounce's goes, and one
/// the address or an admin chose is kept under the address's keyed hash.
/// Returns how many were kept.
fn forget_suppressions(conn: &mut DbConnection, addresses: &[String]) -> QueryResult<i64> {
    #[derive(QueryableByName)]
    struct Gone {
        #[diesel(sql_type = Integer)]
        workspace_id: i32,
        #[diesel(sql_type = Text)]
        email: String,
        #[diesel(sql_type = Text)]
        reason: String,
    }
    let gone: Vec<Gone> = diesel::sql_query(
        "DELETE FROM email_suppressions WHERE email = ANY($1) \
         RETURNING workspace_id, email, reason",
    )
    .bind::<Array<Text>, _>(addresses)
    .load(conn)?;
    let mut kept = 0;
    for g in gone
        .iter()
        .filter(|g| g.reason != crate::models::email_suppression_reason::HARD_BOUNCE)
    {
        // Without the key the stop can't be kept unreadable; fail rather
        // than let mail resume. A running server always has it.
        let Some(hashed) = crate::repository::email_suppressions::hashed_address(&g.email) else {
            return Err(diesel::result::Error::QueryBuilderError(
                "keeping a suppression needs the ledger key (ERASURE_LEDGER_KEY or JWT_SECRET)"
                    .into(),
            ));
        };
        kept += diesel::sql_query(
            "INSERT INTO email_suppressions (workspace_id, email, reason, metadata) \
             VALUES ($1, $2, $3, '{}'::jsonb) ON CONFLICT DO NOTHING",
        )
        .bind::<Integer, _>(g.workspace_id)
        .bind::<Text, _>(&hashed)
        .bind::<Text, _>(&g.reason)
        .execute(conn)? as i64;
    }
    Ok(kept)
}
