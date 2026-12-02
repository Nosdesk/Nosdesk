//! Full-text search service using Tantivy
//!
//! This module provides full-text search across all major entities in Nosdesk:
//! - Tickets (title, description content)
//! - Comments (content)
//! - Documentation pages (title, content)
//! - Attachments (name, transcription if available)
//! - Devices (name, hostname, serial number, manufacturer, model)
//! - Users (name, email, department, title)
//! - Sites (name, and a business site's code, kind and address) and the
//!   locations inside them (name path). Opt-in: the search route returns
//!   them only when `types` names `site` or `site_location`, and every place
//!   hit is post-filtered through `repository::places::search::visible` with
//!   the caller's `PlaceReader`.

pub mod extractors;
pub mod indexer;
pub mod indexing_tasks;
pub mod reindex_requests;
pub mod schema;
pub mod searcher;
pub mod types;
pub mod workspace_reindex;

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};

use tantivy::{Index, IndexReader, IndexWriter, ReloadPolicy};
use tracing::{debug, info, warn};

use crate::db::{DbConnection, Pool};
use crate::models;

use schema::SearchSchema;
pub use types::{EntityType, IndexDocument, SearchQuery, SearchResponse};

/// Memory budget for the index writer (50MB)
const INDEX_WRITER_MEMORY_BYTES: usize = 50_000_000;

/// What the indexed documents hold, beyond the schema's fields. Raise it when
/// a change to how documents are built needs every existing one rebuilt (an
/// index written by an older version is recreated, then filled from the
/// database). 2: attachments on internal notes carry `is_internal`. 3: an
/// asset's document carries its records' summaries, vendors and references.
/// 4: sites, and the locations inside them by name path.
const INDEX_CONTENT_VERSION: u32 = 4;
const INDEX_CONTENT_VERSION_FILE: &str = "nosdesk_content_version";

fn index_content_version(index_path: &Path) -> Option<u32> {
    std::fs::read_to_string(index_path.join(INDEX_CONTENT_VERSION_FILE))
        .ok()
        .and_then(|v| v.trim().parse().ok())
}

fn write_index_content_version(index_path: &Path) -> std::io::Result<()> {
    std::fs::write(
        index_path.join(INDEX_CONTENT_VERSION_FILE),
        INDEX_CONTENT_VERSION.to_string(),
    )
}

/// Search service that manages the Tantivy index
pub struct SearchService {
    _index: Index,
    schema: SearchSchema,
    reader: IndexReader,
    writer: Arc<RwLock<IndexWriter>>,
    is_rebuilding: AtomicBool,
    /// Workspaces with a reindex pending or running (`workspace_reindex`).
    reindex_slots: workspace_reindex::ReindexSlots,
    /// Pool used by background re-index hooks to resolve a user's
    /// workspace memberships (the workspace tenancy tags on the user
    /// doc). Users are a global identity, so the membership set has to
    /// be looked up at index time rather than read off the model.
    pool: Pool,
    /// The incremental indexing queue (`indexing_tasks`), started by the
    /// first write that needs it.
    queue: indexing_tasks::Queue,
}

/// Clears a flag when dropped.
struct ClearOnDrop<'a>(&'a AtomicBool);

impl Drop for ClearOnDrop<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

impl SearchService {
    /// Create a new search service with a disk-based index.
    /// Automatically rebuilds the index from the database if empty.
    pub fn new(
        index_path: &Path,
        pool: &Pool,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        // Create index directory if it doesn't exist
        std::fs::create_dir_all(index_path)?;

        let (index, schema) = if index_path.join("meta.json").exists() {
            info!(path = ?index_path, "Opening existing search index");
            let idx = Index::open_in_dir(index_path)?;

            // Check if the existing index has a compatible schema
            if index_content_version(index_path) != Some(INDEX_CONTENT_VERSION) {
                warn!("Existing index was built by an older version, recreating index");
                drop(idx);
                Self::recreate_index(index_path)?
            } else if SearchSchema::is_compatible_with_index(&idx) {
                match SearchSchema::from_index(&idx) {
                    Ok(sch) => {
                        debug!("Using existing index schema");
                        (idx, sch)
                    }
                    Err(e) => {
                        warn!(error = ?e, "Failed to extract schema from existing index, recreating");
                        drop(idx);
                        Self::recreate_index(index_path)?
                    }
                }
            } else {
                warn!("Existing index schema is incompatible, recreating index");
                drop(idx);
                Self::recreate_index(index_path)?
            }
        } else {
            info!(path = ?index_path, "Creating new search index");
            let sch = SearchSchema::new();
            let idx = Index::create_in_dir(index_path, sch.schema.clone())?;
            write_index_content_version(index_path)?;
            (idx, sch)
        };

        let reader = index
            .reader_builder()
            .reload_policy(ReloadPolicy::OnCommitWithDelay)
            .try_into()?;

        let writer = index.writer(INDEX_WRITER_MEMORY_BYTES)?;

        let service = Self {
            _index: index,
            schema,
            reader,
            writer: Arc::new(RwLock::new(writer)),
            is_rebuilding: AtomicBool::new(false),
            reindex_slots: workspace_reindex::ReindexSlots::default(),
            pool: pool.clone(),
            queue: indexing_tasks::Queue::default(),
        };

        // Auto-populate if the index is empty. The indexer reads
        // across every workspace's tickets / comments /
        // documentation / devices — all RLS-enabled — so wrap in
        // background_run for the platform-level bypass.
        let doc_count = service.reader.searcher().num_docs();
        if doc_count == 0 {
            info!("Search index is empty, rebuilding from database");
            // cross-tenant: full reindex spans every tenant.
            match crate::sync::session::background_run(
                pool,
                "background:search_initial_index_build",
                |conn| {
                    service
                        .rebuild_index(conn)
                        .map_err(|e| diesel::result::Error::QueryBuilderError(e.to_string().into()))
                },
            ) {
                Ok(stats) => info!(total = stats.total(), "Initial index build complete"),
                Err(e) => {
                    warn!(error = ?e, "Initial index build failed, search will populate incrementally")
                }
            }
        } else {
            info!(documents = doc_count, "Search index loaded");
        }

        Ok(service)
    }

    /// Delete and recreate the index with a fresh schema
    fn recreate_index(
        index_path: &Path,
    ) -> Result<(Index, SearchSchema), Box<dyn std::error::Error + Send + Sync>> {
        // Delete the old index directory contents
        if index_path.exists() {
            for entry in std::fs::read_dir(index_path)? {
                let entry = entry?;
                let path = entry.path();
                if path.is_file() {
                    std::fs::remove_file(&path)?;
                } else if path.is_dir() {
                    std::fs::remove_dir_all(&path)?;
                }
            }
        }

        // Create fresh index with new schema
        let schema = SearchSchema::new();
        let index = Index::create_in_dir(index_path, schema.schema.clone())?;
        write_index_content_version(index_path)?;
        info!(path = ?index_path, "Created fresh search index with new schema");
        Ok((index, schema))
    }

    /// Execute a search query.
    ///
    /// `include_internal` is gated by the caller's role: staff
    /// (Admin / Technician) pass `true`; non-staff pass `false` so
    /// internal-note comments are filtered out of the result set.
    ///
    /// `workspace_id` is the caller's workspace; every result is gated,
    /// fail-closed, to that workspace so a search can never surface
    /// another tenant's content.
    pub fn search(
        &self,
        query: &SearchQuery,
        include_internal: bool,
        workspace_id: i64,
    ) -> Result<SearchResponse, Box<dyn std::error::Error + Send + Sync>> {
        self.search_excluding(query, include_internal, workspace_id, &[])
    }

    /// [`Self::search`], leaving out the documents of the `exclude` kinds:
    /// kinds the caller could never be given (places, for a caller who sees
    /// none), so they take none of the result slots.
    pub fn search_excluding(
        &self,
        query: &SearchQuery,
        include_internal: bool,
        workspace_id: i64,
        exclude: &[EntityType],
    ) -> Result<SearchResponse, Box<dyn std::error::Error + Send + Sync>> {
        let entity_types = query.entity_types();
        let entity_types_ref = entity_types.as_deref();

        searcher::execute_search_excluding(
            &self.reader,
            &self.schema,
            &query.q,
            query.limit,
            entity_types_ref,
            exclude,
            include_internal,
            workspace_id,
            query.sort_order(),
            query.author_filter(),
        )
    }

    /// Index a ticket with its optional article content
    pub fn index_ticket(
        &self,
        ticket: &models::Ticket,
        article_content: Option<&models::ArticleContent>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let doc = indexer::index_document_from_ticket(ticket, article_content);
        self.index_document(&doc)
    }

    /// Index a comment
    pub fn index_comment(
        &self,
        comment: &models::Comment,
        ticket_title: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let doc = indexer::index_document_from_comment(comment, ticket_title);
        self.index_document(&doc)
    }

    /// Index a documentation page, or take it out of the index when it is
    /// in Trash. A save, a details change and the replicator all index a
    /// page through here, so a page moved to Trash by any of them stops
    /// being found.
    pub fn index_documentation(
        &self,
        doc_page: &models::DocumentationPage,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if indexer::is_in_trash(doc_page) {
            return self.delete_documentation(doc_page.id);
        }
        let doc = indexer::index_document_from_documentation(doc_page);
        self.index_document(&doc)
    }

    /// Index a device, with the text of its records, which it reads. When
    /// they can't be read the asset is indexed without them rather than not
    /// at all.
    pub fn index_device(
        &self,
        device: &models::Asset,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let records = crate::sync::session::run_in_workspace(
            &self.pool,
            "background:search_index_device",
            device.workspace_id,
            |conn| {
                crate::repository::asset_record_list::search_text(
                    conn,
                    Some(std::slice::from_ref(&device.id)),
                )
            },
        );
        let records = match records {
            Ok(mut text) => text.remove(&device.id).unwrap_or_default(),
            Err(e) => {
                warn!(asset_id = device.id, error = ?e, "Failed to read an asset's records for its search entry");
                Vec::new()
            }
        };
        // The kind says which attributes are staff only; those aren't
        // indexed. When it can't be read, no attribute is.
        let kind = crate::sync::session::run_in_workspace(
            &self.pool,
            "background:search_index_device",
            device.workspace_id,
            |conn| {
                use diesel::OptionalExtension;
                crate::repository::asset_kinds::get_kind_by_slug(conn, &device.kind).optional()
            },
        );
        let staff_only = match kind {
            Ok(kind) => kind
                .map(|k| {
                    crate::services::assets::projection::staff_only_properties(&k.attribute_schema)
                })
                .unwrap_or_default(),
            Err(e) => {
                warn!(asset_id = device.id, error = ?e, "Failed to read an asset's kind for its search entry");
                device
                    .attributes
                    .as_object()
                    .map(|a| a.keys().cloned().collect())
                    .unwrap_or_default()
            }
        };
        let doc = indexer::index_document_from_device(device, &records, &staff_only);
        self.index_document(&doc)
    }

    /// Index a person: one document per workspace they are an active member
    /// of, with their mail address there, read from current database state
    /// (`reindex_user`). The address passed in is ignored: it is one
    /// workspace's, and each document carries its own.
    pub fn index_user(
        &self,
        user: &models::User,
        _primary_email: Option<&str>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.reindex_user(user.uuid)
    }

    /// Re-index a single person by uuid from current database state: their
    /// documents are replaced by one per workspace they are an active member
    /// of. A deleted or missing user loses every document. Reads across
    /// workspaces, so platform bypass.
    pub fn reindex_user(
        &self,
        user_uuid: uuid::Uuid,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // cross-tenant: user identity and memberships span workspaces.
        let loaded = crate::sync::session::background_run(
            &self.pool,
            "background:search_reindex_user",
            |conn| crate::repository::search_reindex::users_for_index(conn, &[user_uuid]),
        )?;
        let docs = match loaded.into_iter().next() {
            Some((user, per_workspace)) => {
                indexer::index_documents_from_user(&user, &per_workspace)
            }
            None => Vec::new(),
        };
        let writer = self
            .writer
            .write()
            .map_err(|e| format!("Lock error: {}", e))?;
        indexer::replace_user_documents(&writer, &self.schema, user_uuid, &docs)?;
        Ok(())
    }

    /// Index a project
    pub fn index_project(
        &self,
        project: &models::Project,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let doc = indexer::index_document_from_project(project);
        self.index_document(&doc)
    }

    /// Re-index a ticket by id from current database state (loads the
    /// ticket and its collaborative article body). A missing ticket is a
    /// no-op — the delete path owns removal. Used by [`apply_sync_action`].
    pub fn reindex_ticket(
        &self,
        ticket_id: i32,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        use diesel::OptionalExtension;
        let loaded: Option<(models::Ticket, Option<models::ArticleContent>)> =
            // cross-tenant: reindex by entity id from the cross-tenant sync stream (workspace not threaded through).
            crate::sync::session::background_run(
                &self.pool,
                "background:search_reindex_ticket",
                |conn| {
                    let Some(ticket) =
                        crate::repository::tickets::get_ticket_by_id(conn, ticket_id).optional()?
                    else {
                        return Ok(None);
                    };
                    // Read the ticket's state so its index document gets the
                    // category.
                    crate::repository::workflow_states::category_of(
                        conn,
                        ticket.workflow_state_id,
                    )?;
                    let article =
                        crate::repository::article_content::get_article_content_by_ticket_id(
                            conn, ticket_id,
                        )
                        .optional()?;
                    Ok(Some((ticket, article)))
                },
            )?;
        match loaded {
            Some((ticket, article)) => self.index_ticket(&ticket, article.as_ref()),
            None => Ok(()),
        }
    }

    /// Re-index a comment by id (loads the comment and its parent ticket's
    /// title, the way `spawn_index_comment` is called). No-op if missing.
    pub fn reindex_comment(
        &self,
        comment_id: i32,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        use diesel::OptionalExtension;
        // cross-tenant: reindex by entity id from the cross-tenant sync stream (workspace not threaded through).
        let loaded: Option<(models::Comment, String)> = crate::sync::session::background_run(
            &self.pool,
            "background:search_reindex_comment",
            |conn| {
                let Some(comment) =
                    crate::repository::comments::get_comment_by_id(conn, comment_id).optional()?
                else {
                    return Ok(None);
                };
                let title = crate::repository::tickets::get_ticket_by_id(conn, comment.ticket_id)
                    .optional()?
                    .map(|t| t.title)
                    .unwrap_or_default();
                Ok(Some((comment, title)))
            },
        )?;
        match loaded {
            Some((comment, title)) => self.index_comment(&comment, &title),
            None => Ok(()),
        }
    }

    /// Re-index a documentation page by id, or remove it when it is
    /// missing or in Trash.
    pub fn reindex_documentation(
        &self,
        page_id: i32,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        use diesel::OptionalExtension;
        // cross-tenant: reindex by entity id from the cross-tenant sync stream (workspace not threaded through).
        let page: Option<models::DocumentationPage> = crate::sync::session::background_run(
            &self.pool,
            "background:search_reindex_documentation",
            |conn| {
                crate::repository::documentation::get_documentation_page(page_id, conn).optional()
            },
        )?;
        match page {
            Some(page) => self.index_documentation(&page),
            // Deleted for good since the change was recorded.
            None => self.delete_documentation(page_id),
        }
    }

    /// Re-index a device/asset by id. No-op if missing.
    pub fn reindex_device(
        &self,
        device_id: i32,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        use diesel::OptionalExtension;
        // cross-tenant: reindex by entity id from the cross-tenant sync stream (workspace not threaded through).
        let device: Option<models::Asset> = crate::sync::session::background_run(
            &self.pool,
            "background:search_reindex_device",
            |conn| crate::repository::assets::get_device_by_id(conn, device_id).optional(),
        )?;
        match device {
            Some(device) => self.index_device(&device),
            None => Ok(()),
        }
    }

    /// Re-index a project by id. No-op if missing.
    pub fn reindex_project(
        &self,
        project_id: i32,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        use crate::schema::projects;
        use diesel::prelude::*;
        // cross-tenant: reindex by entity id from the cross-tenant sync stream (workspace not threaded through).
        let project: Option<models::Project> = crate::sync::session::background_run(
            &self.pool,
            "background:search_reindex_project",
            |conn| projects::table.find(project_id).first(conn).optional(),
        )?;
        match project {
            Some(project) => self.index_project(&project),
            None => Ok(()),
        }
    }

    /// Re-index a site and every location inside it by the site's id, from
    /// current database state: the site's document and one per live
    /// location, each titled by its name path, which changes when the site
    /// or a location above it is renamed. An archived site's documents and an
    /// archived location's are taken out; a missing site loses its own.
    pub fn reindex_site(
        &self,
        site_id: i32,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        use crate::repository::places::{search, PlaceReader};
        // cross-tenant: reindex by entity id from the cross-tenant sync stream (workspace not threaded through).
        let entry = crate::sync::session::background_run(
            &self.pool,
            "background:search_reindex_site",
            |conn| search::entry(conn, &PlaceReader::System, site_id),
        )?;
        let writer = self.writer_lock()?;
        match entry {
            Some(entry) => indexer::replace_site_documents(&writer, &self.schema, &entry)?,
            None => indexer::delete_document_from_index(
                &writer,
                &self.schema,
                EntityType::Site,
                &site_id.to_string(),
            )?,
        }
        Ok(())
    }

    /// Re-index a client from current database state: its own document
    /// (taken out once archived), and every site of its, whose documents
    /// carry its name.
    pub fn reindex_client(
        &self,
        client_id: i32,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        use crate::repository::places::{search, PlaceReader};
        // cross-tenant: reindex by entity id from the cross-tenant sync stream (workspace not threaded through).
        let (client, entries) = crate::sync::session::background_run(
            &self.pool,
            "background:search_reindex_client",
            |conn| {
                Ok::<_, diesel::result::Error>((
                    search::client(conn, &PlaceReader::System, client_id)?,
                    search::client_entries(conn, &PlaceReader::System, client_id)?,
                ))
            },
        )?;
        let writer = self.writer_lock()?;
        indexer::delete_document_from_index(
            &writer,
            &self.schema,
            EntityType::Client,
            &client_id.to_string(),
        )?;
        if let Some(doc) = client
            .as_ref()
            .and_then(indexer::index_document_from_client)
        {
            indexer::add_document_to_index(&writer, &self.schema, &doc)?;
        }
        for entry in &entries {
            indexer::replace_site_documents(&writer, &self.schema, entry)?;
        }
        Ok(())
    }

    /// Re-index the site a location is in (its name path is the site's
    /// names), or take a location that is gone out of the index.
    pub fn reindex_site_location(
        &self,
        location_id: i32,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        use crate::repository::places::{locations, PlaceReader};
        // cross-tenant: reindex by entity id from the cross-tenant sync stream (workspace not threaded through).
        let site_id = crate::sync::session::background_run(
            &self.pool,
            "background:search_reindex_site_location",
            |conn| {
                locations::get(conn, &PlaceReader::System, location_id)
                    .map(|l| l.map(|l| l.site_id))
            },
        )?;
        match site_id {
            Some(site_id) => self.reindex_site(site_id),
            None => self.delete_site_location(location_id),
        }
    }

    /// Apply one `sync_actions` row to the local index: delete-by-id for
    /// `Delete`, otherwise reload current state from Postgres and
    /// upsert-by-id. This is the projection the search replicator drives so
    /// every machine maintains its own index off the shared change stream;
    /// the same operation is idempotent with the write-time observer path,
    /// so a writer machine applying both does no harm. Aggregates that
    /// aren't searchable are a no-op.
    pub fn apply_sync_action(
        &self,
        aggregate: models::SyncAggregate,
        op: models::SyncOp,
        aggregate_id: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        use models::SyncAggregate as A;
        let delete = matches!(op, models::SyncOp::Delete);
        match aggregate {
            A::Ticket => {
                let id: i32 = aggregate_id.parse()?;
                if delete {
                    self.delete_ticket(id)
                } else {
                    self.reindex_ticket(id)
                }
            }
            A::Comment => {
                let id: i32 = aggregate_id.parse()?;
                if delete {
                    self.delete_comment(id)
                } else {
                    self.reindex_comment(id)
                }
            }
            A::DocumentationPage => {
                let id: i32 = aggregate_id.parse()?;
                if delete {
                    self.delete_documentation(id)
                } else {
                    self.reindex_documentation(id)
                }
            }
            A::Asset => {
                let id: i32 = aggregate_id.parse()?;
                if delete {
                    self.delete_device(id)
                } else {
                    self.reindex_device(id)
                }
            }
            A::Project => {
                let id: i32 = aggregate_id.parse()?;
                if delete {
                    self.delete_project(id)
                } else {
                    self.reindex_project(id)
                }
            }
            A::User => {
                if delete {
                    self.delete_user(aggregate_id)
                } else {
                    self.reindex_user(uuid::Uuid::parse_str(aggregate_id)?)
                }
            }
            A::Site => {
                let id: i32 = aggregate_id.parse()?;
                if delete {
                    self.delete_by_key(EntityType::Site, &id.to_string())
                } else {
                    self.reindex_site(id)
                }
            }
            A::SiteLocation => {
                let id: i32 = aggregate_id.parse()?;
                if delete {
                    self.delete_site_location(id)
                } else {
                    self.reindex_site_location(id)
                }
            }
            A::Client => {
                let id: i32 = aggregate_id.parse()?;
                if delete {
                    self.delete_by_key(EntityType::Client, &id.to_string())
                } else {
                    self.reindex_client(id)
                }
            }
            // Not directly searchable; their searchable parents re-index
            // via their own aggregates.
            _ => Ok(()),
        }
    }

    /// Delete a ticket from the index
    pub fn delete_ticket(
        &self,
        ticket_id: i32,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.delete_by_key(EntityType::Ticket, &ticket_id.to_string())
    }

    /// Delete a comment from the index
    pub fn delete_comment(
        &self,
        comment_id: i32,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.delete_by_key(EntityType::Comment, &comment_id.to_string())
    }

    /// Delete a documentation page from the index
    pub fn delete_documentation(
        &self,
        doc_id: i32,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.delete_by_key(EntityType::Documentation, &doc_id.to_string())
    }

    /// Delete a device from the index
    pub fn delete_device(
        &self,
        device_id: i32,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.delete_by_key(EntityType::Asset, &device_id.to_string())
    }

    /// Delete a user from the index
    pub fn delete_user(
        &self,
        user_uuid: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.delete_by_key(EntityType::User, user_uuid)
    }

    /// Delete a project from the index
    pub fn delete_project(
        &self,
        project_id: i32,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.delete_by_key(EntityType::Project, &project_id.to_string())
    }

    /// Delete a location inside a site from the index
    pub fn delete_site_location(
        &self,
        location_id: i32,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.delete_by_key(EntityType::SiteLocation, &location_id.to_string())
    }

    /// Rebuild the entire index from the database. `conn` must see every
    /// workspace (elevated), since the index holds them all. A rebuild that
    /// fails part-way leaves the index as it was.
    pub fn rebuild_index(
        &self,
        conn: &mut DbConnection,
    ) -> Result<indexer::IndexStats, Box<dyn std::error::Error + Send + Sync>> {
        if self.is_rebuilding.swap(true, Ordering::SeqCst) {
            return Err("Index rebuild already in progress".into());
        }
        // Cleared on every way out, errors and panics included.
        let _rebuilding = ClearOnDrop(&self.is_rebuilding);

        let mut writer = self
            .writer
            .write()
            .map_err(|e| format!("Lock error: {}", e))?;
        let rebuilt = writer
            .delete_all_documents()
            .map_err(Into::into)
            .and_then(|_| indexer::rebuild_index(conn, &writer, &self.schema));
        match rebuilt {
            Ok(stats) => {
                writer.commit()?;
                Ok(stats)
            }
            Err(e) => {
                // Discard the uncommitted delete, so a later commit can't
                // publish an emptied index.
                if let Err(rollback) = writer.rollback() {
                    warn!(error = %rollback, "Failed to roll back a failed index rebuild");
                }
                Err(e)
            }
        }
    }

    /// Check if the index is currently being rebuilt
    pub fn is_rebuilding(&self) -> bool {
        self.is_rebuilding.load(Ordering::SeqCst)
    }

    /// Commit pending changes to the index
    pub fn commit(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut writer = self
            .writer
            .write()
            .map_err(|e| format!("Lock error: {}", e))?;
        writer.commit()?;
        Ok(())
    }

    /// Get index statistics
    pub fn get_stats(&self) -> Result<types::IndexStats, Box<dyn std::error::Error + Send + Sync>> {
        let searcher = self.reader.searcher();
        let total_documents = searcher.num_docs();

        // Index size is not easily accessible in Tantivy 0.22's managed directory
        // Return 0 for now - could be computed from segment metadata if needed
        let index_size_bytes = 0;

        Ok(types::IndexStats {
            total_documents,
            by_type: std::collections::HashMap::new(), // Could be computed with faceted search
            index_size_bytes,
            is_rebuilding: self.is_rebuilding(),
        })
    }

    /// Make the latest commit visible to searches now, rather than after the
    /// reader's reload delay.
    pub fn reload(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.reader.reload()?;
        Ok(())
    }

    // Internal helper methods

    fn writer_lock(
        &self,
    ) -> Result<
        std::sync::RwLockWriteGuard<'_, IndexWriter>,
        Box<dyn std::error::Error + Send + Sync>,
    > {
        self.writer
            .write()
            .map_err(|e| format!("Lock error: {}", e).into())
    }

    fn index_document(
        &self,
        doc: &IndexDocument,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let writer = self
            .writer
            .write()
            .map_err(|e| format!("Lock error: {}", e))?;
        indexer::add_document_to_index(&writer, &self.schema, doc)?;
        // Note: We don't commit here for performance. The caller should commit periodically
        // or use a background commit task.
        Ok(())
    }

    fn delete_by_key(
        &self,
        entity_type: EntityType,
        key: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let writer = self
            .writer
            .write()
            .map_err(|e| format!("Lock error: {}", e))?;
        match (entity_type, uuid::Uuid::parse_str(key)) {
            (EntityType::User, Ok(uuid)) => {
                indexer::delete_user_documents(&writer, &self.schema, uuid)?
            }
            _ => indexer::delete_document_from_index(&writer, &self.schema, entity_type, key)?,
        }
        Ok(())
    }
}

/// Bridge the repository's `UserCreatedObserver` hook to the search
/// index. Implemented on `Arc<SearchService>` so a single shared
/// service handle satisfies the observer trait without an extra
/// wrapper struct — the repository helpers accept `Option<&dyn
/// UserCreatedObserver>` and callers pass `Some(search_service.as_ref())`.
impl crate::repository::user_helpers::UserCreatedObserver for Arc<SearchService> {
    fn user_created(&self, user: &models::User, primary_email: &str) {
        indexing_tasks::spawn_index_user(
            Arc::clone(self),
            user.clone(),
            Some(primary_email.to_string()),
        );
    }
}

/// Re-index a ticket whenever the collaborative editor commits a new
/// Yjs snapshot for its article content. Without this hook the index
/// only saw ticket metadata changes (status, priority, title) and
/// the body text typed into the editor was never searchable.
impl crate::repository::article_content::ArticleContentSavedObserver for Arc<SearchService> {
    fn article_content_saved(&self, ticket: &models::Ticket, article: &models::ArticleContent) {
        indexing_tasks::spawn_index_ticket(Arc::clone(self), ticket.clone(), Some(article.clone()));
    }
}

/// Re-index a documentation page whenever its Yjs blob is saved by
/// the collaborative editor. Pairs with the page-metadata reindex
/// already wired into the documentation handlers so both title-level
/// and body-level edits land in search.
impl crate::repository::documentation::DocumentationSavedObserver for Arc<SearchService> {
    fn documentation_saved(&self, page: &models::DocumentationPage) {
        indexing_tasks::spawn_index_documentation(Arc::clone(self), page.clone());
    }
}

// ---- Update / delete bridges ----

impl crate::repository::users::UserUpdatedObserver for Arc<SearchService> {
    fn user_updated(&self, user: &models::User, primary_email: Option<&str>) {
        indexing_tasks::spawn_index_user(
            Arc::clone(self),
            user.clone(),
            primary_email.map(|s| s.to_string()),
        );
    }
}

impl crate::repository::users::UserDeletedObserver for Arc<SearchService> {
    fn user_deleted(&self, user_uuid: &uuid::Uuid) {
        indexing_tasks::spawn_delete_user(Arc::clone(self), user_uuid.to_string());
    }
}

impl crate::repository::projects::ProjectIndexedObserver for Arc<SearchService> {
    fn project_indexed(&self, project: &models::Project) {
        indexing_tasks::spawn_index_project(Arc::clone(self), project.clone());
    }
}

impl crate::repository::projects::ProjectDeletedObserver for Arc<SearchService> {
    fn project_deleted(&self, project_id: i32) {
        indexing_tasks::spawn_delete_project(Arc::clone(self), project_id);
    }
}

impl crate::repository::tickets::TicketUpdatedObserver for Arc<SearchService> {
    fn ticket_updated(&self, ticket: &models::Ticket, article: Option<&models::ArticleContent>) {
        indexing_tasks::spawn_index_ticket(Arc::clone(self), ticket.clone(), article.cloned());
    }
}

impl crate::repository::tickets::TicketDeletedObserver for Arc<SearchService> {
    fn ticket_deleted(&self, ticket_id: i32) {
        indexing_tasks::spawn_delete_ticket(Arc::clone(self), ticket_id);
    }
}

impl crate::repository::comments::CommentCreatedObserver for Arc<SearchService> {
    fn comment_created(&self, comment: &models::Comment, ticket_title: &str) {
        indexing_tasks::spawn_index_comment(
            Arc::clone(self),
            comment.clone(),
            ticket_title.to_string(),
        );
    }
}

impl crate::repository::comments::CommentDeletedObserver for Arc<SearchService> {
    fn comment_deleted(&self, comment_id: i32) {
        indexing_tasks::spawn_delete_comment(Arc::clone(self), comment_id);
    }
}

impl crate::repository::assets::AssetDeletedObserver for Arc<SearchService> {
    fn device_deleted(&self, device_id: i32) {
        indexing_tasks::spawn_delete_device(Arc::clone(self), device_id);
    }
}

impl crate::repository::documentation::DocumentationDeletedObserver for Arc<SearchService> {
    fn documentation_deleted(&self, page_id: i32) {
        indexing_tasks::spawn_delete_documentation(Arc::clone(self), page_id);
    }
}

#[cfg(test)]
mod apply_sync_action_tests {
    use super::*;
    use crate::models::{SyncAggregate, SyncOp};
    use crate::test_helpers::setup_test_pool;
    use std::sync::Arc;

    fn service() -> Arc<SearchService> {
        let dir = std::env::temp_dir().join(format!("nosdesk_search_apply_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let pool = setup_test_pool();
        Arc::new(SearchService::new(&dir, &pool).expect("build search service"))
    }

    // Covers the dispatch without DB fixtures: a non-searchable aggregate
    // is a no-op, a delete of a missing doc is a no-op (Tantivy
    // delete-by-term tolerates absence), and a non-numeric id for an
    // int-keyed aggregate surfaces as an error rather than a panic.
    #[test]
    fn apply_sync_action_dispatch() {
        let svc = service();

        assert!(svc
            .apply_sync_action(SyncAggregate::Notification, SyncOp::Update, "1")
            .is_ok());
        assert!(svc
            .apply_sync_action(SyncAggregate::Ticket, SyncOp::Delete, "999999")
            .is_ok());
        assert!(svc
            .apply_sync_action(SyncAggregate::Ticket, SyncOp::Update, "not-an-int")
            .is_err());
        assert!(svc
            .apply_sync_action(SyncAggregate::User, SyncOp::Update, "not-a-uuid")
            .is_err());
        assert!(svc
            .apply_sync_action(SyncAggregate::SiteLocation, SyncOp::Delete, "999999")
            .is_ok());
        assert!(svc
            .apply_sync_action(SyncAggregate::Site, SyncOp::Update, "not-an-int")
            .is_err());
    }
}
