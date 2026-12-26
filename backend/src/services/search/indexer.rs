//! Indexing logic for each entity type

use diesel::prelude::*;
use tantivy::{IndexWriter, TantivyDocument, Term};
use tracing::{info, warn};

use crate::db::DbConnection;
use crate::models;
use crate::repository::places::search::SearchEntry;
use crate::repository::places::PlaceReader;

use super::extractors::{create_preview, extract_text_from_yjs, strip_html_and_mentions};
use super::schema::SearchSchema;
use super::types::{EntityType, IndexDocument};

/// Create an index document from a ticket with its article content
pub fn index_document_from_ticket(
    ticket: &models::Ticket,
    article_content: Option<&models::ArticleContent>,
) -> IndexDocument {
    // Extract text from Yjs document if available (from associated article_content)
    let content = article_content
        .and_then(|ac| ac.yjs_document.as_ref())
        .and_then(|data| extract_text_from_yjs(data))
        .unwrap_or_default();

    let preview = if !content.is_empty() {
        create_preview(&content, 150)
    } else {
        String::new()
    };

    // Build metadata from ticket fields. The workflow-state category is
    // the searchable status token, read from memory to keep the indexing hot
    // path off the database. It is known once this process has read the state
    // (`rebuild_index` and `reindex_ticket` read it first); otherwise it
    // falls back to "backlog" until the next reindex.
    let category_str =
        crate::repository::workflow_states::category_of_cached(ticket.workflow_state_id)
            .map(|c| c.as_str())
            .unwrap_or("backlog");
    let priority_str = ticket.priority.as_str();
    let metadata = format!("{} {}", category_str, priority_str);

    IndexDocument::new(EntityType::Ticket, ticket.id as i64, &ticket.title, content)
        .metadata(metadata)
        // The id, in a route that says so: the search handler turns it into
        // the number people know before it leaves.
        .url(crate::utils::ticket_link::ticket_route_by_id(ticket.id))
        .preview(preview)
        .updated_at(ticket.updated_at.and_utc().timestamp())
        .workspace_id(ticket.workspace_id as i64)
        // `from:` attribution: a ticket is authored by its requester.
        .author_uuid(ticket.requester_uuid.map(|u| u.to_string()))
}

/// Create an index document from a comment
pub fn index_document_from_comment(comment: &models::Comment, ticket_title: &str) -> IndexDocument {
    let plain_content = strip_html_and_mentions(&comment.content);
    let preview = create_preview(&plain_content, 150);

    // Include ticket reference in title for context
    let title = format!("Comment on: {}", ticket_title);

    IndexDocument::new(EntityType::Comment, comment.id as i64, title, plain_content)
        .url(crate::utils::ticket_link::ticket_route_by_id(
            comment.ticket_id,
        ))
        .preview(preview)
        .updated_at(comment.created_at.and_utc().timestamp())
        .is_internal(comment.is_internal)
        .workspace_id(comment.workspace_id as i64)
        // `from:` attribution: a comment is authored by its poster.
        .author_uuid(Some(comment.user_uuid.to_string()))
}

/// Whether a documentation page is in Trash, where search never finds it.
pub fn is_in_trash(doc_page: &models::DocumentationPage) -> bool {
    doc_page.status == models::DocumentationStatus::Deleted
}

/// Create an index document from a documentation page
pub fn index_document_from_documentation(doc_page: &models::DocumentationPage) -> IndexDocument {
    // Extract text from Yjs document if available
    let content = doc_page
        .yjs_document
        .as_ref()
        .and_then(|data| extract_text_from_yjs(data))
        .unwrap_or_default();

    let preview = if !content.is_empty() {
        create_preview(&content, 150)
    } else {
        String::new()
    };

    let url = format!("/documentation/{}", doc_page.slug);

    IndexDocument::new(
        EntityType::Documentation,
        doc_page.id as i64,
        &doc_page.title,
        content,
    )
    .url(url)
    .preview(preview)
    .updated_at(doc_page.updated_at.and_utc().timestamp())
    .workspace_id(doc_page.workspace_id as i64)
    // `from:` attribution: a doc page is attributed to its last editor.
    .author_uuid(Some(doc_page.last_edited_by.to_string()))
}

/// Create an index document from an attachment. `is_internal` is its
/// comment's: an attachment on an internal note (a voice note's transcript)
/// is as staff-only as the note.
pub fn index_document_from_attachment(
    attachment: &models::Attachment,
    ticket_id: i32,
    ticket_title: &str,
    is_internal: bool,
) -> IndexDocument {
    // Use transcription as content if available
    let content = attachment.transcription.clone().unwrap_or_default();
    let preview = if !content.is_empty() {
        create_preview(&content, 150)
    } else {
        attachment.name.clone()
    };

    // Build metadata
    let mut metadata_parts = vec![attachment.name.clone()];
    if let Some(ref mime_type) = attachment.mime_type {
        metadata_parts.push(mime_type.clone());
    }

    let title = format!("Attachment: {} (on {})", attachment.name, ticket_title);

    IndexDocument::new(EntityType::Attachment, attachment.id as i64, title, content)
        .metadata(metadata_parts.join(" "))
        .url(crate::utils::ticket_link::ticket_route_by_id(ticket_id))
        .preview(preview)
        .updated_at(chrono::Utc::now().timestamp())
        .workspace_id(attachment.workspace_id as i64)
        .is_internal(is_internal)
}

/// Create an index document from a device. `records` is the text of the
/// asset's records (summaries, vendors and references), so an RMA or work
/// order number finds the asset. Asset hits are staff only, as records are.
/// `staff_only` names the attributes its kind keeps for staff, which aren't
/// indexed.
pub fn index_document_from_device(
    device: &models::Asset,
    records: &[String],
    staff_only: &std::collections::HashSet<String>,
) -> IndexDocument {
    // The IT-flavoured fields (hostname, OS, etc.) used to live
    // as top-level columns; Pass B moved them into the
    // attributes JSONB. Read through the typed accessors so the
    // search surface stays consistent across IT and non-IT
    // kinds without re-reaching into Value indexing here.
    use crate::services::assets::it_attrs;

    // Asset has `name` field (not optional)
    let hostname_attr = it_attrs::hostname(&device.attributes);
    let title = if !device.name.is_empty() {
        device.name.clone()
    } else if let Some(hostname) = hostname_attr {
        hostname.to_string()
    } else {
        format!("Asset #{}", device.id)
    };

    // Build comprehensive metadata for device search
    let mut metadata_parts = Vec::new();
    metadata_parts.push(device.name.clone());
    if let Some(hostname) = hostname_attr {
        metadata_parts.push(hostname.to_string());
    }
    if let Some(ref serial) = device.serial_number {
        metadata_parts.push(serial.clone());
    }
    if let Some(ref manufacturer) = device.manufacturer {
        metadata_parts.push(manufacturer.clone());
    }
    if let Some(ref model) = device.model {
        metadata_parts.push(model.clone());
    }
    if let Some(os) = it_attrs::operating_system(&device.attributes) {
        metadata_parts.push(os.to_string());
    }
    if let Some(os_version) = it_attrs::os_version(&device.attributes) {
        metadata_parts.push(os_version.to_string());
    }
    if let Some(ref asset_tag) = device.asset_tag {
        metadata_parts.push(asset_tag.clone());
    }
    // Discriminator slug. Indexing the slug rather than the
    // registry label avoids a per-row lookup; admins searching
    // for "license" or "vehicle" find the matching rows even
    // when the kind is non-IT.
    metadata_parts.push(device.kind.clone());
    // Quantity + unit as a single token ("50 m") so bulk
    // materials are searchable by their measured amount.
    if let Some(ref qty) = device.quantity {
        let pretty = match device.unit.as_deref() {
            Some(unit) if !unit.is_empty() => format!("{qty} {unit}"),
            _ => qty.to_string(),
        };
        metadata_parts.push(pretty);
    } else if let Some(ref unit) = device.unit {
        metadata_parts.push(unit.clone());
    }
    // Attribute values. Stringified scalars are appended so a
    // search for "22mm copper" hits a material whose attributes
    // contain those values. Object / array values are skipped
    // because they need per-kind interpretation that the search
    // layer shouldn't bake in.
    if let Some(obj) = device.attributes.as_object() {
        for (key, v) in obj {
            if staff_only.contains(key) {
                continue;
            }
            if let Some(s) = v.as_str() {
                if !s.is_empty() {
                    metadata_parts.push(s.to_string());
                }
            } else if v.is_number() || v.is_boolean() {
                metadata_parts.push(v.to_string());
            }
        }
    }

    let preview = metadata_parts
        .iter()
        .take(3)
        .cloned()
        .collect::<Vec<_>>()
        .join(" | ");
    // After the preview, which keeps describing the asset itself.
    metadata_parts.extend(records.iter().cloned());

    IndexDocument::new(EntityType::Asset, device.id as i64, title, "")
        .metadata(metadata_parts.join(" "))
        // Canonical URL now lives at /assets/:id; the /devices
        // path resolves via a frontend redirect but the new
        // path is what we want bookmarks and search clicks to
        // land on.
        .url(format!("/assets/{}", device.id))
        .preview(preview)
        .updated_at(device.updated_at.and_utc().timestamp())
        .workspace_id(device.workspace_id as i64)
}

/// Each kind's staff-only attribute keys, by `(workspace, slug)`.
pub fn staff_only_by_kind(
    kinds: &[models::AssetKind],
) -> std::collections::HashMap<(i32, String), std::collections::HashSet<String>> {
    kinds
        .iter()
        .map(|k| {
            (
                (k.workspace_id, k.slug.clone()),
                crate::services::assets::projection::staff_only_properties(&k.attribute_schema),
            )
        })
        .collect()
}

/// The search documents of one person: one per workspace they are an active
/// member of, carrying their mail address in that workspace only, tagged with
/// that workspace alone. A person with no memberships has none (fail-closed).
pub fn index_documents_from_user(
    user: &models::User,
    per_workspace: &[(i32, Option<String>)],
) -> Vec<IndexDocument> {
    per_workspace
        .iter()
        .map(|(workspace_id, email)| {
            let mut metadata_parts = Vec::new();
            if let Some(email) = email {
                metadata_parts.push(email.clone());
            }
            let preview = email.clone().unwrap_or_default();
            IndexDocument::with_uuid(
                EntityType::User,
                &format!("{}@{}", user.uuid, workspace_id),
                &user.name,
            )
            .metadata(metadata_parts.join(" "))
            .url(user_url(user.uuid))
            .preview(preview)
            .updated_at(user.updated_at.and_utc().timestamp())
            .workspace_id(*workspace_id as i64)
        })
        .collect()
}

/// A person's page, which every one of their documents carries, so all of
/// them can be replaced or removed by it.
pub fn user_url(user_uuid: uuid::Uuid) -> String {
    format!("/users/{user_uuid}")
}

/// The person a user document's id names (`user-{uuid}@{workspace}`).
pub fn user_of_document_id(id: &str) -> Option<uuid::Uuid> {
    let key = id.strip_prefix(&format!("{}-", EntityType::User.as_str()))?;
    let uuid = key.split_once('@').map_or(key, |(u, _)| u);
    uuid::Uuid::parse_str(uuid).ok()
}

/// Remove every document of `user_uuid` (one per workspace, and any from
/// before documents were per workspace).
pub fn delete_user_documents(
    writer: &IndexWriter,
    schema: &SearchSchema,
    user_uuid: uuid::Uuid,
) -> tantivy::Result<()> {
    writer.delete_term(Term::from_field_text(schema.url, &user_url(user_uuid)));
    writer.delete_term(Term::from_field_text(
        schema.id,
        &format!("{}-{}", EntityType::User.as_str(), user_uuid),
    ));
    Ok(())
}

/// Replace every document of `user_uuid` with `docs`.
pub fn replace_user_documents(
    writer: &IndexWriter,
    schema: &SearchSchema,
    user_uuid: uuid::Uuid,
    docs: &[IndexDocument],
) -> tantivy::Result<()> {
    delete_user_documents(writer, schema, user_uuid)?;
    for doc in docs {
        add_document_to_index(writer, schema, doc)?;
    }
    Ok(())
}

/// Create an index document from a project. Title = name, content +
/// preview = description, metadata = lifecycle status.
pub fn index_document_from_project(project: &models::Project) -> IndexDocument {
    let status = match project.status {
        models::ProjectStatus::Active => "active",
        models::ProjectStatus::Completed => "completed",
        models::ProjectStatus::Archived => "archived",
    };
    let description = project.description.clone().unwrap_or_default();

    IndexDocument::new(
        EntityType::Project,
        project.id as i64,
        &project.name,
        description.clone(),
    )
    .metadata(status)
    .url(format!("/projects/{}", project.id))
    .preview(description)
    .updated_at(project.updated_at.and_utc().timestamp())
    .workspace_id(project.workspace_id as i64)
}

/// A site's page (`/places/:id`).
pub fn site_url(site_id: i32) -> String {
    format!("/places/{site_id}")
}

/// What a site's documents may say of its address: the address line of a
/// business site, and nothing of a residential one, which is someone's home
/// (decision A16: personal location never enters search).
fn site_address(site: &models::Site) -> Option<String> {
    (!site.residential).then(|| site.address_line()).flatten()
}

/// The search document of a site. A business site is found by its name,
/// its code, its kind, its address and its client's name; a residential
/// site by its name alone, with no address in its text or its preview.
/// Notes are never indexed: requesters search this index too.
pub fn index_document_from_site(site: &models::Site, client_name: Option<&str>) -> IndexDocument {
    let metadata = if site.residential {
        String::new()
    } else {
        [
            site.code.as_deref(),
            site.kind.as_deref(),
            site.street.as_deref(),
            site.city.as_deref(),
            site.region.as_deref(),
            site.postal_code.as_deref(),
            site.country.as_deref(),
            client_name,
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ")
    };
    IndexDocument::new(EntityType::Site, site.id as i64, &site.name, "")
        .metadata(metadata)
        .url(site_url(site.id))
        .preview(site_address(site).unwrap_or_default())
        .updated_at(site.updated_at.timestamp())
        .workspace_id(site.workspace_id as i64)
}

/// The search document of a location inside `site`, titled by its name path
/// ("Head office › Level 2 › Comms room"), so the location's own name or any
/// name above it finds it. Its notes are never indexed, and its preview
/// carries the site's address only when the site isn't residential.
pub fn index_document_from_site_location(
    site: &models::Site,
    location: &models::SiteLocation,
    path: &str,
) -> IndexDocument {
    IndexDocument::new(EntityType::SiteLocation, location.id as i64, path, "")
        .metadata(location.kind.clone().unwrap_or_default())
        .url(format!("{}/{}", site_url(site.id), location.id))
        .preview(site_address(site).unwrap_or_default())
        .updated_at(location.updated_at.timestamp())
        .workspace_id(location.workspace_id as i64)
}

/// The documents of a site and the locations inside it: the site's own and
/// one per live location. An archived site has none, nor has an archived
/// location.
pub fn index_documents_from_site(entry: &SearchEntry) -> Vec<IndexDocument> {
    let site = &entry.site;
    if site.archived_at.is_some() {
        return Vec::new();
    }
    std::iter::once(index_document_from_site(site, entry.client_name.as_deref()))
        .chain(
            entry
                .locations
                .iter()
                .filter(|(location, _)| location.archived_at.is_none())
                .map(|(location, path)| index_document_from_site_location(site, location, path)),
        )
        .collect()
}

/// Where a client's hit opens.
pub fn client_url(client_id: i32) -> String {
    format!("/clients/{client_id}")
}

/// The search document of a live client: its name and code, never its notes
/// (requesters search this index too). An archived client has none.
pub fn index_document_from_client(client: &models::Client) -> Option<IndexDocument> {
    client.archived_at.is_none().then(|| {
        IndexDocument::new(EntityType::Client, client.id as i64, &client.name, "")
            .metadata(client.code.clone().unwrap_or_default())
            .url(client_url(client.id))
            .updated_at(client.updated_at.timestamp())
            .workspace_id(client.workspace_id as i64)
    })
}

/// Replace the documents of a site and every location in `entry` with what
/// they now are: written while live, taken out once archived.
pub fn replace_site_documents(
    writer: &IndexWriter,
    schema: &SearchSchema,
    entry: &SearchEntry,
) -> tantivy::Result<()> {
    delete_document_from_index(writer, schema, EntityType::Site, &entry.site.id.to_string())?;
    for (location, _) in &entry.locations {
        delete_document_from_index(
            writer,
            schema,
            EntityType::SiteLocation,
            &location.id.to_string(),
        )?;
    }
    for doc in index_documents_from_site(entry) {
        add_document_to_index(writer, schema, &doc)?;
    }
    Ok(())
}

/// Add a document to the index
pub fn add_document_to_index(
    writer: &IndexWriter,
    schema: &SearchSchema,
    doc: &IndexDocument,
) -> tantivy::Result<()> {
    // First, delete any existing document with the same ID
    let id_term = Term::from_field_text(schema.id, &doc.id);
    writer.delete_term(id_term);

    // Build the document explicitly (rather than the `doc!` macro) so the
    // workspace_id field can be added once per membership: Tantivy treats a
    // field added N times as N values, and a TermQuery matches if any value
    // equals the term. Entities carry a single workspace_id; a user carries
    // one per workspace membership.
    let mut tdoc = TantivyDocument::new();
    tdoc.add_text(schema.id, &doc.id);
    tdoc.add_text(schema.entity_type, doc.entity_type.as_str());
    tdoc.add_i64(schema.entity_id, doc.entity_id);
    tdoc.add_text(schema.title, &doc.title);
    tdoc.add_text(schema.content, &doc.content);
    tdoc.add_text(schema.metadata, &doc.metadata);
    tdoc.add_text(schema.url, &doc.url);
    tdoc.add_text(schema.preview, &doc.preview);
    tdoc.add_i64(schema.updated_at, doc.updated_at);
    tdoc.add_i64(schema.is_internal, if doc.is_internal { 1 } else { 0 });
    for &workspace_id in &doc.workspace_ids {
        tdoc.add_i64(schema.workspace_id, workspace_id);
    }
    // Only attributed kinds (ticket / comment / documentation) carry this;
    // absent for the rest, so they never match a `from:` filter.
    if let Some(author_uuid) = &doc.author_uuid {
        tdoc.add_text(schema.author_uuid, author_uuid);
    }

    writer.add_document(tdoc)?;

    Ok(())
}

/// Delete a document from the index by its composite ID key (e.g. "ticket-123" or "user-uuid")
pub fn delete_document_from_index(
    writer: &IndexWriter,
    schema: &SearchSchema,
    entity_type: EntityType,
    key: &str,
) -> tantivy::Result<()> {
    let id = format!("{}-{}", entity_type.as_str(), key);
    let id_term = Term::from_field_text(schema.id, &id);
    writer.delete_term(id_term);
    Ok(())
}

/// Rebuild the entire index from the database
pub fn rebuild_index(
    conn: &mut DbConnection,
    writer: &IndexWriter,
    schema: &SearchSchema,
) -> Result<IndexStats, Box<dyn std::error::Error + Send + Sync>> {
    use crate::schema::{
        article_contents, assets, attachments, comments, documentation_pages, projects, tickets,
        users,
    };

    info!("Starting full index rebuild");

    let mut stats = IndexStats::default();

    // Index all tickets with their article contents. Their states'
    // categories are read first, for `index_document_from_ticket`.
    crate::repository::workflow_states::remember_visible_categories(conn)?;
    let all_tickets: Vec<models::Ticket> = tickets::table.load(conn)?;
    let all_article_contents: Vec<models::ArticleContent> = article_contents::table.load(conn)?;

    // Build a map of ticket_id to article_content
    let article_content_map: std::collections::HashMap<i32, &models::ArticleContent> =
        all_article_contents
            .iter()
            .filter_map(|ac| ac.ticket_id.map(|tid| (tid, ac)))
            .collect();

    info!(count = all_tickets.len(), "Indexing tickets");
    for ticket in &all_tickets {
        let article_content = article_content_map.get(&ticket.id).copied();
        let doc = index_document_from_ticket(ticket, article_content);
        if let Err(e) = add_document_to_index(writer, schema, &doc) {
            warn!(ticket_id = ticket.id, error = ?e, "Failed to index ticket");
        } else {
            stats.tickets += 1;
        }
    }

    // Build a map of ticket IDs to titles for comments
    let ticket_titles: std::collections::HashMap<i32, String> = all_tickets
        .iter()
        .map(|t| (t.id, t.title.clone()))
        .collect();

    // Index all comments
    let all_comments: Vec<models::Comment> = comments::table.load(conn)?;
    info!(count = all_comments.len(), "Indexing comments");
    for comment in &all_comments {
        let ticket_title = ticket_titles
            .get(&comment.ticket_id)
            .map(|s| s.as_str())
            .unwrap_or("Unknown Ticket");
        let doc = index_document_from_comment(comment, ticket_title);
        if let Err(e) = add_document_to_index(writer, schema, &doc) {
            warn!(comment_id = comment.id, error = ?e, "Failed to index comment");
        } else {
            stats.comments += 1;
        }
    }

    // Index all attachments with transcriptions
    let all_attachments: Vec<models::Attachment> = attachments::table
        .filter(attachments::transcription.is_not_null())
        .load(conn)?;
    info!(
        count = all_attachments.len(),
        "Indexing attachments with transcriptions"
    );
    for attachment in &all_attachments {
        if let Some(comment_id) = attachment.comment_id {
            // Get the ticket_id from the comment
            if let Ok(comment) = comments::table
                .find(comment_id)
                .first::<models::Comment>(conn)
            {
                let ticket_title = ticket_titles
                    .get(&comment.ticket_id)
                    .map(|s| s.as_str())
                    .unwrap_or("Unknown Ticket");
                let doc = index_document_from_attachment(
                    attachment,
                    comment.ticket_id,
                    ticket_title,
                    comment.is_internal,
                );
                if let Err(e) = add_document_to_index(writer, schema, &doc) {
                    warn!(attachment_id = attachment.id, error = ?e, "Failed to index attachment");
                } else {
                    stats.attachments += 1;
                }
            }
        }
    }

    // Index all documentation pages, except those in Trash
    let all_docs: Vec<models::DocumentationPage> = documentation_pages::table
        .filter(documentation_pages::status.ne(models::DocumentationStatus::Deleted))
        .load(conn)?;
    info!(count = all_docs.len(), "Indexing documentation pages");
    for doc_page in &all_docs {
        let doc = index_document_from_documentation(doc_page);
        if let Err(e) = add_document_to_index(writer, schema, &doc) {
            warn!(doc_id = doc_page.id, error = ?e, "Failed to index documentation");
        } else {
            stats.documentation += 1;
        }
    }

    // Index all devices, each with its records' text.
    let all_devices: Vec<models::Asset> = assets::table.load(conn)?;
    let record_text = crate::repository::asset_record_list::search_text(conn, None)?;
    let staff_only = staff_only_by_kind(&crate::schema::asset_kinds::table.load(conn)?);
    info!(count = all_devices.len(), "Indexing devices");
    for device in &all_devices {
        let records = record_text
            .get(&device.id)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let hidden = staff_only
            .get(&(device.workspace_id, device.kind.clone()))
            .cloned()
            .unwrap_or_default();
        let doc = index_document_from_device(device, records, &hidden);
        if let Err(e) = add_document_to_index(writer, schema, &doc) {
            warn!(device_id = device.id, error = ?e, "Failed to index device");
        } else {
            stats.devices += 1;
        }
    }

    // Index every person, one document per workspace they are an active
    // member of, with their mail address there.
    let all_uuids: Vec<uuid::Uuid> = users::table.select(users::uuid).load(conn)?;
    info!(count = all_uuids.len(), "Indexing users");
    for chunk in all_uuids.chunks(500) {
        for (user, per_workspace) in
            crate::repository::search_reindex::users_for_index(conn, chunk)?
        {
            let docs = index_documents_from_user(&user, &per_workspace);
            if let Err(e) = replace_user_documents(writer, schema, user.uuid, &docs) {
                warn!(user_uuid = %user.uuid, error = ?e, "Failed to index user");
            } else {
                stats.users += 1;
            }
        }
    }

    // Index all projects
    let all_projects: Vec<models::Project> = projects::table.load(conn)?;
    info!(count = all_projects.len(), "Indexing projects");
    for project in &all_projects {
        let doc = index_document_from_project(project);
        if let Err(e) = add_document_to_index(writer, schema, &doc) {
            warn!(project_id = project.id, error = ?e, "Failed to index project");
        } else {
            stats.projects += 1;
        }
    }

    // Index every live site, and the live locations inside each by their
    // name paths. Read through the place rule, as the system.
    let all_sites =
        crate::repository::places::search::all_live_entries(conn, &PlaceReader::System)?;
    info!(count = all_sites.len(), "Indexing sites");
    for entry in &all_sites {
        for doc in index_documents_from_site(entry) {
            if let Err(e) = add_document_to_index(writer, schema, &doc) {
                warn!(id = %doc.id, error = ?e, "Failed to index a place");
            } else {
                stats.add_place(doc.entity_type);
            }
        }
    }

    // Every live client, as the system.
    let all_clients =
        crate::repository::places::search::all_live_clients(conn, &PlaceReader::System)?;
    for client in &all_clients {
        if let Some(doc) = index_document_from_client(client) {
            if let Err(e) = add_document_to_index(writer, schema, &doc) {
                warn!(id = %doc.id, error = ?e, "Failed to index a client");
            } else {
                stats.add_place(doc.entity_type);
            }
        }
    }

    // Note: Caller is responsible for committing the writer

    info!(
        tickets = stats.tickets,
        comments = stats.comments,
        documentation = stats.documentation,
        attachments = stats.attachments,
        devices = stats.devices,
        users = stats.users,
        projects = stats.projects,
        indexed_sites = stats.sites,
        indexed_site_locations = stats.site_locations,
        indexed_clients = stats.clients,
        "Index rebuild complete"
    );

    Ok(stats)
}

/// Statistics from an index rebuild operation
#[derive(Debug, Default)]
pub struct IndexStats {
    pub tickets: usize,
    pub comments: usize,
    pub documentation: usize,
    pub attachments: usize,
    pub devices: usize,
    pub users: usize,
    pub projects: usize,
    pub sites: usize,
    pub site_locations: usize,
    pub clients: usize,
}

impl IndexStats {
    pub fn total(&self) -> usize {
        self.tickets
            + self.comments
            + self.documentation
            + self.attachments
            + self.devices
            + self.users
            + self.projects
            + self.sites
            + self.site_locations
            + self.clients
    }

    /// Count a place document written: a site's, a location's or a
    /// client's.
    pub fn add_place(&mut self, entity_type: EntityType) {
        match entity_type {
            EntityType::Site => self.sites += 1,
            EntityType::SiteLocation => self.site_locations += 1,
            EntityType::Client => self.clients += 1,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_person_has_one_document_per_workspace_with_its_address_there() {
        let mut conn = crate::test_helpers::setup_test_connection();
        let user = crate::test_helpers::TestFixtures::create_user(&mut conn, "Sam", "user");
        let docs = index_documents_from_user(
            &user,
            &[
                (1, Some("sam@one.test".to_string())),
                (2, Some("sam@two.test".to_string())),
                (3, None),
            ],
        );
        assert_eq!(docs.len(), 3);
        for (doc, (ws, email)) in
            docs.iter()
                .zip([(1i64, "sam@one.test"), (2, "sam@two.test"), (3, "")])
        {
            assert_eq!(
                doc.workspace_ids,
                vec![ws],
                "tagged with its workspace alone"
            );
            assert_eq!(doc.preview, email, "its address there, and no other");
            assert_eq!(doc.url, user_url(user.uuid));
            assert_eq!(user_of_document_id(&doc.id), Some(user.uuid));
        }
        assert!(index_documents_from_user(&user, &[]).is_empty());
    }

    fn site(id: i32, name: &str, residential: bool) -> models::Site {
        let now = chrono::Utc::now();
        models::Site {
            id,
            workspace_id: 4,
            name: name.into(),
            code: Some("NTH-DEPOT".into()),
            kind: Some("warehouse".into()),
            status: "active".into(),
            street: Some("9 Wattle Lane".into()),
            city: Some("Fernvale".into()),
            region: Some("VIC".into()),
            postal_code: Some("3999".into()),
            country: Some("AU".into()),
            latitude: Some(-37.8),
            longitude: Some(145.0),
            geocode_precision: None,
            geocode_source: Some("manual".into()),
            geocode_place_confirmed: None,
            geocoded_at: None,
            geocoded_hash: None,
            address_hash: None,
            time_zone: None,
            notes: Some("Gate code 7731".into()),
            residential,
            origin_person_uuid: None,
            external_ref: None,
            source: "manual".into(),
            import_job_id: None,
            created_at: now,
            created_by: None,
            updated_at: now,
            archived_at: None,
            address_changed_at: None,
            client_id: None,
        }
    }

    fn location(id: i32, parent_id: Option<i32>, name: &str) -> models::SiteLocation {
        let now = chrono::Utc::now();
        models::SiteLocation {
            id,
            workspace_id: 4,
            site_id: 1,
            parent_id,
            name: name.into(),
            kind: Some("room".into()),
            depth: 1,
            sort_order: 0,
            latitude: None,
            longitude: None,
            notes: Some("Key under the mat".into()),
            archived_at: None,
            created_at: now,
            created_by: None,
            updated_at: now,
        }
    }

    fn entry(site: models::Site, rows: Vec<models::SiteLocation>) -> SearchEntry {
        let mut paths = crate::repository::places::locations::name_paths(&site.name, &rows);
        let locations = rows
            .into_iter()
            .map(|l| {
                let path = paths.remove(&l.id).expect("path");
                (l, path)
            })
            .collect();
        SearchEntry {
            site,
            locations,
            client_name: None,
        }
    }

    #[test]
    fn a_business_site_is_found_by_its_name_code_address_and_client_and_never_its_notes() {
        let doc = index_document_from_site(&site(1, "North depot", false), Some("Kestrel Freight"));
        assert_eq!(doc.id, "site-1");
        assert_eq!(doc.title, "North depot");
        for part in [
            "NTH-DEPOT",
            "warehouse",
            "9 Wattle Lane",
            "Fernvale",
            "3999",
            "Kestrel Freight",
        ] {
            assert!(doc.metadata.contains(part), "{part}: {doc:?}");
        }
        assert_eq!(doc.preview, "9 Wattle Lane, Fernvale VIC 3999, AU");
        assert_eq!(doc.url, "/places/1");
        assert_eq!(doc.workspace_ids, vec![4]);
        assert!(!format!("{doc:?}").contains("Gate code"));
    }

    #[test]
    fn a_client_is_found_by_its_name_and_code_and_never_its_notes() {
        let client = models::Client {
            id: 3,
            workspace_id: 4,
            name: "Kestrel Freight".into(),
            code: Some("KEST".into()),
            notes: Some("Gate code 4412".into()),
            external_ref: None,
            source: "manual".into(),
            import_job_id: None,
            archived_at: None,
            created_at: chrono::Utc::now(),
            created_by: None,
            updated_at: chrono::Utc::now(),
        };
        let doc = index_document_from_client(&client).expect("a live client");
        assert_eq!(doc.id, "client-3");
        assert_eq!(doc.title, "Kestrel Freight");
        assert_eq!(doc.metadata, "KEST");
        assert_eq!(doc.url, "/clients/3");
        assert!(!format!("{doc:?}").contains("Gate code"));
        let archived = models::Client {
            archived_at: Some(chrono::Utc::now()),
            ..client
        };
        assert!(index_document_from_client(&archived).is_none());
    }

    #[test]
    fn a_residential_site_is_found_by_its_name_alone() {
        let home = site(2, "Fern's place", true);
        let rows = vec![location(5, None, "Study")];
        let docs = index_documents_from_site(&SearchEntry {
            client_name: Some("Kestrel Freight".into()),
            ..entry(home, rows)
        });
        assert_eq!(docs.len(), 2);
        assert_eq!(docs[0].title, "Fern's place");
        assert_eq!(docs[0].metadata, "");
        assert_eq!(docs[1].title, "Fern's place › Study");
        for doc in &docs {
            let text = format!("{doc:?}");
            for part in [
                "Wattle",
                "Fernvale",
                "3999",
                "VIC",
                "NTH-DEPOT",
                "Gate code",
                "Key under",
                "Kestrel",
            ] {
                assert!(!text.contains(part), "{part}: {text}");
            }
            assert_eq!(doc.preview, "");
        }
    }

    #[test]
    fn a_location_is_titled_by_its_name_path_and_an_archived_place_has_no_document() {
        let rows = vec![
            location(5, None, "Level 2"),
            location(6, Some(5), "Comms room"),
            models::SiteLocation {
                archived_at: Some(chrono::Utc::now()),
                ..location(7, Some(5), "Old store")
            },
        ];
        let docs = index_documents_from_site(&entry(site(1, "North depot", false), rows.clone()));
        let titles: Vec<(&str, &str)> = docs
            .iter()
            .map(|d| (d.id.as_str(), d.title.as_str()))
            .collect();
        assert_eq!(
            titles,
            vec![
                ("site-1", "North depot"),
                ("site_location-5", "North depot › Level 2"),
                ("site_location-6", "North depot › Level 2 › Comms room"),
            ]
        );
        assert_eq!(docs[2].url, "/places/1/6");
        assert_eq!(docs[2].preview, "9 Wattle Lane, Fernvale VIC 3999, AU");
        assert!(!format!("{docs:?}").contains("Key under"));

        let archived = models::Site {
            archived_at: Some(chrono::Utc::now()),
            ..site(1, "North depot", false)
        };
        assert!(index_documents_from_site(&entry(archived, rows)).is_empty());
    }
}
