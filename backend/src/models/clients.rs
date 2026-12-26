//! Clients: the organisations a workspace serves, NetBox's tenants (location
//! 1.2, P14). A label on sites, people, assets and tickets, read and written
//! only through `repository::places::clients`, which takes a `PlaceReader`
//! on every call.

use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::Serialize;
use uuid::Uuid;

use crate::schema::{client_domains, clients};

/// An organisation the workspace serves.
#[derive(Debug, Clone, Queryable, Selectable, Identifiable, Serialize)]
#[diesel(table_name = clients)]
pub struct Client {
    pub id: i32,
    #[serde(skip)]
    pub workspace_id: i32,
    pub name: String,
    pub code: Option<String>,
    /// Staff only.
    pub notes: Option<String>,
    pub external_ref: Option<String>,
    pub source: String,
    pub import_job_id: Option<Uuid>,
    pub archived_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub created_by: Option<Uuid>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = clients)]
pub struct NewClient {
    pub name: String,
    pub code: Option<String>,
    pub notes: Option<String>,
    pub external_ref: Option<String>,
    pub source: String,
    pub import_job_id: Option<Uuid>,
    pub created_by: Option<Uuid>,
}

/// An edit to a client. `None` leaves a column; `Some(None)` clears it.
#[derive(Debug, Default, AsChangeset)]
#[diesel(table_name = clients)]
pub struct ClientChanges {
    pub name: Option<String>,
    pub code: Option<Option<String>>,
    pub notes: Option<Option<String>>,
    pub external_ref: Option<Option<String>>,
    pub archived_at: Option<Option<DateTime<Utc>>>,
}

impl ClientChanges {
    /// Whether the edit changes nothing (Diesel refuses an empty `SET`).
    pub fn is_empty(&self) -> bool {
        self.name.is_none()
            && self.code.is_none()
            && self.notes.is_none()
            && self.external_ref.is_none()
            && self.archived_at.is_none()
    }
}

/// A mail domain that names a client.
#[derive(Debug, Clone, Queryable, Selectable, Identifiable, Serialize)]
#[diesel(table_name = client_domains)]
pub struct ClientDomain {
    pub id: i32,
    #[serde(skip)]
    pub workspace_id: i32,
    pub client_id: i32,
    pub domain: String,
    pub created_at: DateTime<Utc>,
    pub created_by: Option<Uuid>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = client_domains)]
pub struct NewClientDomain {
    pub client_id: i32,
    pub domain: String,
    pub created_by: Option<Uuid>,
}

/// How a person came to belong to a client (`user_profiles.client_source`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ClientSource {
    /// Staff set it by hand: their own record, so it is trusted.
    Manual,
    /// Their mail address's domain is the client's, at `vouched` trust or
    /// better.
    Domain,
    /// A helpdesk import brought it across.
    Import,
    /// The workspace's directory said so.
    Directory,
}

impl ClientSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Domain => "domain",
            Self::Import => "import",
            Self::Directory => "directory",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "manual" => Self::Manual,
            "domain" => Self::Domain,
            "import" => Self::Import,
            "directory" => Self::Directory,
            _ => return None,
        })
    }
}
