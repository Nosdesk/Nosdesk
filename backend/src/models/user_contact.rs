use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ---- Multi-valued contact: phones + addresses (workspace-scoped) -----------

fn default_phone_type() -> String {
    "work".to_string()
}
fn default_address_type() -> String {
    "work".to_string()
}

#[derive(Debug, Serialize, Queryable, Identifiable)]
#[diesel(table_name = crate::schema::user_phone_numbers)]
pub struct UserPhoneNumber {
    pub id: i32,
    pub user_uuid: Uuid,
    pub workspace_id: i32,
    pub phone: String,
    pub phone_type: String,
    pub is_primary: bool,
    /// NULL = manual, a provider name (e.g. "microsoft") = sync-owned/read-only.
    pub source: Option<String>,
    pub label: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub created_by: Option<Uuid>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = crate::schema::user_phone_numbers)]
pub struct NewUserPhoneNumber {
    pub user_uuid: Uuid,
    pub phone: String,
    pub phone_type: String,
    pub is_primary: bool,
    pub source: Option<String>,
    pub label: Option<String>,
    pub created_by: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct UserPhoneInput {
    pub phone: String,
    #[serde(default = "default_phone_type")]
    pub phone_type: String,
    #[serde(default)]
    pub is_primary: bool,
    pub label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Queryable, Identifiable)]
#[diesel(table_name = crate::schema::user_addresses)]
pub struct UserAddress {
    pub id: i32,
    pub user_uuid: Uuid,
    pub workspace_id: i32,
    pub address_type: String,
    pub is_primary: bool,
    pub street: Option<String>,
    pub city: Option<String>,
    pub region: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub source: Option<String>,
    pub label: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub created_by: Option<Uuid>,
    // The pin (location 1.2). Never serialised with the row: a response adds
    // the pin only while the workspace's map is on
    // (`services::location::pin::view`), and the hashes stay on the server.
    #[serde(skip)]
    pub latitude: Option<f64>,
    #[serde(skip)]
    pub longitude: Option<f64>,
    /// `house`, `street` or `locality`; `None` for a pin set by hand.
    #[serde(skip)]
    pub geocode_precision: Option<String>,
    /// The dataset the pin came from, or `manual`.
    #[serde(skip)]
    pub geocode_source: Option<String>,
    #[serde(skip)]
    pub geocode_place_confirmed: Option<bool>,
    #[serde(skip)]
    pub geocoded_at: Option<chrono::DateTime<chrono::Utc>>,
    /// The address hash the pin, or the finding that there is none, was
    /// settled for.
    #[serde(skip)]
    pub geocoded_hash: Option<String>,
    /// The hash of the address text when the map last saw it.
    #[serde(skip)]
    pub address_hash: Option<String>,
}

/// The pin columns of a `user_addresses` row, written together. Every field
/// is written, `None` as NULL.
#[derive(Debug, Clone, Default, PartialEq, AsChangeset)]
#[diesel(table_name = crate::schema::user_addresses, treat_none_as_null = true)]
pub struct UserAddressPin {
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub geocode_precision: Option<String>,
    pub geocode_source: Option<String>,
    pub geocode_place_confirmed: Option<bool>,
    pub geocoded_at: Option<chrono::DateTime<chrono::Utc>>,
    pub geocoded_hash: Option<String>,
    pub address_hash: Option<String>,
}

impl UserAddressPin {
    /// The row's pin columns as stored.
    pub fn of(row: &UserAddress) -> Self {
        Self {
            latitude: row.latitude,
            longitude: row.longitude,
            geocode_precision: row.geocode_precision.clone(),
            geocode_source: row.geocode_source.clone(),
            geocode_place_confirmed: row.geocode_place_confirmed,
            geocoded_at: row.geocoded_at,
            geocoded_hash: row.geocoded_hash.clone(),
            address_hash: row.address_hash.clone(),
        }
    }
}

#[derive(Debug, Insertable)]
#[diesel(table_name = crate::schema::user_addresses)]
pub struct NewUserAddress {
    pub user_uuid: Uuid,
    pub address_type: String,
    pub is_primary: bool,
    pub street: Option<String>,
    pub city: Option<String>,
    pub region: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub source: Option<String>,
    pub label: Option<String>,
    pub created_by: Option<Uuid>,
    /// Set only while the workspace's map is on.
    pub address_hash: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UserAddressInput {
    #[serde(default = "default_address_type")]
    pub address_type: String,
    #[serde(default)]
    pub is_primary: bool,
    pub street: Option<String>,
    pub city: Option<String>,
    pub region: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub label: Option<String>,
}

/// Contact fields imported from a directory sync (Entra/Graph), mapped into a
/// user's profile (standard cols + `office_location`) and source='microsoft'
/// phone/address rows. Plain struct — no Graph-layer dependency in the repo.
#[derive(Debug, Default)]
pub struct DirectoryContact {
    pub job_title: Option<String>,
    pub organization: Option<String>,
    pub department: Option<String>,
    pub office_location: Option<String>,
    /// (number, phone_type)
    pub phones: Vec<(String, String)>,
    pub address: Option<DirectoryAddress>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectoryAddress {
    pub street: Option<String>,
    pub city: Option<String>,
    pub region: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
}

/// A pin someone sets on an address by hand.
#[derive(Debug, Deserialize)]
pub struct AddressPinInput {
    pub latitude: f64,
    pub longitude: f64,
}
