//! Pins on people's addresses (`user_addresses`, location 1.2).
//!
//! A person's address is personal location. It is read over REST behind
//! `guard_contact_access` and nowhere else: no pin reaches a sync payload, a
//! webhook, search or an audit value (the table's audit trigger records that
//! an address, coordinate or hash column changed, never its value). When a
//! pin stands is `services::location::pin`'s rule; this module reads and
//! writes the columns.
//!
//! Nothing here runs unless location is on for the server and the
//! workspace's map is on ([`map_on`]); with either off the callers write none
//! of these columns.
//!
//! The background writes ([`record`], [`apply`]) leave a row alone unless it
//! still holds what was read: the same text and the same pin. A geocode that
//! answers after the text changed, or after someone set a pin by hand, is
//! dropped, so no lock is held while the geocoder searches.

use chrono::{DateTime, Utc};
use diesel::pg::Pg;
use diesel::prelude::*;
use diesel::sql_types::Bool;

use crate::db::DbConnection;
use crate::models::{
    Feature, FeatureMap, FeatureState, UserAddress, UserAddressPin, MANUAL_PIN_SOURCE,
};
use crate::repository::pinned_workspace;
use crate::repository::places::sites::GeocodeAnswer;
use crate::repository::workspace_features as features;
use crate::schema::{user_addresses, workspace_features, workspaces};
use crate::services::location::pin::{self, Next, PinCounts, PinState, PinView, StoredPin};
use crate::services::location::AddressFields;

/// An address as the normaliser and the geocoder read it.
pub fn fields_of(
    street: Option<&str>,
    city: Option<&str>,
    region: Option<&str>,
    postal_code: Option<&str>,
    country: Option<&str>,
) -> AddressFields {
    AddressFields {
        street: street.unwrap_or_default().to_string(),
        locality: city.unwrap_or_default().to_string(),
        region: region.unwrap_or_default().to_string(),
        postcode: postal_code.unwrap_or_default().to_string(),
        country: country.map(str::to_string),
    }
}

/// The row's address, as the normaliser and the geocoder read it.
pub fn fields(row: &UserAddress) -> AddressFields {
    fields_of(
        row.street.as_deref(),
        row.city.as_deref(),
        row.region.as_deref(),
        row.postal_code.as_deref(),
        row.country.as_deref(),
    )
}

/// The hash of the row's text as it is now; `None` when it has no address.
pub fn hash_of(row: &UserAddress) -> Option<String> {
    fields(row).address_hash()
}

/// The row's pin, if it has one.
pub fn stored_pin(row: &UserAddress) -> Option<StoredPin> {
    StoredPin::from_columns(
        row.latitude,
        row.longitude,
        row.geocode_precision.as_deref(),
        row.geocode_source.as_deref(),
        row.geocode_place_confirmed,
    )
}

/// The row's pin state, for text hashing to `hash`.
pub fn state<'a>(row: &'a UserAddress, hash: Option<&'a str>) -> PinState<'a> {
    PinState {
        hash,
        geocoded_hash: row.geocoded_hash.as_deref(),
        has_pin: row.latitude.is_some(),
        geocoded_at: row.geocoded_at,
    }
}

/// The row's pin as a response shows it. Only for a workspace whose map is
/// on: with it off a response carries no pin at all.
pub fn view(row: &UserAddress) -> PinView {
    let hash = hash_of(row);
    pin::view(&state(row, hash.as_deref()), stored_pin(row).as_ref())
}

/// Whether the row waits for the geocoder: hashed while the map was on, and
/// nothing settled for that text yet.
pub fn waiting(row: &UserAddress) -> bool {
    row.address_hash.is_some() && row.geocoded_hash != row.address_hash
}

/// Whether the connection's workspace keeps pins: location is on for the
/// server (`LOCATION_ENABLED`) and the workspace's map is on.
pub fn map_on(conn: &mut DbConnection) -> QueryResult<bool> {
    match crate::sync::session::current_workspace_id(conn)? {
        Some(workspace_id) => features::maps_on(conn, workspace_id),
        None => Ok(false),
    }
}

/// The pin columns once `next` is done with a row whose columns were
/// `before` (`None` for a new row) and whose text now hashes to `hash`.
/// A row to geocode keeps only its hash: it waits for the geocoder.
pub fn columns_after(
    before: Option<&UserAddress>,
    hash: Option<String>,
    next: Next,
) -> UserAddressPin {
    match next {
        Next::Keep => UserAddressPin {
            address_hash: hash,
            ..before.map(UserAddressPin::of).unwrap_or_default()
        },
        Next::Clear => UserAddressPin::default(),
        Next::Geocode => UserAddressPin {
            address_hash: hash,
            ..UserAddressPin::default()
        },
    }
}

/// The pin columns for a row about to hold `text`, from the row as it was
/// (`None` for a new one). Text that hashes as before keeps its pin, a
/// hand-set one included; new text waits for the geocoder.
pub fn plan(before: Option<&UserAddress>, text: &AddressFields) -> UserAddressPin {
    let hash = text.address_hash();
    let next = match before {
        Some(row) => pin::next(&state(row, hash.as_deref())),
        None if hash.is_some() => Next::Geocode,
        None => Next::Keep,
    };
    columns_after(before, hash, next)
}

type Condition = Box<dyn BoxableExpression<user_addresses::table, Pg, SqlType = Bool>>;

/// The row `row` names, holding the text it was read with.
fn same_text(row: &UserAddress) -> Condition {
    Box::new(
        user_addresses::id
            .eq(row.id)
            .and(user_addresses::street.is_not_distinct_from(row.street.clone()))
            .and(user_addresses::city.is_not_distinct_from(row.city.clone()))
            .and(user_addresses::region.is_not_distinct_from(row.region.clone()))
            .and(user_addresses::postal_code.is_not_distinct_from(row.postal_code.clone()))
            .and(user_addresses::country.is_not_distinct_from(row.country.clone())),
    )
}

// sync-audit-only: a person's address pin is personal location, kept out of sync payloads (location decision A16) and read over REST; the audit trigger records which columns changed, not their values
/// Store what the geocoder made of `row`'s text, which hashed to `hash`
/// (`services::places::geocode::answer` decides what is kept), unless the
/// row changed since it was read: other text, or a pin set meanwhile. True
/// when it was stored.
pub fn record(
    conn: &mut DbConnection,
    row: &UserAddress,
    hash: &str,
    answer: &GeocodeAnswer,
) -> QueryResult<bool> {
    let now = Utc::now();
    let columns = match answer {
        GeocodeAnswer::Pin {
            latitude,
            longitude,
            precision,
            source,
            place_confirmed,
        } => UserAddressPin {
            latitude: Some(*latitude),
            longitude: Some(*longitude),
            geocode_precision: Some((*precision).to_string()),
            geocode_source: Some(source.clone()),
            geocode_place_confirmed: Some(*place_confirmed),
            geocoded_at: Some(now),
            geocoded_hash: Some(hash.to_string()),
            address_hash: Some(hash.to_string()),
        },
        GeocodeAnswer::NothingFound => UserAddressPin {
            geocoded_at: Some(now),
            geocoded_hash: Some(hash.to_string()),
            address_hash: Some(hash.to_string()),
            ..UserAddressPin::default()
        },
    };
    let written = diesel::update(
        user_addresses::table
            .filter(same_text(row))
            .filter(user_addresses::latitude.is_null())
            .filter(user_addresses::geocode_source.is_null()),
    )
    .set(&columns)
    .execute(conn)?;
    Ok(written == 1)
}

// sync-audit-only: a person's address pin is personal location, kept out of sync payloads (location decision A16) and read over REST; the audit trigger records which columns changed, not their values
/// Write `columns` to `row` unless its text or its pin changed since it was
/// read. True when written; columns that are already so write nothing.
pub fn apply(
    conn: &mut DbConnection,
    row: &UserAddress,
    columns: &UserAddressPin,
) -> QueryResult<bool> {
    if *columns == UserAddressPin::of(row) {
        return Ok(false);
    }
    let written = diesel::update(
        user_addresses::table
            .filter(same_text(row))
            .filter(user_addresses::latitude.is_not_distinct_from(row.latitude))
            .filter(user_addresses::geocode_source.is_not_distinct_from(row.geocode_source.clone()))
            .filter(user_addresses::geocoded_hash.is_not_distinct_from(row.geocoded_hash.clone())),
    )
    .set(columns)
    .execute(conn)?;
    Ok(written == 1)
}

// sync-audit-only: a person's address pin is personal location, kept out of sync payloads (location decision A16) and read over REST; the audit trigger records which columns changed, not their values
/// Set a pin by hand on `row`, for its text as read (`hash`). It lasts until
/// the text changes. `None` when the text changed since it was read.
pub fn set_manual(
    conn: &mut DbConnection,
    row: &UserAddress,
    hash: &str,
    manual: &StoredPin,
) -> QueryResult<Option<UserAddress>> {
    diesel::update(user_addresses::table.filter(same_text(row)))
        .set(&UserAddressPin {
            latitude: Some(manual.latitude),
            longitude: Some(manual.longitude),
            geocode_precision: None,
            geocode_source: Some(MANUAL_PIN_SOURCE.to_string()),
            geocode_place_confirmed: None,
            geocoded_at: Some(Utc::now()),
            geocoded_hash: Some(hash.to_string()),
            address_hash: Some(hash.to_string()),
        })
        .get_result(conn)
        .optional()
}

// sync-audit-only: a person's address pin is personal location, kept out of sync payloads (location decision A16) and read over REST; the audit trigger records which columns changed, not their values
/// Drop `row`'s pin so it waits for the geocoder, its text hashing to
/// `hash`. `None` when the text changed since it was read.
pub fn unpin(
    conn: &mut DbConnection,
    row: &UserAddress,
    hash: &str,
) -> QueryResult<Option<UserAddress>> {
    diesel::update(user_addresses::table.filter(same_text(row)))
        .set(&UserAddressPin {
            address_hash: Some(hash.to_string()),
            ..UserAddressPin::default()
        })
        .get_result(conn)
        .optional()
}

// sync-audit-only: a person's address pin is personal location, kept out of sync payloads (location decision A16) and read over REST; the audit trigger records which columns changed, not their values
/// Forget that the packs couldn't place the pinned workspace's addresses,
/// so the background job searches them again: rows with text, no pin, and
/// an answer settled for that text. A pin set by hand is a pin, so it's left
/// alone. Answers how many.
pub fn retry_not_found(conn: &mut DbConnection) -> QueryResult<usize> {
    diesel::update(
        user_addresses::table
            .filter(user_addresses::workspace_id.eq(pinned_workspace()))
            .filter(user_addresses::address_hash.is_not_null())
            .filter(user_addresses::latitude.is_null())
            .filter(user_addresses::geocode_source.is_null())
            .filter(user_addresses::geocoded_hash.eq(user_addresses::address_hash)),
    )
    .set((
        user_addresses::geocoded_hash.eq(None::<String>),
        user_addresses::geocoded_at.eq(None::<DateTime<Utc>>),
    ))
    .execute(conn)
}

/// Up to `limit` of the pinned workspace's addresses after `after_id`, by id.
pub fn batch_after(
    conn: &mut DbConnection,
    after_id: i32,
    limit: i64,
) -> QueryResult<Vec<UserAddress>> {
    user_addresses::table
        .filter(user_addresses::workspace_id.eq(pinned_workspace()))
        .filter(user_addresses::id.gt(after_id))
        .order(user_addresses::id.asc())
        .limit(limit)
        .load(conn)
}

/// [`batch_after`] for the rows waiting for the geocoder.
pub fn waiting_after(
    conn: &mut DbConnection,
    after_id: i32,
    limit: i64,
) -> QueryResult<Vec<UserAddress>> {
    user_addresses::table
        .filter(user_addresses::workspace_id.eq(pinned_workspace()))
        .filter(user_addresses::address_hash.is_not_null())
        .filter(user_addresses::geocoded_hash.is_distinct_from(user_addresses::address_hash))
        .filter(user_addresses::id.gt(after_id))
        .order(user_addresses::id.asc())
        .limit(limit)
        .load(conn)
}

/// How far the pinned workspace's addresses are placed, read from the rows.
pub fn counts(conn: &mut DbConnection) -> QueryResult<PinCounts> {
    let rows: Vec<UserAddress> = user_addresses::table
        .filter(user_addresses::workspace_id.eq(pinned_workspace()))
        .load(conn)?;
    let mut counts = PinCounts::default();
    for row in &rows {
        counts.add(view(row).status);
    }
    Ok(counts)
}

/// A workspace whose map is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapWorkspace {
    pub workspace_id: i32,
    /// When its map was last turned on: its row's last change, since the
    /// map is on. `None` when it is on by default.
    pub turned_on_at: Option<DateTime<Utc>>,
}

/// Every live workspace whose map is on, by the same rule as
/// `workspace_features::resolve`. Reads across workspaces: the background
/// job calls it on the bypass role. Empty while location is off for the
/// server.
pub fn workspaces_with_map_on(conn: &mut DbConnection) -> QueryResult<Vec<MapWorkspace>> {
    if !Feature::Maps.offered() {
        return Ok(Vec::new());
    }
    let live: Vec<i32> = workspaces::table
        .filter(workspaces::archived_at.is_null())
        .select(workspaces::id)
        .order(workspaces::id.asc())
        .load(conn)?;
    let chosen: Vec<(i32, String, DateTime<Utc>)> = workspace_features::table
        .filter(workspace_features::feature.eq(Feature::Maps.key()))
        .select((
            workspace_features::workspace_id,
            workspace_features::state,
            workspace_features::updated_at,
        ))
        .load(conn)?;
    Ok(live
        .into_iter()
        .filter_map(|workspace_id| {
            let row = chosen.iter().find(|r| r.0 == workspace_id);
            let state = FeatureMap::from_rows(row.map(|r| (Feature::Maps.key(), r.1.as_str())))
                .state(Feature::Maps);
            (state != FeatureState::Off).then(|| MapWorkspace {
                workspace_id,
                turned_on_at: row.map(|r| r.2),
            })
        })
        .collect())
}
