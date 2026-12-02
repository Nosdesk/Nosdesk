//! Search service types and DTOs

use serde::{Deserialize, Serialize};

/// Entity types that can be indexed and searched
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EntityType {
    Ticket,
    Comment,
    Documentation,
    Attachment,
    Asset,
    User,
    Project,
    /// A site (location 1.2): a named place.
    Site,
    /// A location inside a site, found by its name path.
    #[serde(rename = "site_location")]
    SiteLocation,
    /// A client (location 1.2, P14): an organisation the workspace serves.
    Client,
}

impl EntityType {
    pub fn as_str(&self) -> &'static str {
        match self {
            EntityType::Ticket => "ticket",
            EntityType::Comment => "comment",
            EntityType::Documentation => "documentation",
            EntityType::Attachment => "attachment",
            EntityType::Asset => "device",
            EntityType::User => "user",
            EntityType::Project => "project",
            EntityType::Site => "site",
            EntityType::SiteLocation => "site_location",
            EntityType::Client => "client",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "ticket" => Some(EntityType::Ticket),
            "comment" => Some(EntityType::Comment),
            "documentation" => Some(EntityType::Documentation),
            "attachment" => Some(EntityType::Attachment),
            "device" => Some(EntityType::Asset),
            "user" => Some(EntityType::User),
            "project" => Some(EntityType::Project),
            "site" => Some(EntityType::Site),
            "site_location" => Some(EntityType::SiteLocation),
            "client" => Some(EntityType::Client),
            _ => None,
        }
    }
}

impl std::fmt::Display for EntityType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// A document to be indexed in the search engine
#[derive(Debug, Clone)]
pub struct IndexDocument {
    /// Unique identifier (e.g., "ticket-123", "user-abc-def")
    pub id: String,
    /// Type of entity
    pub entity_type: EntityType,
    /// Numeric ID for tickets/comments/devices, or 0 for UUID-based entities
    pub entity_id: i64,
    /// Title or name (primary search target, high boost)
    pub title: String,
    /// Body content (comments, documentation text)
    pub content: String,
    /// Additional metadata (serial number, hostname, email, etc.)
    pub metadata: String,
    /// Direct URL for navigation
    pub url: String,
    /// Preview snippet for display
    pub preview: String,
    /// Last updated timestamp (Unix timestamp)
    pub updated_at: i64,
    /// True for internal-note comments only; ignored for other
    /// entity types. Drives the result-set badge for staff and
    /// the visibility filter for non-staff callers.
    pub is_internal: bool,
    /// Workspace(s) this document belongs to. One value for
    /// workspace-owned entities; one per membership for a user. Every
    /// query requires a matching value, so an empty set makes the
    /// document unreachable (fail-closed).
    pub workspace_ids: Vec<i64>,
    /// The person this document is attributed to (ticket → requester,
    /// comment → author, documentation → last editor), as a UUID string.
    /// `None` for kinds with no authorship notion; those never match a
    /// `from:` filter.
    pub author_uuid: Option<String>,
}

impl IndexDocument {
    pub fn new(
        entity_type: EntityType,
        entity_id: i64,
        title: impl Into<String>,
        content: impl Into<String>,
    ) -> Self {
        let entity_type_str = entity_type.as_str();
        Self {
            id: format!("{}-{}", entity_type_str, entity_id),
            entity_type,
            entity_id,
            title: title.into(),
            content: content.into(),
            metadata: String::new(),
            url: String::new(),
            preview: String::new(),
            updated_at: chrono::Utc::now().timestamp(),
            is_internal: false,
            workspace_ids: Vec::new(),
            author_uuid: None,
        }
    }

    pub fn with_uuid(entity_type: EntityType, uuid: &str, title: impl Into<String>) -> Self {
        Self {
            id: format!("{}-{}", entity_type.as_str(), uuid),
            entity_type,
            entity_id: 0,
            title: title.into(),
            content: String::new(),
            metadata: String::new(),
            url: String::new(),
            preview: String::new(),
            updated_at: chrono::Utc::now().timestamp(),
            is_internal: false,
            workspace_ids: Vec::new(),
            author_uuid: None,
        }
    }

    pub fn is_internal(mut self, is_internal: bool) -> Self {
        self.is_internal = is_internal;
        self
    }

    /// Tag the document with a single owning workspace (the common case
    /// for ticket / comment / doc / asset / project / attachment).
    pub fn workspace_id(mut self, workspace_id: i64) -> Self {
        self.workspace_ids = vec![workspace_id];
        self
    }

    /// Tag the document with multiple workspaces (a user, one per
    /// membership).
    pub fn workspace_ids(mut self, workspace_ids: Vec<i64>) -> Self {
        self.workspace_ids = workspace_ids;
        self
    }

    /// Attribute the document to a person (for the `from:` filter). A
    /// `None` here leaves the doc unattributed and unreachable by `from:`.
    pub fn author_uuid(mut self, author_uuid: Option<String>) -> Self {
        self.author_uuid = author_uuid;
        self
    }

    pub fn metadata(mut self, metadata: impl Into<String>) -> Self {
        self.metadata = metadata.into();
        self
    }

    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }

    pub fn preview(mut self, preview: impl Into<String>) -> Self {
        self.preview = preview.into();
        self
    }

    pub fn updated_at(mut self, timestamp: i64) -> Self {
        self.updated_at = timestamp;
        self
    }
}

/// A single search result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    /// Unique identifier
    pub id: String,
    /// Type of entity
    pub entity_type: String,
    /// Numeric entity ID (for tickets, comments, devices, documentation)
    pub entity_id: i64,
    /// Title or name
    pub title: String,
    /// Preview snippet
    pub preview: String,
    /// Direct URL for navigation
    pub url: String,
    /// Search relevance score
    pub score: f32,
    /// Last updated timestamp (ISO 8601)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Whether the hit is an internal-note comment. Only set for
    /// `entity_type == "comment"`; absent for other entity types
    /// so the frontend can branch on `result.is_internal === true`
    /// without an extra entity-type check.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_internal: Option<bool>,
}

/// Result ordering. `Relevance` is BM25 score (the default); `Updated`
/// orders by the `updated_at` fast field, newest first. Resolved from the
/// `sort=relevance|updated` query param via [`SearchQuery::sort_order`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SortOrder {
    #[default]
    Relevance,
    Updated,
}

/// Search query parameters
#[derive(Debug, Clone, Deserialize)]
pub struct SearchQuery {
    /// Search query string
    pub q: String,
    /// Maximum number of results to return
    #[serde(default = "default_limit")]
    pub limit: usize,
    /// Entity types to search (comma-separated)
    #[serde(default)]
    pub types: Option<String>,
    /// Raw `sort` param. Kept as a string and resolved by `sort_order()`,
    /// mirroring `types` — a custom `deserialize_with` on a typed field is
    /// not reliably invoked by actix's `serde_urlencoded` for query
    /// strings, which silently left the sort at its default.
    #[serde(default)]
    pub sort: Option<String>,
    /// `from:` person filter — the author's UUID. Restricts results to
    /// documents attributed to that person (see `IndexDocument::author_uuid`).
    #[serde(default)]
    pub author: Option<String>,
}

fn default_limit() -> usize {
    20
}

impl SearchQuery {
    pub fn entity_types(&self) -> Option<Vec<EntityType>> {
        self.types.as_ref().map(|types_str| {
            types_str
                .split(',')
                .filter_map(|s| EntityType::from_str(s.trim()))
                .collect()
        })
    }

    /// Resolve the ordering leniently: `updated` sorts newest-first,
    /// anything else (including an absent or unknown value) falls back to
    /// relevance, so a stale client can never 400 the search.
    pub fn sort_order(&self) -> SortOrder {
        match self.sort.as_deref() {
            Some("updated") => SortOrder::Updated,
            _ => SortOrder::Relevance,
        }
    }

    /// The `from:` author filter (a UUID string), if present and non-empty.
    /// An empty value is treated as absent so `?author=` doesn't wipe results.
    pub fn author_filter(&self) -> Option<&str> {
        self.author.as_deref().filter(|s| !s.is_empty())
    }
}

/// Search response
#[derive(Debug, Clone, Serialize)]
pub struct SearchResponse {
    /// Search results
    pub results: Vec<SearchResult>,
    /// Total number of matching documents
    pub total: usize,
    /// Original query
    pub query: String,
    /// Search duration in milliseconds
    pub took_ms: u64,
}

/// Index statistics
#[derive(Debug, Clone, Serialize)]
pub struct IndexStats {
    /// Total number of indexed documents
    pub total_documents: u64,
    /// Documents by entity type
    pub by_type: std::collections::HashMap<String, u64>,
    /// Index size on disk in bytes
    pub index_size_bytes: u64,
    /// Whether the index is currently being rebuilt
    pub is_rebuilding: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entity_type_roundtrip() {
        let variants = [
            EntityType::Ticket,
            EntityType::Comment,
            EntityType::Documentation,
            EntityType::Attachment,
            EntityType::Asset,
            EntityType::User,
            EntityType::Project,
            EntityType::Site,
            EntityType::SiteLocation,
            EntityType::Client,
        ];
        for variant in &variants {
            let s = variant.as_str();
            let parsed = EntityType::from_str(s).unwrap();
            assert_eq!(*variant, parsed);
        }
    }

    #[test]
    fn entity_type_unknown_returns_none() {
        assert!(EntityType::from_str("unknown").is_none());
        assert!(EntityType::from_str("").is_none());
    }

    #[test]
    fn entity_type_display() {
        for variant in &[EntityType::Ticket, EntityType::Comment, EntityType::User] {
            assert_eq!(format!("{}", variant), variant.as_str());
        }
    }

    #[test]
    fn index_document_new() {
        let doc = IndexDocument::new(EntityType::Ticket, 123, "Title", "Content");
        assert_eq!(doc.id, "ticket-123");
        assert_eq!(doc.entity_id, 123);
        assert_eq!(doc.title, "Title");
        assert_eq!(doc.content, "Content");
        assert_eq!(doc.metadata, "");
        assert_eq!(doc.url, "");
        assert_eq!(doc.preview, "");
    }

    #[test]
    fn index_document_with_uuid() {
        let doc = IndexDocument::with_uuid(EntityType::User, "abc-def", "Name");
        assert_eq!(doc.id, "user-abc-def");
        assert_eq!(doc.entity_id, 0);
        assert_eq!(doc.title, "Name");
        assert_eq!(doc.content, "");
    }

    #[test]
    fn index_document_builder_chain() {
        let doc = IndexDocument::new(EntityType::Ticket, 1, "T", "C")
            .metadata("meta")
            .url("/tickets/1")
            .preview("preview text")
            .updated_at(1000);
        assert_eq!(doc.metadata, "meta");
        assert_eq!(doc.url, "/tickets/1");
        assert_eq!(doc.preview, "preview text");
        assert_eq!(doc.updated_at, 1000);
    }

    #[test]
    fn search_query_entity_types_parse() {
        let query = SearchQuery {
            q: "test".to_string(),
            limit: 20,
            types: Some("ticket,comment".to_string()),
            sort: None,
            author: None,
        };
        let types = query.entity_types().unwrap();
        assert_eq!(types, vec![EntityType::Ticket, EntityType::Comment]);
    }

    #[test]
    fn search_query_entity_types_none() {
        let query = SearchQuery {
            q: "test".to_string(),
            limit: 20,
            types: None,
            sort: None,
            author: None,
        };
        assert!(query.entity_types().is_none());
    }

    #[test]
    fn search_query_entity_types_ignores_invalid() {
        let query = SearchQuery {
            q: "test".to_string(),
            limit: 20,
            types: Some("ticket,invalid,user".to_string()),
            sort: None,
            author: None,
        };
        let types = query.entity_types().unwrap();
        assert_eq!(types, vec![EntityType::Ticket, EntityType::User]);
    }

    #[test]
    fn sort_order_resolves_leniently() {
        let with = |s: Option<&str>| {
            SearchQuery {
                q: "x".to_string(),
                limit: 20,
                types: None,
                sort: s.map(|v| v.to_string()),
                author: None,
            }
            .sort_order()
        };

        assert_eq!(with(Some("updated")), SortOrder::Updated);
        assert_eq!(with(Some("relevance")), SortOrder::Relevance);
        // Absent or unknown → relevance, never an error.
        assert_eq!(with(None), SortOrder::Relevance);
        assert_eq!(with(Some("garbage")), SortOrder::Relevance);
        assert_eq!(with(Some("")), SortOrder::Relevance);
    }

    /// The bug this guards: the sort must survive actix's query-string
    /// extractor (`web::Query`, `serde_urlencoded` underneath) end to end,
    /// not just when the struct is built by hand. A typed `sort` field with
    /// a custom `deserialize_with` silently stayed at its default through
    /// this exact path, so exercise the real extractor here.
    #[test]
    fn sort_order_survives_query_extractor() {
        use actix_web::web::Query;

        let q = Query::<SearchQuery>::from_query("q=x&sort=updated").expect("parse");
        assert_eq!(q.sort_order(), SortOrder::Updated);

        let q2 = Query::<SearchQuery>::from_query("q=x").expect("parse");
        assert_eq!(q2.sort_order(), SortOrder::Relevance);

        let q3 = Query::<SearchQuery>::from_query("q=x&sort=garbage").expect("parse");
        assert_eq!(q3.sort_order(), SortOrder::Relevance);
    }
}
