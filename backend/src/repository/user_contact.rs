//! User contact profiles + the per-workspace user custom-field schema.
//!
//! The schema is override-only: a `user_field_schema` row exists once an admin
//! customises it, otherwise reads fall back to `default_user_field_schema()`.
//! Profile rows hold the SCIM-Enterprise standard columns + the custom-field
//! values, validated against the effective schema at the handler boundary.
//!
//! These are NOT a sync aggregate today: the user DTO re-fetches, and contact
//! fields fold into the user sync payload in a later phase. Writes are audited
//! via each table's audit trigger.

use diesel::prelude::*;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::{
    DirectoryAddress, DirectoryContact, NewUserAddress, NewUserPhoneNumber, NewUserProfile,
    UserAddress, UserAddressInput, UserPhoneInput, UserPhoneNumber, UserProfile, UserProfileInput,
};
use crate::repository::{address_pins, pinned_workspace};
use crate::schema::{user_addresses, user_field_schema, user_phone_numbers, user_profiles};
use crate::services::custom_fields::order::{normalise_order, stored_order};

/// The built-in user custom-field schema applied when a workspace hasn't
/// customised one. vCard-aligned keys (office_location→ORG unit, gender→GENDER,
/// birthday→BDAY). `office_location` is `synced`: the directory sync feeds it
/// read-only. All are optional and admin-removable.
pub fn default_user_field_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "office_location": { "type": "string", "title": "Office location", "synced": true },
            "gender": { "type": "string", "title": "Gender", "enum": ["Male", "Female"], "x-allow-custom": true },
            "birthday": { "type": "string", "format": "date", "title": "Birthday" }
        }
    })
}

/// The workspace's effective user custom-field schema (stored override or the
/// code default). RLS scopes the row to the active workspace.
pub fn get_field_schema(conn: &mut DbConnection) -> QueryResult<Value> {
    let stored: Option<Value> = user_field_schema::table
        .select(user_field_schema::schema)
        .first(conn)
        .optional()?;
    Ok(stored.unwrap_or_else(default_user_field_schema))
}

/// The effective schema with its fields' display order (a permutation of its
/// keys; the code default shows in key order).
pub fn get_field_schema_with_order(conn: &mut DbConnection) -> QueryResult<(Value, Vec<String>)> {
    let stored: Option<(Value, Vec<Option<String>>)> = user_field_schema::table
        .select((user_field_schema::schema, user_field_schema::field_order))
        .first(conn)
        .optional()?;
    Ok(match stored {
        Some((schema, order)) => {
            let order = normalise_order(&schema, &stored_order(&order));
            (schema, order)
        }
        None => {
            let schema = default_user_field_schema();
            let order = normalise_order(&schema, &[]);
            (schema, order)
        }
    })
}

// sync-audit-only: user custom-field schema is workspace config (audited, picker re-fetches), not a sync aggregate
/// Upsert the workspace's user custom-field schema and its fields' display
/// order. Caller validates the schema shape first. `order` absent keeps the
/// stored order, with removed keys dropped and new ones appended. Returns the
/// stored schema and order.
pub fn set_field_schema(
    conn: &mut DbConnection,
    workspace_id: i32,
    schema: &Value,
    order: Option<Vec<String>>,
    actor: Option<Uuid>,
) -> QueryResult<(Value, Vec<String>)> {
    conn.transaction(|conn| {
        let order = match order {
            Some(order) => order,
            None => user_field_schema::table
                .select(user_field_schema::field_order)
                .for_no_key_update()
                .first::<Vec<Option<String>>>(conn)
                .optional()?
                .map(|order| stored_order(&order))
                .unwrap_or_default(),
        };
        let order = normalise_order(schema, &order);
        let (schema, order): (Value, Vec<Option<String>>) =
            diesel::insert_into(user_field_schema::table)
                .values((
                    user_field_schema::workspace_id.eq(workspace_id),
                    user_field_schema::schema.eq(schema),
                    user_field_schema::field_order.eq(&order),
                    user_field_schema::created_by.eq(actor),
                ))
                .on_conflict(user_field_schema::workspace_id)
                .do_update()
                .set((
                    user_field_schema::schema.eq(schema),
                    user_field_schema::field_order.eq(&order),
                ))
                .returning((user_field_schema::schema, user_field_schema::field_order))
                .get_result(conn)?;
        Ok((schema, stored_order(&order)))
    })
}

/// The active workspace's profile row for a user, if any.
pub fn get_profile(conn: &mut DbConnection, user_uuid: Uuid) -> QueryResult<Option<UserProfile>> {
    user_profiles::table
        .filter(user_profiles::workspace_id.eq(pinned_workspace()))
        .filter(user_profiles::user_uuid.eq(user_uuid))
        .first(conn)
        .optional()
}

/// (user_uuid, custom_fields) for every profile in the workspace. Used to
/// revalidate stored values before applying a schema change.
pub fn list_profile_custom_fields(conn: &mut DbConnection) -> QueryResult<Vec<(Uuid, Value)>> {
    user_profiles::table
        .select((user_profiles::user_uuid, user_profiles::custom_fields))
        .load(conn)
}

/// O7: the per-workspace persona overrides for a user in the ACTIVE workspace.
/// Both fields are `None` unless a non-empty override is set.
#[derive(Debug, Default, Clone)]
pub struct PersonaOverride {
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
}

/// Batch-load the per-workspace persona overrides (display name + avatar)
/// together in one pass. `user_profiles` is RLS-scoped to `app.workspace_id`,
/// so no workspace arg is needed and a missing/blank workspace GUC yields no
/// overrides (fall back to the global user record). Only non-empty values
/// populate a field; the map omits users with no override at all. Every render
/// funnel (single and batch) MUST apply both fields so a workspace persona
/// name and avatar stay together on list/roster/picker surfaces, not just the
/// single-record profile fetch.
pub fn persona_overrides(
    conn: &mut DbConnection,
    user_uuids: &[Uuid],
) -> QueryResult<std::collections::HashMap<Uuid, PersonaOverride>> {
    use crate::schema::user_profiles::dsl as up;
    use diesel::prelude::*;
    if user_uuids.is_empty() {
        return Ok(std::collections::HashMap::new());
    }
    let rows: Vec<(Uuid, Option<String>, Option<String>)> = up::user_profiles
        .filter(up::user_uuid.eq_any(user_uuids))
        .select((up::user_uuid, up::display_name, up::avatar_url))
        .load(conn)?;
    let clean = |s: Option<String>| s.map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
    Ok(rows
        .into_iter()
        .filter_map(|(uuid, name, avatar)| {
            let o = PersonaOverride {
                display_name: clean(name),
                avatar_url: clean(avatar),
            };
            (o.display_name.is_some() || o.avatar_url.is_some()).then_some((uuid, o))
        })
        .collect())
}

// sync-audit-only: user profile is per-(user,workspace) contact data (audited); contact fields fold into the user sync payload in a later phase
/// Upsert the manual side of a user's profile. `directory_synced` is never
/// changed here (Graph owns it); the caller preserves synced standard columns.
pub fn upsert_profile(
    conn: &mut DbConnection,
    user_uuid: Uuid,
    input: &UserProfileInput,
    actor: Option<Uuid>,
) -> QueryResult<UserProfile> {
    diesel::insert_into(user_profiles::table)
        .values(NewUserProfile {
            user_uuid,
            job_title: input.job_title.clone(),
            organization: input.organization.clone(),
            department: input.department.clone(),
            custom_fields: input.custom_fields.clone(),
            directory_synced: false,
            created_by: actor,
            display_name: input.display_name.clone(),
            avatar_url: input.avatar_url.clone(),
        })
        .on_conflict((user_profiles::workspace_id, user_profiles::user_uuid))
        .do_update()
        .set((
            user_profiles::job_title.eq(input.job_title.clone()),
            user_profiles::organization.eq(input.organization.clone()),
            user_profiles::department.eq(input.department.clone()),
            user_profiles::custom_fields.eq(input.custom_fields.clone()),
            user_profiles::display_name.eq(input.display_name.clone()),
            user_profiles::avatar_url.eq(input.avatar_url.clone()),
        ))
        .get_result(conn)
}

// sync-audit-only: user profile is per-(user,workspace) contact data (audited); contact fields fold into the user sync payload in a later phase
/// Give someone a display name in the active workspace unless they already
/// have one. For an account that joins a workspace on someone else's say-so,
/// so the workspace shows the name it was given rather than the account's own.
pub fn set_display_name_if_unset(
    conn: &mut DbConnection,
    user_uuid: Uuid,
    display_name: &str,
    actor: Option<Uuid>,
) -> QueryResult<()> {
    diesel::insert_into(user_profiles::table)
        .values(NewUserProfile {
            user_uuid,
            job_title: None,
            organization: None,
            department: None,
            custom_fields: serde_json::json!({}),
            directory_synced: false,
            created_by: actor,
            display_name: Some(display_name.to_string()),
            avatar_url: None,
        })
        .on_conflict((user_profiles::workspace_id, user_profiles::user_uuid))
        .do_nothing()
        .execute(conn)?;
    diesel::update(
        user_profiles::table
            .filter(user_profiles::user_uuid.eq(user_uuid))
            .filter(user_profiles::display_name.is_null()),
    )
    .set(user_profiles::display_name.eq(display_name))
    .execute(conn)?;
    Ok(())
}

/// Where someone's profile in the active workspace stands, for an import
/// that fills what is empty and leaves what isn't.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContactStanding {
    /// Their organization here, when one is set.
    pub organization: Option<String>,
    /// A directory sync owns the profile, so an import writes nothing to it.
    pub directory_synced: bool,
    /// They have a phone here already.
    pub has_phone: bool,
}

/// [`ContactStanding`] for each of `user_uuids` in the active workspace.
/// Everyone is in the answer; someone with no profile or phone here has the
/// default.
pub fn contact_standing(
    conn: &mut DbConnection,
    user_uuids: &[Uuid],
) -> QueryResult<std::collections::HashMap<Uuid, ContactStanding>> {
    let mut out: std::collections::HashMap<Uuid, ContactStanding> = user_uuids
        .iter()
        .map(|u| (*u, ContactStanding::default()))
        .collect();
    if user_uuids.is_empty() {
        return Ok(out);
    }
    let profiles: Vec<(Uuid, Option<String>, bool)> = user_profiles::table
        .filter(user_profiles::workspace_id.eq(pinned_workspace()))
        .filter(user_profiles::user_uuid.eq_any(user_uuids))
        .select((
            user_profiles::user_uuid,
            user_profiles::organization,
            user_profiles::directory_synced,
        ))
        .load(conn)?;
    for (uuid, organization, synced) in profiles {
        let s = out.entry(uuid).or_default();
        s.organization = organization.filter(|o| !o.trim().is_empty());
        s.directory_synced = synced;
    }
    let phones: Vec<Uuid> = user_phone_numbers::table
        .filter(user_phone_numbers::workspace_id.eq(pinned_workspace()))
        .filter(user_phone_numbers::user_uuid.eq_any(user_uuids))
        .select(user_phone_numbers::user_uuid)
        .distinct()
        .load(conn)?;
    for uuid in phones {
        out.entry(uuid).or_default().has_phone = true;
    }
    Ok(out)
}

/// What [`fill_organization_if_unset`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrganizationFill {
    Filled,
    /// They have an organization here already: kept.
    AlreadySet,
    /// A directory sync owns the profile: nothing written.
    DirectorySynced,
}

// sync-audit-only: user profile is per-(user,workspace) contact data (audited); contact fields fold into the user sync payload in a later phase
/// Give someone an organization in the active workspace unless they have
/// one, or a directory sync owns their profile (it writes the organization
/// on every run). For an import that fills what is empty: a value someone
/// cleared or set here is theirs.
pub fn fill_organization_if_unset(
    conn: &mut DbConnection,
    user_uuid: Uuid,
    organization: &str,
) -> QueryResult<OrganizationFill> {
    let current = contact_standing(conn, &[user_uuid])?
        .remove(&user_uuid)
        .unwrap_or_default();
    if current.directory_synced {
        return Ok(OrganizationFill::DirectorySynced);
    }
    if current.organization.is_some() {
        return Ok(OrganizationFill::AlreadySet);
    }
    diesel::insert_into(user_profiles::table)
        .values(NewUserProfile {
            user_uuid,
            job_title: None,
            organization: None,
            department: None,
            custom_fields: serde_json::json!({}),
            directory_synced: false,
            created_by: None,
            display_name: None,
            avatar_url: None,
        })
        .on_conflict((user_profiles::workspace_id, user_profiles::user_uuid))
        .do_nothing()
        .execute(conn)?;
    let written = diesel::update(
        user_profiles::table
            .filter(user_profiles::workspace_id.eq(pinned_workspace()))
            .filter(user_profiles::user_uuid.eq(user_uuid))
            .filter(user_profiles::directory_synced.eq(false))
            .filter(
                user_profiles::organization
                    .is_null()
                    .or(user_profiles::organization.eq("")),
            ),
    )
    .set(user_profiles::organization.eq(organization))
    .execute(conn)?;
    Ok(if written > 0 {
        OrganizationFill::Filled
    } else {
        OrganizationFill::AlreadySet
    })
}

// sync-audit-only: user phone is per-(user,workspace) contact data (audited); folds into the user sync payload in a later phase
/// Give someone a phone in the active workspace when they have none and no
/// directory sync owns their profile: a manual `other` row, their primary,
/// editable here like one typed in. The row's id, or None when nothing was
/// written.
pub fn add_phone_if_none(
    conn: &mut DbConnection,
    user_uuid: Uuid,
    phone: &str,
) -> QueryResult<Option<i32>> {
    let current = contact_standing(conn, &[user_uuid])?
        .remove(&user_uuid)
        .unwrap_or_default();
    if current.directory_synced || current.has_phone {
        return Ok(None);
    }
    let row: UserPhoneNumber = diesel::insert_into(user_phone_numbers::table)
        .values(NewUserPhoneNumber {
            user_uuid,
            phone: phone.to_string(),
            phone_type: "other".to_string(),
            is_primary: true,
            source: None,
            label: None,
            created_by: None,
        })
        .get_result(conn)?;
    Ok(Some(row.id))
}

// sync-audit-only: user profile is per-(user,workspace) contact data (audited); contact fields fold into the user sync payload in a later phase
/// Set someone's display name in the active workspace from its directory,
/// creating their profile row if they have none. For a directory sync whose
/// person's account another workspace also holds, so the directory names them
/// here without renaming the account. The upsert's conflict target is the
/// active workspace's row, so an elevated sync writes only that one.
pub fn set_directory_display_name(
    conn: &mut DbConnection,
    user_uuid: Uuid,
    display_name: &str,
) -> QueryResult<()> {
    let current = get_profile(conn, user_uuid)?.and_then(|p| p.display_name);
    if current.as_deref() == Some(display_name) {
        return Ok(());
    }
    diesel::insert_into(user_profiles::table)
        .values(NewUserProfile {
            user_uuid,
            job_title: None,
            organization: None,
            department: None,
            custom_fields: serde_json::json!({}),
            directory_synced: true,
            created_by: None,
            display_name: Some(display_name.to_string()),
            avatar_url: None,
        })
        .on_conflict((user_profiles::workspace_id, user_profiles::user_uuid))
        .do_update()
        .set(user_profiles::display_name.eq(display_name))
        .execute(conn)?;
    Ok(())
}

// sync-audit-only: user profile is per-(user,workspace) contact data (audited); contact fields fold into the user sync payload in a later phase
/// Set (or clear) someone's manager in this workspace, creating their profile
/// row if they have none.
pub fn set_manager(
    conn: &mut DbConnection,
    user_uuid: Uuid,
    manager_uuid: Option<Uuid>,
    actor: Option<Uuid>,
) -> QueryResult<UserProfile> {
    diesel::insert_into(user_profiles::table)
        .values((
            user_profiles::user_uuid.eq(user_uuid),
            user_profiles::custom_fields.eq(serde_json::json!({})),
            user_profiles::directory_synced.eq(false),
            user_profiles::created_by.eq(actor),
            user_profiles::manager_uuid.eq(manager_uuid),
        ))
        .on_conflict((user_profiles::workspace_id, user_profiles::user_uuid))
        .do_update()
        .set(user_profiles::manager_uuid.eq(manager_uuid))
        .get_result(conn)
}

/// Someone's manager in this workspace, if one is set.
pub fn manager_of(conn: &mut DbConnection, user_uuid: Uuid) -> QueryResult<Option<Uuid>> {
    Ok(user_profiles::table
        .filter(user_profiles::user_uuid.eq(user_uuid))
        .select(user_profiles::manager_uuid)
        .first::<Option<Uuid>>(conn)
        .optional()?
        .flatten())
}

// ---- Phones (multi-valued, typed, workspace-scoped) ------------------------

pub fn list_phones(conn: &mut DbConnection, user_uuid: Uuid) -> QueryResult<Vec<UserPhoneNumber>> {
    user_phone_numbers::table
        .filter(user_phone_numbers::user_uuid.eq(user_uuid))
        .order((
            user_phone_numbers::is_primary.desc(),
            user_phone_numbers::id.asc(),
        ))
        .load(conn)
}

pub fn get_phone(conn: &mut DbConnection, id: i32) -> QueryResult<Option<UserPhoneNumber>> {
    user_phone_numbers::table.find(id).first(conn).optional()
}

fn clear_primary_phones(conn: &mut DbConnection, user_uuid: Uuid) -> QueryResult<usize> {
    diesel::update(
        user_phone_numbers::table
            .filter(user_phone_numbers::user_uuid.eq(user_uuid))
            .filter(user_phone_numbers::is_primary.eq(true)),
    )
    .set(user_phone_numbers::is_primary.eq(false))
    .execute(conn)
}

// sync-audit-only: user phone is per-(user,workspace) contact data (audited); folds into the user sync payload in a later phase
pub fn create_phone(
    conn: &mut DbConnection,
    user_uuid: Uuid,
    input: &UserPhoneInput,
    source: Option<String>,
    actor: Option<Uuid>,
) -> QueryResult<UserPhoneNumber> {
    conn.transaction(|conn| {
        if input.is_primary {
            clear_primary_phones(conn, user_uuid)?;
        }
        diesel::insert_into(user_phone_numbers::table)
            .values(NewUserPhoneNumber {
                user_uuid,
                phone: input.phone.clone(),
                phone_type: input.phone_type.clone(),
                is_primary: input.is_primary,
                source,
                label: input.label.clone(),
                created_by: actor,
            })
            .get_result(conn)
    })
}

// sync-audit-only: user phone is per-(user,workspace) contact data (audited); folds into the user sync payload in a later phase
pub fn update_phone(
    conn: &mut DbConnection,
    id: i32,
    user_uuid: Uuid,
    input: &UserPhoneInput,
) -> QueryResult<UserPhoneNumber> {
    conn.transaction(|conn| {
        if input.is_primary {
            clear_primary_phones(conn, user_uuid)?;
        }
        diesel::update(user_phone_numbers::table.find(id))
            .set((
                user_phone_numbers::phone.eq(input.phone.clone()),
                user_phone_numbers::phone_type.eq(input.phone_type.clone()),
                user_phone_numbers::is_primary.eq(input.is_primary),
                user_phone_numbers::label.eq(input.label.clone()),
            ))
            .get_result(conn)
    })
}

// sync-audit-only: user phone is per-(user,workspace) contact data (audited); folds into the user sync payload in a later phase
pub fn delete_phone(conn: &mut DbConnection, id: i32) -> QueryResult<usize> {
    diesel::delete(user_phone_numbers::table.find(id)).execute(conn)
}

// ---- Addresses (multi-valued, typed, workspace-scoped) ---------------------

pub fn list_addresses(conn: &mut DbConnection, user_uuid: Uuid) -> QueryResult<Vec<UserAddress>> {
    user_addresses::table
        .filter(user_addresses::user_uuid.eq(user_uuid))
        .order((user_addresses::is_primary.desc(), user_addresses::id.asc()))
        .load(conn)
}

pub fn get_address(conn: &mut DbConnection, id: i32) -> QueryResult<Option<UserAddress>> {
    user_addresses::table.find(id).first(conn).optional()
}

fn clear_primary_addresses(conn: &mut DbConnection, user_uuid: Uuid) -> QueryResult<usize> {
    diesel::update(
        user_addresses::table
            .filter(user_addresses::user_uuid.eq(user_uuid))
            .filter(user_addresses::is_primary.eq(true)),
    )
    .set(user_addresses::is_primary.eq(false))
    .execute(conn)
}

/// The address part of `input`, as the normaliser reads it.
fn input_fields(input: &UserAddressInput) -> crate::services::location::AddressFields {
    address_pins::fields_of(
        input.street.as_deref(),
        input.city.as_deref(),
        input.region.as_deref(),
        input.postal_code.as_deref(),
        input.country.as_deref(),
    )
}

// sync-audit-only: user address is per-(user,workspace) contact data (audited); folds into the user sync payload in a later phase
/// Add an address. With `map_on` (the workspace keeps pins) the new row
/// records its text's hash and waits for the geocoder; without it, no pin
/// column is written.
pub fn create_address(
    conn: &mut DbConnection,
    user_uuid: Uuid,
    input: &UserAddressInput,
    source: Option<String>,
    actor: Option<Uuid>,
    map_on: bool,
) -> QueryResult<UserAddress> {
    conn.transaction(|conn| {
        if input.is_primary {
            clear_primary_addresses(conn, user_uuid)?;
        }
        let address_hash = if map_on {
            address_pins::plan(None, &input_fields(input)).address_hash
        } else {
            None
        };
        diesel::insert_into(user_addresses::table)
            .values(NewUserAddress {
                user_uuid,
                address_type: input.address_type.clone(),
                is_primary: input.is_primary,
                street: input.street.clone(),
                city: input.city.clone(),
                region: input.region.clone(),
                postal_code: input.postal_code.clone(),
                country: input.country.clone(),
                source,
                label: input.label.clone(),
                created_by: actor,
                address_hash,
            })
            .get_result(conn)
    })
}

// sync-audit-only: user address is per-(user,workspace) contact data (audited); folds into the user sync payload in a later phase
/// Edit an address. With `map_on`, text that hashes as before keeps its pin
/// (a hand-set one too), and new text drops it and waits for the geocoder;
/// without it, no pin column is written.
pub fn update_address(
    conn: &mut DbConnection,
    id: i32,
    user_uuid: Uuid,
    input: &UserAddressInput,
    map_on: bool,
) -> QueryResult<UserAddress> {
    conn.transaction(|conn| {
        if input.is_primary {
            clear_primary_addresses(conn, user_uuid)?;
        }
        let text = (
            user_addresses::address_type.eq(input.address_type.clone()),
            user_addresses::is_primary.eq(input.is_primary),
            user_addresses::street.eq(input.street.clone()),
            user_addresses::city.eq(input.city.clone()),
            user_addresses::region.eq(input.region.clone()),
            user_addresses::postal_code.eq(input.postal_code.clone()),
            user_addresses::country.eq(input.country.clone()),
            user_addresses::label.eq(input.label.clone()),
        );
        let target = user_addresses::table.find(id);
        if !map_on {
            return diesel::update(target).set(text).get_result(conn);
        }
        let before = get_address(conn, id)?;
        let pin = address_pins::plan(before.as_ref(), &input_fields(input));
        diesel::update(target).set((text, &pin)).get_result(conn)
    })
}

// sync-audit-only: user address is per-(user,workspace) contact data (audited); folds into the user sync payload in a later phase
pub fn delete_address(conn: &mut DbConnection, id: i32) -> QueryResult<usize> {
    diesel::delete(user_addresses::table.find(id)).execute(conn)
}

// ---- Directory sync surfacing ----------------------------------------------

// sync-audit-only: directory sync writes contact data (audited); folds into the user sync payload in a later phase
/// Apply directory-imported contact fields for a user: the standard profile
/// columns + `office_location` (merged into custom_fields, preserving manual
/// keys) with `directory_synced=true`, and the phone/address rows tagged with
/// this transport's `source` (e.g. "microsoft", "ldap", "scim"), replaced
/// wholesale. Manual rows and rows owned by OTHER transports are left untouched,
/// so a workspace can run more than one directory source. Everything is in the
/// connection's pinned workspace, which the syncs that run elevated rely on.
/// One transaction.
pub fn apply_directory_contact(
    conn: &mut DbConnection,
    user_uuid: Uuid,
    source: &str,
    contact: &DirectoryContact,
    actor: Option<Uuid>,
) -> QueryResult<()> {
    conn.transaction(|conn| {
        // Profile: standard cols + office_location into custom_fields (preserve
        // manual keys), flagged directory_synced.
        let existing = get_profile(conn, user_uuid)?;
        let mut cf = existing
            .as_ref()
            .map(|p| p.custom_fields.clone())
            .unwrap_or_else(|| json!({}));
        if let Some(obj) = cf.as_object_mut() {
            match &contact.office_location {
                Some(v) => {
                    obj.insert("office_location".to_string(), json!(v));
                }
                None => {
                    obj.remove("office_location");
                }
            }
        }
        diesel::insert_into(user_profiles::table)
            .values(NewUserProfile {
                user_uuid,
                job_title: contact.job_title.clone(),
                organization: contact.organization.clone(),
                department: contact.department.clone(),
                custom_fields: cf.clone(),
                directory_synced: true,
                created_by: actor,
                // Directory sync doesn't own the persona overrides; on an
                // existing row the do_update below leaves display_name and
                // avatar_url intact.
                display_name: None,
                avatar_url: None,
            })
            .on_conflict((user_profiles::workspace_id, user_profiles::user_uuid))
            .do_update()
            .set((
                user_profiles::job_title.eq(contact.job_title.clone()),
                user_profiles::organization.eq(contact.organization.clone()),
                user_profiles::department.eq(contact.department.clone()),
                user_profiles::custom_fields.eq(cf),
                user_profiles::directory_synced.eq(true),
            ))
            .execute(conn)?;

        // Phones: replace this source's rows, leave manual + other sources.
        diesel::delete(
            user_phone_numbers::table
                .filter(user_phone_numbers::workspace_id.eq(pinned_workspace()))
                .filter(user_phone_numbers::user_uuid.eq(user_uuid))
                .filter(user_phone_numbers::source.eq(source)),
        )
        .execute(conn)?;
        for (phone, phone_type) in &contact.phones {
            diesel::insert_into(user_phone_numbers::table)
                .values(NewUserPhoneNumber {
                    user_uuid,
                    phone: phone.clone(),
                    phone_type: phone_type.clone(),
                    is_primary: false,
                    source: Some(source.to_string()),
                    label: None,
                    created_by: actor,
                })
                .execute(conn)?;
        }

        apply_directory_address(conn, user_uuid, source, contact.address.as_ref(), actor)
    })
}

/// This source's address row for a person, kept in place: the same text
/// writes nothing, changed text updates the row (so its id, and a pin set
/// by hand, stay while the text hashes as before), and an address the
/// directory no longer has is deleted. Manual rows and other sources' rows
/// are left alone. While the workspace keeps pins, changed text drops the
/// pin and waits for the background geocoder; nothing is geocoded here, so a
/// sync of thousands of people costs no searches.
fn apply_directory_address(
    conn: &mut DbConnection,
    user_uuid: Uuid,
    source: &str,
    address: Option<&DirectoryAddress>,
    actor: Option<Uuid>,
) -> QueryResult<()> {
    let existing: Vec<UserAddress> = user_addresses::table
        .filter(user_addresses::workspace_id.eq(pinned_workspace()))
        .filter(user_addresses::user_uuid.eq(user_uuid))
        .filter(user_addresses::source.eq(source))
        .order(user_addresses::id.asc())
        .load(conn)?;
    let (kept, extra) = match (address, existing.split_first()) {
        (Some(_), Some((first, rest))) => (Some(first), rest),
        _ => (None, existing.as_slice()),
    };
    let extra: Vec<i32> = extra.iter().map(|row| row.id).collect();
    if !extra.is_empty() {
        diesel::delete(user_addresses::table.filter(user_addresses::id.eq_any(extra)))
            .execute(conn)?;
    }
    let Some(addr) = address else {
        return Ok(());
    };
    let text = address_pins::fields_of(
        addr.street.as_deref(),
        addr.city.as_deref(),
        addr.region.as_deref(),
        addr.postal_code.as_deref(),
        addr.country.as_deref(),
    );
    let map_on = address_pins::map_on(conn)?;
    match kept {
        None => {
            let address_hash = if map_on {
                address_pins::plan(None, &text).address_hash
            } else {
                None
            };
            diesel::insert_into(user_addresses::table)
                .values(NewUserAddress {
                    user_uuid,
                    address_type: "work".to_string(),
                    is_primary: false,
                    street: addr.street.clone(),
                    city: addr.city.clone(),
                    region: addr.region.clone(),
                    postal_code: addr.postal_code.clone(),
                    country: addr.country.clone(),
                    source: Some(source.to_string()),
                    label: None,
                    created_by: actor,
                    address_hash,
                })
                .execute(conn)?;
        }
        Some(row) => {
            let same = row.street == addr.street
                && row.city == addr.city
                && row.region == addr.region
                && row.postal_code == addr.postal_code
                && row.country == addr.country;
            if same {
                return Ok(());
            }
            let columns = (
                user_addresses::street.eq(addr.street.clone()),
                user_addresses::city.eq(addr.city.clone()),
                user_addresses::region.eq(addr.region.clone()),
                user_addresses::postal_code.eq(addr.postal_code.clone()),
                user_addresses::country.eq(addr.country.clone()),
            );
            let target = user_addresses::table.find(row.id);
            if map_on {
                let pin = address_pins::plan(Some(row), &text);
                diesel::update(target).set((columns, &pin)).execute(conn)?;
            } else {
                diesel::update(target).set(columns).execute(conn)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {

    #[test]
    fn a_manager_is_set_and_cleared_without_touching_the_rest_of_the_profile() {
        let mut conn = crate::test_helpers::setup_test_connection();
        let person =
            crate::test_helpers::TestFixtures::create_user(&mut conn, "mgr_person", "user");
        let boss = crate::test_helpers::TestFixtures::create_user(&mut conn, "mgr_boss", "user");
        assert_eq!(manager_of(&mut conn, person.uuid).unwrap(), None);

        set_manager(&mut conn, person.uuid, Some(boss.uuid), None).unwrap();
        assert_eq!(manager_of(&mut conn, person.uuid).unwrap(), Some(boss.uuid));

        let profile = set_manager(&mut conn, person.uuid, None, None).unwrap();
        assert_eq!(profile.manager_uuid, None);
        assert_eq!(manager_of(&mut conn, person.uuid).unwrap(), None);
    }
    use super::*;
    use crate::models::{DirectoryAddress, UserPhoneInput};
    use crate::test_helpers::{setup_test_connection, TestFixtures};

    #[test]
    fn field_schema_defaults_then_overrides() {
        let mut conn = setup_test_connection();
        // Default applies until an admin stores an override.
        let def = get_field_schema(&mut conn).unwrap();
        assert_eq!(def["properties"]["office_location"]["synced"], json!(true));

        let custom = json!({
            "type": "object",
            "properties": { "year_level": { "type": "string", "title": "Year level" } }
        });
        let (stored, order) = set_field_schema(&mut conn, 1, &custom, None, None).unwrap();
        assert_eq!(stored["properties"]["year_level"]["title"], "Year level");
        assert_eq!(order, ["year_level"]);
        assert_eq!(get_field_schema(&mut conn).unwrap(), custom);
    }

    #[test]
    fn field_order_is_kept_and_follows_the_keys() {
        let mut conn = setup_test_connection();
        // The default shows in key order.
        let (_, order) = get_field_schema_with_order(&mut conn).unwrap();
        assert_eq!(order, ["birthday", "gender", "office_location"]);

        let schema = json!({
            "type": "object",
            "properties": {
                "a": { "type": "string" },
                "b": { "type": "string" },
                "c": { "type": "string" }
            }
        });
        let order = |keys: &[&str]| Some(keys.iter().map(ToString::to_string).collect());
        let (_, stored) =
            set_field_schema(&mut conn, 1, &schema, order(&["c", "a"]), None).unwrap();
        assert_eq!(stored, ["c", "a", "b"]);
        assert_eq!(
            get_field_schema_with_order(&mut conn).unwrap().1,
            ["c", "a", "b"]
        );

        // A schema saved without an order keeps the stored one.
        let fewer = json!({
            "type": "object",
            "properties": { "a": { "type": "string" }, "c": { "type": "string" }, "d": { "type": "string" } }
        });
        let (_, stored) = set_field_schema(&mut conn, 1, &fewer, None, None).unwrap();
        assert_eq!(stored, ["c", "a", "d"]);
    }

    #[test]
    fn display_name_override_set_read_overlay_and_cleared() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "Global Name", "user");

        // No profile row -> no override.
        assert!(persona_overrides(&mut conn, &[user.uuid])
            .unwrap()
            .is_empty());

        // Set a per-workspace persona -> resolver returns it and the
        // persona-aware user map overlays it onto the global name.
        upsert_profile(
            &mut conn,
            user.uuid,
            &UserProfileInput {
                job_title: None,
                organization: None,
                department: None,
                custom_fields: json!({}),
                display_name: Some("Workspace Persona".into()),
                avatar_url: None,
            },
            Some(user.uuid),
        )
        .unwrap();
        let over = persona_overrides(&mut conn, &[user.uuid]).unwrap();
        assert_eq!(
            over.get(&user.uuid).and_then(|p| p.display_name.as_deref()),
            Some("Workspace Persona")
        );
        let map =
            crate::repository::users::get_user_map_by_uuids_with_persona(&[user.uuid], &mut conn)
                .unwrap();
        assert_eq!(map.get(&user.uuid).unwrap().name, "Workspace Persona");

        // Clear it -> resolver drops it, map falls back to the global name.
        upsert_profile(
            &mut conn,
            user.uuid,
            &UserProfileInput {
                job_title: None,
                organization: None,
                department: None,
                custom_fields: json!({}),
                display_name: None,
                avatar_url: None,
            },
            Some(user.uuid),
        )
        .unwrap();
        assert!(persona_overrides(&mut conn, &[user.uuid])
            .unwrap()
            .is_empty());
        let map =
            crate::repository::users::get_user_map_by_uuids_with_persona(&[user.uuid], &mut conn)
                .unwrap();
        assert_eq!(map.get(&user.uuid).unwrap().name, "Global Name");
    }

    // Blocker-4 regression: a per-workspace avatar override must reach BOTH the
    // single-record funnel and the batch/persona map, with the global thumb
    // cleared, so a persona name and avatar never split across surfaces.
    #[test]
    fn avatar_override_applies_on_single_and_batch_paths() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "Avatar User", "user");

        upsert_profile(
            &mut conn,
            user.uuid,
            &UserProfileInput {
                job_title: None,
                organization: None,
                department: None,
                custom_fields: json!({}),
                display_name: None,
                avatar_url: Some("https://cdn/persona.png".into()),
            },
            Some(user.uuid),
        )
        .unwrap();

        // Single-record funnel.
        let fresh = crate::repository::users::get_user_by_uuid(&user.uuid, &mut conn).unwrap();
        let single = crate::repository::user_helpers::get_user_with_primary_email(fresh, &mut conn);
        assert_eq!(
            single.avatar_url.as_deref(),
            Some("https://cdn/persona.png")
        );
        assert_eq!(single.avatar_thumb, None, "override must clear the thumb");

        // Batch/persona map.
        let map =
            crate::repository::users::get_user_map_by_uuids_with_persona(&[user.uuid], &mut conn)
                .unwrap();
        let mapped = map.get(&user.uuid).unwrap();
        assert_eq!(
            mapped.avatar_url.as_deref(),
            Some("https://cdn/persona.png")
        );
        assert_eq!(mapped.avatar_thumb, None);
    }

    #[test]
    fn profile_upsert_roundtrip() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "Profile User", "user");
        assert!(get_profile(&mut conn, user.uuid).unwrap().is_none());

        let saved = upsert_profile(
            &mut conn,
            user.uuid,
            &UserProfileInput {
                job_title: Some("Tech".into()),
                organization: Some("Acme".into()),
                department: Some("IT".into()),
                custom_fields: json!({ "gender": "x" }),
                display_name: None,
                avatar_url: None,
            },
            Some(user.uuid),
        )
        .unwrap();
        assert_eq!(saved.job_title.as_deref(), Some("Tech"));
        assert!(!saved.directory_synced);

        let updated = upsert_profile(
            &mut conn,
            user.uuid,
            &UserProfileInput {
                job_title: Some("Lead".into()),
                organization: None,
                department: Some("IT".into()),
                custom_fields: json!({ "gender": "y" }),
                display_name: None,
                avatar_url: None,
            },
            Some(user.uuid),
        )
        .unwrap();
        assert_eq!(updated.job_title.as_deref(), Some("Lead"));
        assert_eq!(updated.organization, None);
        assert_eq!(updated.custom_fields["gender"], "y");
    }

    fn phone(value: &str, ty: &str, primary: bool) -> UserPhoneInput {
        UserPhoneInput {
            phone: value.into(),
            phone_type: ty.into(),
            is_primary: primary,
            label: None,
        }
    }

    #[test]
    fn phone_create_enforces_single_primary() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "Phone User", "user");

        create_phone(
            &mut conn,
            user.uuid,
            &phone("111", "work", true),
            None,
            None,
        )
        .unwrap();
        create_phone(
            &mut conn,
            user.uuid,
            &phone("222", "mobile", true),
            None,
            None,
        )
        .unwrap();

        let phones = list_phones(&mut conn, user.uuid).unwrap();
        assert_eq!(phones.len(), 2);
        assert_eq!(
            phones.iter().filter(|p| p.is_primary).count(),
            1,
            "the partial-unique index + clear_primary keep exactly one primary"
        );
        assert_eq!(phones.iter().find(|p| p.is_primary).unwrap().phone, "222");
    }

    #[test]
    fn directory_contact_replaces_synced_keeps_manual() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "Sync User", "user");

        // A manually-added phone the sync must never touch.
        create_phone(
            &mut conn,
            user.uuid,
            &phone("manual", "mobile", false),
            None,
            None,
        )
        .unwrap();

        let contact = DirectoryContact {
            job_title: Some("Engineer".into()),
            organization: Some("Acme".into()),
            department: Some("R&D".into()),
            office_location: Some("B12".into()),
            phones: vec![("555".into(), "work".into())],
            address: Some(DirectoryAddress {
                street: Some("1 St".into()),
                city: Some("Town".into()),
                region: None,
                postal_code: None,
                country: None,
            }),
        };
        apply_directory_contact(&mut conn, user.uuid, "microsoft", &contact, None).unwrap();

        let prof = get_profile(&mut conn, user.uuid).unwrap().unwrap();
        assert!(prof.directory_synced);
        assert_eq!(prof.job_title.as_deref(), Some("Engineer"));
        assert_eq!(prof.custom_fields["office_location"], "B12");

        let phones = list_phones(&mut conn, user.uuid).unwrap();
        assert_eq!(phones.len(), 2);
        assert!(phones
            .iter()
            .any(|p| p.phone == "manual" && p.source.is_none()));
        assert!(phones
            .iter()
            .any(|p| p.phone == "555" && p.source.as_deref() == Some("microsoft")));
        assert_eq!(list_addresses(&mut conn, user.uuid).unwrap().len(), 1);

        // Re-sync: the microsoft phone is replaced, the manual one stays, and a
        // now-absent office_location is cleared.
        let contact2 = DirectoryContact {
            phones: vec![("777".into(), "work".into())],
            ..Default::default()
        };
        apply_directory_contact(&mut conn, user.uuid, "microsoft", &contact2, None).unwrap();

        let phones2 = list_phones(&mut conn, user.uuid).unwrap();
        assert_eq!(phones2.len(), 2);
        assert!(phones2.iter().any(|p| p.phone == "manual"));
        assert!(phones2.iter().any(|p| p.phone == "777"));
        assert!(!phones2.iter().any(|p| p.phone == "555"));

        let prof2 = get_profile(&mut conn, user.uuid).unwrap().unwrap();
        assert!(prof2
            .custom_fields
            .get("office_location")
            .map(|v| v.is_null())
            .unwrap_or(true));
    }

    #[test]
    fn list_profile_custom_fields_returns_stored() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "CF User", "user");
        upsert_profile(
            &mut conn,
            user.uuid,
            &UserProfileInput {
                job_title: None,
                organization: None,
                department: None,
                custom_fields: json!({ "gender": "z" }),
                display_name: None,
                avatar_url: None,
            },
            None,
        )
        .unwrap();

        let rows = list_profile_custom_fields(&mut conn).unwrap();
        assert!(rows
            .iter()
            .any(|(u, cf)| *u == user.uuid && cf["gender"] == "z"));
    }

    #[test]
    fn multiple_directory_sources_coexist() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "Multi Source", "user");

        let ms = DirectoryContact {
            phones: vec![("ms-phone".into(), "work".into())],
            ..Default::default()
        };
        let ldap = DirectoryContact {
            phones: vec![("ldap-phone".into(), "work".into())],
            ..Default::default()
        };
        apply_directory_contact(&mut conn, user.uuid, "microsoft", &ms, None).unwrap();
        apply_directory_contact(&mut conn, user.uuid, "ldap", &ldap, None).unwrap();

        // Both sources' rows are present — neither pass wiped the other's.
        let phones = list_phones(&mut conn, user.uuid).unwrap();
        assert_eq!(phones.len(), 2);
        assert!(phones
            .iter()
            .any(|p| p.phone == "ms-phone" && p.source.as_deref() == Some("microsoft")));
        assert!(phones
            .iter()
            .any(|p| p.phone == "ldap-phone" && p.source.as_deref() == Some("ldap")));

        // Re-running one source replaces only its own rows.
        let ldap2 = DirectoryContact {
            phones: vec![("ldap-phone-2".into(), "mobile".into())],
            ..Default::default()
        };
        apply_directory_contact(&mut conn, user.uuid, "ldap", &ldap2, None).unwrap();
        let phones2 = list_phones(&mut conn, user.uuid).unwrap();
        assert_eq!(phones2.len(), 2);
        assert!(phones2.iter().any(|p| p.phone == "ms-phone"));
        assert!(phones2.iter().any(|p| p.phone == "ldap-phone-2"));
        assert!(!phones2.iter().any(|p| p.phone == "ldap-phone"));
    }
}
