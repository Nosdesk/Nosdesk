use diesel::prelude::*;
use diesel::QueryResult;
use serde_json::json;

use crate::db::DbConnection;
use crate::models::*;
use crate::schema::*;
use crate::sync::emit::{self, SyncEmit};
use crate::sync::groups;

/// Observer fired after a comment is successfully created. The
/// search service uses it to index the comment with its parent
/// ticket title, so any handler that creates a comment populates
/// the index automatically.
pub trait CommentCreatedObserver: Send + Sync {
    fn comment_created(&self, comment: &Comment, ticket_title: &str);
}

/// Observer fired after a comment is hard-deleted. Implementor
/// removes the comment from the search index.
pub trait CommentDeletedObserver: Send + Sync {
    fn comment_deleted(&self, comment_id: i32);
}

// Comment operations
pub fn get_comments_by_ticket_id(
    conn: &mut DbConnection,
    ticket_id: i32,
    audience: crate::repository::ticket_visibility::CommentAudience,
) -> QueryResult<Vec<Comment>> {
    let mut query = comments::table
        .filter(comments::ticket_id.eq(ticket_id))
        .into_boxed();
    if !audience.includes_internal() {
        query = query.filter(comments::is_internal.eq(false));
    }
    query.order(comments::created_at.desc()).load(conn)
}

/// Requester-visible comment list: drops internal notes and soft-deleted
/// rows. Used by the guest-portal / public status views. Never call this
/// from tech-facing endpoints — techs need to see internal notes.
pub fn get_public_comments_by_ticket_id(
    conn: &mut DbConnection,
    ticket_id: i32,
) -> QueryResult<Vec<Comment>> {
    comments::table
        .filter(comments::ticket_id.eq(ticket_id))
        .filter(comments::is_internal.eq(false))
        .filter(comments::deleted_at.is_null())
        .order(comments::created_at.desc())
        .load(conn)
}

/// Batch-resolve comment ids to `(ticket_id, is_internal)`. The sync
/// visibility layer uses this to gate `attachment.created` actions —
/// which carry only `comment_id` — by their parent comment's ticket and
/// internal flag. Comment ids not present in the map (deleted/unknown)
/// are treated as not-visible by the caller.
pub fn ticket_and_internal_for_comments(
    conn: &mut DbConnection,
    comment_ids: &[i32],
) -> QueryResult<std::collections::HashMap<i32, (i32, bool)>> {
    if comment_ids.is_empty() {
        return Ok(std::collections::HashMap::new());
    }
    let rows: Vec<(i32, i32, bool)> = comments::table
        .filter(comments::id.eq_any(comment_ids))
        .select((comments::id, comments::ticket_id, comments::is_internal))
        .load(conn)?;
    Ok(rows
        .into_iter()
        .map(|(id, ticket_id, is_internal)| (id, (ticket_id, is_internal)))
        .collect())
}

/// Typed annotation describing where a comment originated, attached
/// to the `comment.created` sync_actions row so the activity feed
/// can render richer phrasing than "System commented on this
/// ticket".
///
/// Mirrors `repository::tickets::TicketCreationAnnotation`: every
/// field optional, callers populate just what they know. The
/// annotation lives on the comment.created event's `data.created_via`
/// nested object — same shape as the ticket.created annotation so
/// the frontend can reuse one parser.
#[derive(Debug, Clone, Default)]
pub struct CommentCreationAnnotation {
    /// Origin tag the renderer switches on. Conventional values
    /// match the ticket-side tags:
    ///   * `"channel:<provider>"` for inbound channel comments.
    ///   * `"guest_portal"` for the initial portal-form comment.
    /// Other values fall through to a generic "commented" line.
    pub source: Option<String>,
    /// Old mail a newly connected mailbox brought in: it reopens nothing,
    /// notifies nobody and runs no reply rules. Carried on `created_via` as
    /// `imported: true` for the notification deriver and the rules engine.
    pub imported: bool,
}

/// "Staff" post-W2: workspace owner/admin/agent in `workspace_id`, or any
/// platform admin.
pub fn is_workspace_staff(conn: &mut DbConnection, user: uuid::Uuid, workspace_id: i32) -> bool {
    use crate::schema::{users, workspace_members};
    diesel::dsl::select(diesel::dsl::exists(
        users::table.filter(users::uuid.eq(user)).filter(
            users::platform_role
                .eq("platform_admin")
                .or(diesel::dsl::exists(
                    workspace_members::table
                        .filter(workspace_members::user_uuid.eq(users::uuid))
                        .filter(workspace_members::workspace_id.eq(workspace_id))
                        .filter(workspace_members::role.eq_any(vec!["owner", "admin", "agent"]))
                        .filter(workspace_members::removed_at.is_null()),
                )),
        ),
    ))
    .get_result::<bool>(conn)
    .unwrap_or(false)
}

/// A requester replying to their own done or cancelled request reopens it in
/// the workspace's default state. The change is written as the requester's,
/// because their reply made it, so they aren't then emailed about their own
/// action; the caller's actor is restored afterwards. True when it reopened
/// the ticket: its update then carried the ticket's new `updated_at`.
fn reopen_on_requester_reply(
    conn: &mut DbConnection,
    parent: &Ticket,
    author: uuid::Uuid,
) -> QueryResult<bool> {
    use crate::models::WorkflowStateCategory as Cat;
    if parent.requester_uuid != Some(author) {
        return Ok(false);
    }
    let category = crate::repository::workflow_states::category_of(conn, parent.workflow_state_id)?;
    if !matches!(category, Some(Cat::Done | Cat::Cancelled))
        || is_workspace_staff(conn, author, parent.workspace_id)
    {
        return Ok(false);
    }
    // A merged request isn't reopened: it was merged into another one, which
    // carries the conversation on.
    if crate::repository::ticket_merge::is_merge_source(conn, parent.id)? {
        return Ok(false);
    }
    let open = crate::repository::workflow_states::default_state(conn)?;

    #[derive(diesel::QueryableByName)]
    struct Actor {
        #[diesel(sql_type = diesel::sql_types::Text)]
        uuid: String,
        #[diesel(sql_type = diesel::sql_types::Text)]
        kind: String,
        #[diesel(sql_type = diesel::sql_types::Text)]
        reference: String,
    }
    let caller: Actor = diesel::sql_query(
        "SELECT COALESCE(current_setting('app.actor_uuid', true), '') AS uuid, \
                COALESCE(current_setting('app.actor_kind', true), '') AS kind, \
                COALESCE(current_setting('app.actor_ref', true), '') AS reference",
    )
    .get_result(conn)?;
    let restore = |conn: &mut DbConnection| {
        diesel::sql_query(
            "SELECT set_config('app.actor_uuid', $1, true), \
                    set_config('app.actor_kind', $2, true), \
                    set_config('app.actor_ref', $3, true)",
        )
        .bind::<diesel::sql_types::Text, _>(&caller.uuid)
        .bind::<diesel::sql_types::Text, _>(&caller.kind)
        .bind::<diesel::sql_types::Text, _>(&caller.reference)
        .execute(conn)
    };
    diesel::sql_query(
        "SELECT set_config('app.actor_uuid', $1, true), \
                set_config('app.actor_kind', 'user', true), \
                set_config('app.actor_ref', 'reopened_by_reply', true)",
    )
    .bind::<diesel::sql_types::Text, _>(author.to_string())
    .execute(conn)?;
    let reopened = crate::repository::tickets::update_ticket_partial(
        conn,
        parent.id,
        crate::models::TicketUpdate {
            workflow_state_id: Some(open.id),
            updated_at: Some(chrono::Utc::now().naive_utc()),
            ..Default::default()
        },
        None,
    );
    // A declined request the requester comes back to asks for approval again,
    // under the requester's name like the reopen itself.
    let restarted = match &reopened {
        Ok(ticket) => crate::repository::ticket_approvals::restart_if_declined(conn, ticket),
        Err(_) => Ok(()),
    };
    restore(conn)?;
    restarted?;
    reopened.map(|_| true).map_err(Into::into)
}

/// Bare create — UI handlers, the import binary, and any caller
/// without specific channel/portal context land here.
pub fn create_comment(
    conn: &mut DbConnection,
    new_comment: NewComment,
    observer: Option<&dyn CommentCreatedObserver>,
) -> QueryResult<Comment> {
    create_comment_with_annotation(
        conn,
        new_comment,
        CommentCreationAnnotation::default(),
        observer,
    )
}

/// A comment's channel record with no one in it but by key: the To and Cc
/// of the mail it came from go (whoever was copied in is a watcher), and so
/// do the name and address an import found for its author (the comment's
/// author is its key, and the source's id stays).
pub fn channel_record_without_people(metadata: &mut Option<serde_json::Value>) {
    let Some(serde_json::Value::Object(map)) = metadata else {
        return;
    };
    map.remove("recipients");
    if let Some(serde_json::Value::Object(import)) = map.get_mut("import") {
        import.remove("author_name");
        import.remove("author_email");
    }
}

/// Create with explicit origin annotation. The inbound channel
/// pipeline and the guest portal handler use this; everything else
/// stays on the bare `create_comment`.
pub fn create_comment_with_annotation(
    conn: &mut DbConnection,
    mut new_comment: NewComment,
    annotation: CommentCreationAnnotation,
    observer: Option<&dyn CommentCreatedObserver>,
) -> QueryResult<Comment> {
    // Every NEW html comment must declare its render tier: the
    // frontend's `(content_format = html, render_kind = NULL)`
    // fallback is the sandboxed email iframe, a quarantine reserved
    // for rows ingested before the render-kind pipeline existed. A
    // caller that leaves the tier unset (ContentFormat defaults to
    // Html for wire compatibility, so this is an easy trap) means
    // ordinary inline HTML, so stamp `simple` here at the shared
    // choke point rather than trusting each producer to remember.
    // The email pipeline always sets its classified tier before
    // reaching this function; plaintext/markdown rows keep NULL and
    // render through their own inline paths.
    if new_comment.content_format == ContentFormat::Html && new_comment.render_kind.is_none() {
        new_comment.render_kind = Some("simple".to_string());
    }
    channel_record_without_people(&mut new_comment.channel_metadata);
    // A mention names its person by key: the stored comment keeps the
    // `data-uuid` and drops the name and photo a composer may have written,
    // and whoever renders it names the person as they are now.
    if new_comment.content_format == ContentFormat::Html {
        use crate::services::notifications::mentions::key_only;
        new_comment.content = key_only(&new_comment.content).into_owned();
        if let Some(new_content) = new_comment.new_content.take() {
            new_comment.new_content = Some(key_only(&new_content).into_owned());
        }
    }
    let ticket_id = new_comment.ticket_id;
    let comment = conn.transaction::<Comment, diesel::result::Error, _>(|conn| {
        // Whether the author wrote this or an agent did with their token is
        // the session's to say, here for every caller, so no path can post
        // as an agent without it showing.
        new_comment.via = crate::sync::session::current_via(conn)?.map(|v| v.as_str().to_string());

        // Resolve the parent ticket up front. Loading it here surfaces
        // a missing-parent error from the FK with a clear "ticket
        // doesn't exist" semantic, instead of letting the comment
        // INSERT below fail with a generic FK violation. The parent
        // is also needed for sync_groups computation; one query
        // serves both purposes.
        let parent: Ticket = tickets::table.find(ticket_id).first(conn)?;

        let comment: Comment = diesel::insert_into(comments::table)
            .values(&new_comment)
            .get_result(conn)?;

        let groups = groups::for_ticket(conn, &parent)?;

        // Mirrors the `ticket.created` annotation shape so the
        // frontend reads `data.created_via` the same way regardless
        // of event aggregate. Always emitted (even with all fields
        // None) for shape stability. The sender is the comment's
        // `user_uuid`, never their address or name: history holds keys.
        let mut created_via = json!({
            "source": annotation.source,
        });
        if annotation.imported {
            created_via["imported"] = json!(true);
        }

        emit::record(
            conn,
            SyncEmit {
                aggregate: SyncAggregate::Comment,
                aggregate_id: comment.id.to_string(),
                op: SyncOp::Insert,
                event_type: "comment.created",
                data: json!({
                    "id": comment.id,
                    "ticket_id": comment.ticket_id,
                    "user_uuid": comment.user_uuid,
                    "is_internal": comment.is_internal,
                    "content_format": comment.content_format,
                    // Render tier travels with the change log so a live
                    // comment renders the same as one rehydrated on
                    // refresh (no render_kind here meant a live HTML
                    // comment fell back to the legacy-html iframe path).
                    "render_kind": comment.render_kind,
                    // "via MCP" beside the author, live as on reload.
                    "via": comment.via,
                    // Render essentials so the detail view can show a
                    // comment from the pool alone (Phase 2 pool-native
                    // ticket view). The quote split travels too: without
                    // it the pool-native view falls back to the full
                    // `content` and email comments render their entire
                    // quoted thread inline (no disclosure). `content`
                    // already carries the whole body, so shipping the
                    // split adds at most a second copy — the "lazy fetch
                    // on expand" this comment used to promise was never
                    // built. Raw source + channel_metadata stay off.
                    "content": comment.content,
                    "new_content": comment.new_content,
                    "quoted_content": comment.quoted_content,
                    "created_at": comment.created_at,
                    "created_via": created_via,
                    // What the notification deriver needs to fan out
                    // (requester, assignee, entity title) without
                    // querying the ticket back.
                    "ticket_title": parent.title,
                    "ticket_requester_uuid": parent.requester_uuid,
                    "ticket_assignee_uuid": parent.assignee_uuid,
                }),
                groups: groups.clone(),
                causation_id: None,
            },
        )?;

        record_ticket_references(conn, &comment, &parent)?;

        let reopened = if !comment.is_internal && !annotation.imported {
            reopen_on_requester_reply(conn, &parent, new_comment.user_uuid)?
        } else {
            false
        };

        // SLA response-timer stamp. The first non-internal comment by
        // a staff member (admin / technician) marks the moment the
        // response target was met. Stamped idempotently with a
        // `first_response_at IS NULL` predicate so concurrent first
        // replies don't race. Internal notes and requester replies
        // don't count — industry convention.
        if !comment.is_internal && parent.first_response_at.is_none() {
            // "Staff" post-W2: workspace owner/admin/agent in the
            // ticket's own workspace, or any platform admin. Scoped to
            // `parent.workspace_id` so the check is correct under hosted
            // multi-tenancy, not just the single-tenant bootstrap.
            let is_staff = is_workspace_staff(conn, new_comment.user_uuid, parent.workspace_id);
            if is_staff {
                let stamped = diesel::update(tickets::table.find(ticket_id))
                    .filter(tickets::first_response_at.is_null())
                    .set(tickets::first_response_at.eq(diesel::dsl::now))
                    .execute(conn)?;
                // Only emit the sla_updated event when we actually
                // won the idempotency race; otherwise another comment
                // already stamped and we'd broadcast a duplicate.
                if stamped > 0 {
                    let updated_ticket: Ticket = tickets::table.find(ticket_id).first(conn)?;
                    let sla = crate::services::sla::recompute_and_stamp_sla_for_ticket(
                        conn,
                        &updated_ticket,
                    );
                    emit::record(
                        conn,
                        SyncEmit {
                            aggregate: SyncAggregate::Ticket,
                            aggregate_id: ticket_id.to_string(),
                            op: SyncOp::Update,
                            event_type: "ticket.sla_updated",
                            data: json!({
                                "id": ticket_id,
                                "first_response_at": updated_ticket.first_response_at,
                                "sla": sla,
                            }),
                            groups,
                            causation_id: None,
                        },
                    )?;
                }
            }
        }

        // The reply is the ticket's latest activity: lists sorted by it move
        // the ticket up on every client, from the one event that says so.
        // A reopen's update already carried it.
        if !reopened {
            crate::repository::tickets::record_activity(conn, ticket_id)?;
        }

        Ok(comment)
    })?;

    if let Some(observer) = observer {
        let ticket_title = tickets::table
            .find(ticket_id)
            .select(tickets::title)
            .first::<String>(conn)
            .unwrap_or_else(|_| String::from("Unknown Ticket"));
        observer.comment_created(&comment, &ticket_title);
    }

    Ok(comment)
}

/// Write a reply a helpdesk import brings across: history, with the date the
/// source recorded.
///
/// It does none of what a new reply does to its ticket: no `updated_at` bump,
/// no reopen, no first-response stamp, no ticket references (an old "#123"
/// means the source's ticket 123, which may not be ours). The loader sets the
/// ticket's dates itself. It sends one `comment.created`, shaped like a live
/// reply's so the ticket view renders it from the pool, with `created_via`
/// naming the source and `imported: true`. Run it under an `import:<job>`
/// actor reference and the outboxes skip it.
///
/// Like any reply, it can't go on a ticket merged into another one, and its
/// author is one of the ticket's workspace's people.
pub fn import_comment(
    conn: &mut DbConnection,
    row: NewImportedComment,
    source: &str,
) -> QueryResult<Comment> {
    conn.transaction(|conn| {
        let parent: Ticket = tickets::table.find(row.ticket_id).first(conn)?;
        if crate::repository::ticket_merge::is_merge_source(conn, parent.id)? {
            return Err(crate::repository::tickets::TicketWriteError::Merged.into());
        }
        crate::repository::tickets::ensure_requester(conn, parent.workspace_id, row.user_uuid)?;
        // Mentions keep the person's key alone, as a live reply's do.
        let mut row = row;
        channel_record_without_people(&mut row.channel_metadata);
        if row.content_format == ContentFormat::Html {
            use crate::services::notifications::mentions::key_only;
            row.content = key_only(&row.content).into_owned();
        }
        let comment: Comment = diesel::insert_into(comments::table)
            .values(&row)
            .get_result(conn)?;
        let groups = groups::for_ticket(conn, &parent)?;
        emit::record(
            conn,
            SyncEmit {
                aggregate: SyncAggregate::Comment,
                aggregate_id: comment.id.to_string(),
                op: SyncOp::Insert,
                event_type: "comment.created",
                data: json!({
                    "id": comment.id,
                    "ticket_id": comment.ticket_id,
                    "user_uuid": comment.user_uuid,
                    "is_internal": comment.is_internal,
                    "content_format": comment.content_format,
                    "render_kind": comment.render_kind,
                    "content": comment.content,
                    "new_content": comment.new_content,
                    "quoted_content": comment.quoted_content,
                    "created_at": comment.created_at,
                    "created_via": {
                        "source": format!("import:{source}"),
                        "imported": true,
                    },
                    "ticket_title": parent.title,
                    "ticket_requester_uuid": parent.requester_uuid,
                    "ticket_assignee_uuid": parent.assignee_uuid,
                }),
                groups,
                causation_id: None,
            },
        )?;
        Ok(comment)
    })
}

/// The ticket each of `comment_ids` is on, for those that are replies in
/// `workspace_id`.
pub fn tickets_of(
    conn: &mut DbConnection,
    workspace_id: i32,
    comment_ids: &[i32],
) -> QueryResult<std::collections::HashMap<i32, i32>> {
    if comment_ids.is_empty() {
        return Ok(std::collections::HashMap::new());
    }
    Ok(comments::table
        .filter(comments::workspace_id.eq(workspace_id))
        .filter(comments::id.eq_any(comment_ids))
        .select((comments::id, comments::ticket_id))
        .load::<(i32, i32)>(conn)?
        .into_iter()
        .collect())
}

/// Record the tickets a new comment references through `ticket_link`
/// nodes and emit one `ticket_reference.added` per reference, grouped on
/// the referenced ticket so its activity feed and the notification deriver
/// see it. Self-references and ids that are not tickets of the source's
/// workspace are dropped silently: a reference is a reading aid, not a
/// write the author needs to hear about failing.
///
/// The event carries ids only. The activity endpoint returns event data to
/// anyone who can read the referenced ticket, and the source's title is
/// not theirs to see; the reader's own pool resolves it.
fn record_ticket_references(
    conn: &mut DbConnection,
    comment: &Comment,
    source: &Ticket,
) -> QueryResult<()> {
    use crate::services::notifications::mentions::parse_ticket_references;

    let wanted: Vec<i32> = parse_ticket_references(&comment.content)
        .into_iter()
        .filter(|id| *id != source.id)
        .collect();
    if wanted.is_empty() {
        return Ok(());
    }
    let referenced: Vec<Ticket> = tickets::table
        .filter(tickets::id.eq_any(&wanted))
        .filter(tickets::workspace_id.eq(source.workspace_id))
        .load(conn)?;
    let rows: Vec<NewCommentTicketReference> = referenced
        .iter()
        .map(|t| NewCommentTicketReference {
            comment_id: comment.id,
            referenced_ticket_id: t.id,
        })
        .collect();
    diesel::insert_into(comment_ticket_references::table)
        .values(&rows)
        .on_conflict_do_nothing()
        .execute(conn)?;
    for target in referenced {
        let groups = groups::for_ticket(conn, &target)?;
        emit::record(
            conn,
            SyncEmit {
                aggregate: SyncAggregate::TicketReference,
                aggregate_id: format!("{}:{}", target.id, comment.id),
                op: SyncOp::Insert,
                event_type: "ticket_reference.added",
                data: json!({
                    "ticket_id": target.id,
                    "comment_id": comment.id,
                    "source_ticket_id": source.id,
                    "is_internal": comment.is_internal,
                    "referenced_assignee_uuid": target.assignee_uuid,
                }),
                groups,
                causation_id: None,
            },
        )?;
    }
    Ok(())
}

// Attachment operations
pub fn get_attachments_by_comment_id(
    conn: &mut DbConnection,
    comment_id: i32,
) -> QueryResult<Vec<Attachment>> {
    attachments::table
        .filter(attachments::comment_id.eq(comment_id))
        .load(conn)
}

/// Batched `get_attachments_by_comment_id`: one query returning a
/// `comment_id -> attachments` map for a whole thread.
pub fn get_attachments_for_comments(
    conn: &mut DbConnection,
    comment_ids: &[i32],
) -> QueryResult<std::collections::HashMap<i32, Vec<Attachment>>> {
    let rows: Vec<Attachment> = attachments::table
        .filter(attachments::comment_id.eq_any(comment_ids))
        .load(conn)?;
    let mut map: std::collections::HashMap<i32, Vec<Attachment>> = std::collections::HashMap::new();
    for attachment in rows {
        if let Some(comment_id) = attachment.comment_id {
            map.entry(comment_id).or_default().push(attachment);
        }
    }
    Ok(map)
}

pub fn create_attachment(
    conn: &mut DbConnection,
    new_attachment: NewAttachment,
) -> QueryResult<Attachment> {
    conn.transaction(|conn| {
        let attachment: Attachment = diesel::insert_into(attachments::table)
            .values(&new_attachment)
            .get_result(conn)?;
        let event = attachment_event(conn, &attachment, SyncOp::Insert, "attachment.created")?;
        emit::record(conn, event)?;
        Ok(attachment)
    })
}

/// The sync event for a write to `attachment`, as the row stands (for a
/// delete, as it stood). Every attachment event is built here, so every write
/// reaches the same audience; `attachment_emit_lint` holds it to that.
fn attachment_event(
    conn: &mut DbConnection,
    attachment: &Attachment,
    op: SyncOp,
    event_type: &'static str,
) -> QueryResult<SyncEmit<'static>> {
    let data = match op {
        SyncOp::Delete => json!({ "id": attachment.id }),
        _ => attachment_sync_data(attachment),
    };
    Ok(SyncEmit {
        aggregate: SyncAggregate::Attachment,
        aggregate_id: attachment.id.to_string(),
        op,
        event_type,
        data,
        groups: attachment_groups(conn, attachment)?,
        causation_id: None,
    })
}

/// Who receives an attachment's sync events. On a comment, the comment's
/// ticket audience, so it fans out with its sibling comment events (the sync
/// visibility layer then keeps an internal note's files from requesters). A
/// draft upload not yet on a comment is private to its uploader, and a guest's
/// draft (no uploader) reaches no one: the claim that puts it on a comment
/// sends the whole row to the ticket's audience. The uploader's `user:` group
/// is how the read paths know a draft is the viewer's own.
fn attachment_groups(conn: &mut DbConnection, attachment: &Attachment) -> QueryResult<Vec<String>> {
    match (attachment.comment_id, attachment.uploaded_by) {
        (Some(cid), _) => {
            let tid: i32 = comments::table
                .find(cid)
                .select(comments::ticket_id)
                .first(conn)?;
            let parent: Ticket = tickets::table.find(tid).first(conn)?;
            groups::for_ticket(conn, &parent)
        }
        (None, Some(uploader)) => Ok(groups::private_to_user(uploader)),
        (None, None) => Ok(groups::nobody()),
    }
}

/// The row an attachment's sync events carry.
fn attachment_sync_data(attachment: &Attachment) -> serde_json::Value {
    json!({
        "id": attachment.id,
        "comment_id": attachment.comment_id,
        "name": attachment.name,
        "mime_type": attachment.mime_type,
        "file_size": attachment.file_size,
        // url is needed to render/download the attachment from the pool
        // (Phase 2). thumbnail_url stays derived client-side by convention.
        "url": attachment.url,
    })
}

/// The `(url, name)` of each of the attachments `ids` that is a draft (not yet
/// attached to a comment) `user` uploaded. Drafts are private to their
/// uploader, so an empty list means `user` may not load any of them.
pub fn own_draft_uploads(
    conn: &mut DbConnection,
    ids: &[i32],
    user: uuid::Uuid,
) -> QueryResult<Vec<(String, String)>> {
    attachments::table
        .filter(attachments::id.eq_any(ids))
        .filter(attachments::uploaded_by.eq(user))
        .filter(attachments::comment_id.is_null())
        .select((attachments::url, attachments::name))
        .load(conn)
}

/// How long an upload by a signed-in user stays claimable by a staff reply.
/// After it (and [`UNATTACHED_SWEEP_MARGIN_HOURS`]), the daily sweep deletes
/// the upload if nothing claimed it.
pub const UPLOAD_CLAIM_HOURS: i64 = 24;

/// How long past the claim window the sweep waits, so a claim that passed its
/// age check just before the window closed finishes before its file goes.
pub const UNATTACHED_SWEEP_MARGIN_HOURS: i64 = 1;

/// `(workspace_id, attachment_id, url)` of uploads a signed-in user staged
/// (staff or portal) that no comment claimed, created before `cutoff`. Only
/// rows still pointing into `temp/`, where every staged upload lands, so the
/// sweep never deletes a file anywhere else. Guest uploads (no uploader) are
/// `guest_residue`'s. Run cross-workspace (under the bypass context).
pub fn unattached_uploads(
    conn: &mut DbConnection,
    cutoff: chrono::NaiveDateTime,
    limit: i64,
) -> QueryResult<Vec<(i32, i32, String)>> {
    attachments::table
        .filter(attachments::comment_id.is_null())
        .filter(attachments::uploaded_by.is_not_null())
        .filter(attachments::created_at.lt(cutoff))
        .filter(attachments::url.like("/uploads/temp/%"))
        .order(attachments::id)
        .limit(limit)
        .select((attachments::workspace_id, attachments::id, attachments::url))
        .load(conn)
}

/// Delete `attachment_id` if it is still an upload no comment claimed, created
/// before `cutoff`. The row is checked again under a lock, so one a claim
/// reached after the scan is left alone. Returns how many rows went.
pub fn delete_unattached_upload(
    conn: &mut DbConnection,
    attachment_id: i32,
    cutoff: chrono::NaiveDateTime,
) -> QueryResult<usize> {
    conn.transaction(|conn| {
        let Some(attachment) = attachments::table
            .find(attachment_id)
            .filter(attachments::comment_id.is_null())
            .filter(attachments::uploaded_by.is_not_null())
            .filter(attachments::created_at.lt(cutoff))
            .for_update()
            .first::<Attachment>(conn)
            .optional()?
        else {
            return Ok(0);
        };
        let result = diesel::delete(attachments::table.find(attachment.id)).execute(conn)?;
        if result > 0 {
            let event = attachment_event(conn, &attachment, SyncOp::Delete, "attachment.deleted")?;
            emit::record(conn, event)?;
        }
        Ok(result)
    })
}

/// Temp uploads `owner` made that are still unattached and newer than
/// `since`: the ones a signed-in requester may attach to their comment.
pub fn claimable_uploads(
    conn: &mut DbConnection,
    ids: &[i32],
    owner: uuid::Uuid,
    since: chrono::NaiveDateTime,
) -> QueryResult<Vec<Attachment>> {
    attachments::table
        .filter(attachments::id.eq_any(ids))
        .filter(attachments::uploaded_by.eq(owner))
        .filter(attachments::comment_id.is_null())
        .filter(attachments::created_at.ge(since))
        .load(conn)
}

/// Reparent a temp attachment onto a comment: point it at its
/// permanent URL and set `comment_id` / `uploaded_by`. Used when a reply,
/// a portal request or a guest submission claims its uploads after the
/// comment row lands. Emits `attachment.attached`, which links the file to
/// its comment in every client and reports it added to webhooks; the
/// upload's own `attachment.created` predates the comment.
pub fn reparent_attachment(
    conn: &mut DbConnection,
    attachment_id: i32,
    url: &str,
    comment_id: i32,
    uploaded_by: uuid::Uuid,
) -> QueryResult<usize> {
    conn.transaction(|conn| {
        let attachment: Attachment = diesel::update(attachments::table.find(attachment_id))
            .set((
                attachments::url.eq(url),
                attachments::comment_id.eq(Some(comment_id)),
                attachments::uploaded_by.eq(Some(uploaded_by)),
            ))
            .get_result(conn)?;
        let event = attachment_event(conn, &attachment, SyncOp::Update, "attachment.attached")?;
        emit::record(conn, event)?;
        Ok(1)
    })
}

/// Move every reply on the `sources` tickets to `destination`, as a merge
/// does, and tell every client. Each reply's row now names the destination
/// (`comment.moved`, the row as the bootstrap sends it, so a client that never
/// had it gets it whole), and each of its files reaches the destination's
/// audience (`attachment.moved`), who may never have seen the source. A
/// removed reply moves too but stays out of the pool, its files with it.
/// Returns how many replies moved.
pub fn move_comments_to_ticket(
    conn: &mut DbConnection,
    sources: &[i32],
    destination: &Ticket,
) -> QueryResult<usize> {
    conn.transaction(|conn| {
        // A moved reply drops the composer's id: the destination may hold a
        // reply with the same id from the same author, and a resend is only
        // ever matched on the ticket it was sent to.
        let moved: Vec<Comment> =
            diesel::update(comments::table.filter(comments::ticket_id.eq_any(sources)))
                .set((
                    comments::ticket_id.eq(destination.id),
                    comments::client_id.eq(None::<uuid::Uuid>),
                ))
                .get_results(conn)?;
        let destination_groups = groups::for_ticket(conn, destination)?;
        let live: Vec<&Comment> = moved.iter().filter(|c| c.deleted_at.is_none()).collect();
        for comment in &live {
            emit::record(
                conn,
                SyncEmit {
                    aggregate: SyncAggregate::Comment,
                    aggregate_id: comment.id.to_string(),
                    op: SyncOp::Update,
                    event_type: "comment.moved",
                    // `is_internal` keeps an internal note from requesters.
                    data: json!({
                        "id": comment.id,
                        "ticket_id": comment.ticket_id,
                        "user_uuid": comment.user_uuid,
                        "content": comment.content,
                        "new_content": comment.new_content,
                        "quoted_content": comment.quoted_content,
                        "is_internal": comment.is_internal,
                        "content_format": comment.content_format,
                        "render_kind": comment.render_kind,
                        "created_at": comment.created_at,
                    }),
                    groups: destination_groups.clone(),
                    causation_id: None,
                },
            )?;
        }
        // The file stays where it is stored; only who hears of it changes.
        // Moving a file isn't adding one, so this raises no AttachmentAdded.
        let live_ids: Vec<i32> = live.iter().map(|c| c.id).collect();
        let files: Vec<Attachment> = attachments::table
            .filter(attachments::comment_id.eq_any(&live_ids))
            .order(attachments::id.asc())
            .load(conn)?;
        for file in &files {
            let event = attachment_event(conn, file, SyncOp::Update, "attachment.moved")?;
            emit::record(conn, event)?;
        }
        Ok(moved.len())
    })
}

/// The reply `author` already saved on `ticket_id` with the composer's
/// `client_id`, if they did: what a resend of that reply gets back.
pub fn find_by_client_id(
    conn: &mut DbConnection,
    ticket_id: i32,
    author: uuid::Uuid,
    client_id: uuid::Uuid,
) -> QueryResult<Option<Comment>> {
    comments::table
        .filter(comments::ticket_id.eq(ticket_id))
        .filter(comments::user_uuid.eq(author))
        .filter(comments::client_id.eq(client_id))
        .first(conn)
        .optional()
}

pub fn get_comment_by_id(conn: &mut DbConnection, comment_id: i32) -> QueryResult<Comment> {
    comments::table.find(comment_id).first(conn)
}

pub fn get_comments_with_attachments_by_ticket_id(
    conn: &mut DbConnection,
    ticket_id: i32,
    audience: crate::repository::ticket_visibility::CommentAudience,
) -> QueryResult<Vec<CommentWithAttachments>> {
    let comments = get_comments_by_ticket_id(conn, ticket_id, audience)?;

    // Batch-fetch `from_address` for every comment up front so the
    // assembly loop stays O(n) rather than issuing a per-comment
    // query. The lookup spans the linked `channel_messages` table —
    // the authoritative location for a sender's external address.
    // Comments authored through the helpdesk UI have no row there
    // and just see `None`.
    let comment_ids: Vec<i32> = comments.iter().map(|c| c.id).collect();
    let mut from_addresses =
        crate::repository::channels::from_addresses_for_comments(conn, &comment_ids)
            .unwrap_or_default();

    // Batch the remaining per-comment lookups the same way: attachments by
    // comment id, and comment authors by their (distinct) uuids.
    let mut attachments_by_comment = get_attachments_for_comments(conn, &comment_ids)?;
    let author_uuids: Vec<uuid::Uuid> = comments.iter().map(|c| c.user_uuid).collect();
    let authors =
        crate::repository::users::get_user_map_by_uuids_with_persona(&author_uuids, conn)?;

    Ok(comments
        .into_iter()
        .map(|comment| {
            let attachments = attachments_by_comment
                .remove(&comment.id)
                .unwrap_or_default();
            let user = authors
                .get(&comment.user_uuid)
                .map(UserInfoWithAvatar::from);
            let from_address = from_addresses.remove(&comment.id);
            let has_raw_source = comment.raw_source_uri.is_some();
            CommentWithAttachments {
                comment,
                attachments,
                user,
                from_address,
                has_raw_source,
            }
        })
        .collect())
}

pub fn delete_comment(
    conn: &mut DbConnection,
    comment_id: i32,
    observer: Option<&dyn CommentDeletedObserver>,
) -> QueryResult<usize> {
    let count = conn.transaction::<usize, diesel::result::Error, _>(|conn| {
        // Capture the parent ticket BEFORE deletion so the emit
        // resolves to the right sync groups (the comment row goes
        // away mid-transaction; we need its ticket_id first).
        let parent_ticket_id: Option<i32> = comments::table
            .find(comment_id)
            .select(comments::ticket_id)
            .first(conn)
            .optional()?;

        // Its files go first, each with its own delete event while the
        // comment, and so their audience, still resolves.
        let files: Vec<Attachment> = attachments::table
            .filter(attachments::comment_id.eq(comment_id))
            .load(conn)?;
        diesel::delete(attachments::table.filter(attachments::comment_id.eq(comment_id)))
            .execute(conn)?;
        for file in &files {
            let event = attachment_event(conn, file, SyncOp::Delete, "attachment.deleted")?;
            emit::record(conn, event)?;
        }

        // Then delete the comment itself
        let count = diesel::delete(comments::table.find(comment_id)).execute(conn)?;
        if count > 0 {
            if let Some(tid) = parent_ticket_id {
                let parent: Ticket = tickets::table.find(tid).first(conn)?;
                let groups = groups::for_ticket(conn, &parent)?;
                emit::record(
                    conn,
                    SyncEmit {
                        aggregate: SyncAggregate::Comment,
                        aggregate_id: comment_id.to_string(),
                        op: SyncOp::Delete,
                        event_type: "comment.deleted",
                        data: json!({ "id": comment_id, "ticket_id": tid }),
                        groups,
                        causation_id: None,
                    },
                )?;
            }
        }
        Ok(count)
    })?;
    if count > 0 {
        if let Some(observer) = observer {
            observer.comment_deleted(comment_id);
        }
    }
    Ok(count)
}

/// Delete every comment `user_uuid`, an account being purged, wrote, in every
/// workspace, each through [`delete_comment`] pinned to its own workspace: its
/// files and the reply go with their `attachment.deleted` and
/// `comment.deleted` events in that workspace. Called by
/// [`purge_user`](crate::repository::users::purge_user) on a bypass
/// connection, which sees every workspace's comments. Puts the caller's pin
/// back. Returns the number of comments deleted.
pub fn delete_all_by_purged_author(
    conn: &mut DbConnection,
    user_uuid: &uuid::Uuid,
) -> QueryResult<usize> {
    let written: Vec<(i32, i32)> = comments::table
        .filter(comments::user_uuid.eq(user_uuid))
        .select((comments::workspace_id, comments::id))
        .order((comments::workspace_id.asc(), comments::id.asc()))
        .load(conn)?;
    let mut by_workspace: std::collections::BTreeMap<i32, Vec<i32>> =
        std::collections::BTreeMap::new();
    for (workspace_id, comment_id) in written {
        by_workspace
            .entry(workspace_id)
            .or_default()
            .push(comment_id);
    }
    let mut deleted = 0;
    for (workspace_id, ids) in by_workspace {
        crate::sync::session::with_workspace_pinned(conn, workspace_id, |conn| {
            for comment_id in ids {
                deleted += delete_comment(conn, comment_id, None)?;
            }
            Ok::<_, diesel::result::Error>(())
        })?;
    }
    Ok(deleted)
}

/// The first of the workspaces `caller` is an active member of that holds an
/// attachment stored at any of `urls`, with those attachments' ids. The file
/// routes derive the workspace from the resource, since a direct
/// browser load carries no selection header. A URL is not unique across
/// workspaces (a workspace cloned within the same database keeps its files'
/// URLs), so only the caller's own workspaces are searched. Call it elevated
/// (BYPASSRLS): it reveals only workspaces and row ids, and the caller gates
/// on membership and visibility under that workspace's pin.
pub fn attachment_locations(
    conn: &mut DbConnection,
    urls: &[String],
    caller: uuid::Uuid,
) -> QueryResult<Option<(i32, Vec<i32>)>> {
    use crate::schema::workspace_members;
    let found: Vec<(i32, i32)> = attachments::table
        .inner_join(
            workspace_members::table.on(workspace_members::workspace_id
                .eq(attachments::workspace_id)
                .and(workspace_members::user_uuid.eq(caller))
                .and(workspace_members::removed_at.is_null())),
        )
        .filter(attachments::url.eq_any(urls))
        .select((attachments::workspace_id, attachments::id))
        .order((attachments::workspace_id, attachments::id))
        .load(conn)?;
    let Some(&(workspace_id, _)) = found.first() else {
        return Ok(None);
    };
    let ids = found
        .into_iter()
        .filter(|(ws, _)| *ws == workspace_id)
        .map(|(_, id)| id)
        .collect();
    Ok(Some((workspace_id, ids)))
}

/// The workspace that owns a comment. Run elevated, like
/// [`attachment_locations`].
pub fn comment_workspace_id(conn: &mut DbConnection, comment_id: i32) -> QueryResult<Option<i32>> {
    comments::table
        .filter(comments::id.eq(comment_id))
        .select(comments::workspace_id)
        .first::<i32>(conn)
        .optional()
}

pub fn get_attachment_by_id(
    conn: &mut DbConnection,
    attachment_id: i32,
) -> QueryResult<Attachment> {
    attachments::table.find(attachment_id).first(conn)
}

pub fn delete_attachment(conn: &mut DbConnection, attachment_id: i32) -> QueryResult<usize> {
    conn.transaction(|conn| {
        // The row decides who hears of the delete (its reply's ticket, or a
        // draft's uploader), so read it before it goes.
        let Some(attachment) = attachments::table
            .find(attachment_id)
            .first::<Attachment>(conn)
            .optional()?
        else {
            return Ok(0);
        };
        let result = diesel::delete(attachments::table.find(attachment_id)).execute(conn)?;
        if result > 0 {
            let event = attachment_event(conn, &attachment, SyncOp::Delete, "attachment.deleted")?;
            emit::record(conn, event)?;
        }
        Ok(result)
    })
}

// sync-audit-only: raw_source_uri is off the comment payload; the "original message" link reads it per request
/// The stored originals of the messages `person` sent, which their comments
/// let go of: the caller deletes the files once it commits.
pub fn take_originals_of(
    conn: &mut DbConnection,
    person: uuid::Uuid,
) -> QueryResult<Vec<crate::repository::person_copies::RawMail>> {
    use diesel::sql_types::Uuid as SqlUuid;
    diesel::sql_query(
        "UPDATE comments c SET raw_source_uri = NULL \
         FROM (SELECT id, raw_source_uri FROM comments \
               WHERE user_uuid = $1 AND raw_source_uri IS NOT NULL FOR UPDATE) old \
         WHERE c.id = old.id \
         RETURNING c.workspace_id, old.raw_source_uri AS path",
    )
    .bind::<SqlUuid, _>(person)
    .load(conn)
}

// sync-audit-only: raw_source_uri is off the comment payload; the "original message" link reads it per request
/// Record that the originals of comments `ids` are gone from storage.
pub fn forget_originals(conn: &mut DbConnection, ids: &[i32]) -> QueryResult<usize> {
    use diesel::sql_types::{Array, Integer};
    if ids.is_empty() {
        return Ok(0);
    }
    diesel::sql_query("UPDATE comments SET raw_source_uri = NULL WHERE id = ANY($1)")
        .bind::<Array<Integer>, _>(ids)
        .execute(conn)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::{setup_test_connection, TestFixtures};

    #[test]
    fn a_second_reply_with_the_same_client_id_is_refused() {
        let mut conn = setup_test_connection();
        let author = TestFixtures::create_user(&mut conn, "client_id_author", "user");
        let ticket = TestFixtures::create_ticket(&mut conn, "Ticket", Some(author.uuid), None);
        let send = |conn: &mut DbConnection| {
            create_comment(
                conn,
                NewComment {
                    content: "<p>once</p>".into(),
                    ticket_id: ticket.id,
                    user_uuid: author.uuid,
                    client_id: Some(uuid::Uuid::nil()),
                    ..Default::default()
                },
                None,
            )
        };
        let first = send(&mut conn).unwrap();
        let again = conn.transaction(|c| send(c).map(|_| ()));
        assert!(
            matches!(
                again,
                Err(diesel::result::Error::DatabaseError(
                    diesel::result::DatabaseErrorKind::UniqueViolation,
                    _
                ))
            ),
            "{again:?}"
        );
        assert_eq!(
            find_by_client_id(&mut conn, ticket.id, author.uuid, uuid::Uuid::nil())
                .unwrap()
                .map(|c| c.id),
            Some(first.id)
        );
    }

    fn reply(conn: &mut DbConnection, ticket_id: i32, author: uuid::Uuid) {
        create_comment(
            conn,
            NewComment {
                content: "Still broken".into(),
                ticket_id,
                user_uuid: author,
                ..Default::default()
            },
            None,
        )
        .unwrap();
    }

    fn state_of(conn: &mut DbConnection, ticket_id: i32) -> (i32, bool) {
        let t: Ticket = tickets::table.find(ticket_id).first(conn).unwrap();
        (t.workflow_state_id, t.closed_at.is_some())
    }

    #[test]
    fn a_requester_reply_reopens_their_done_request() {
        use crate::models::WorkflowStateCategory as Cat;
        use crate::repository::workflow_states;
        let mut conn = setup_test_connection();
        let requester = TestFixtures::create_user(&mut conn, "reopen_requester", "user");
        let agent = TestFixtures::create_user(&mut conn, "reopen_agent", "technician");
        let bystander = TestFixtures::create_user(&mut conn, "reopen_bystander", "user");
        let done = workflow_states::first_in_category(&mut conn, Cat::Done).unwrap();
        let open = workflow_states::default_state(&mut conn).unwrap();
        let ticket = TestFixtures::create_ticket(&mut conn, "Printer", Some(requester.uuid), None);
        let close = |conn: &mut DbConnection| {
            crate::repository::tickets::update_ticket_partial(
                conn,
                ticket.id,
                crate::models::TicketUpdate {
                    // The database stamps closed_at: the host clock can run
                    // behind it, and tickets_dates_valid would refuse that.
                    workflow_state_id: Some(done.id),
                    ..Default::default()
                },
                None,
            )
            .unwrap();
        };

        close(&mut conn);
        reply(&mut conn, ticket.id, agent.uuid);
        assert_eq!(
            state_of(&mut conn, ticket.id),
            (done.id, true),
            "staff reply"
        );
        reply(&mut conn, ticket.id, bystander.uuid);
        assert_eq!(
            state_of(&mut conn, ticket.id),
            (done.id, true),
            "not the requester"
        );

        reply(&mut conn, ticket.id, requester.uuid);
        assert_eq!(
            state_of(&mut conn, ticket.id),
            (open.id, false),
            "requester reply"
        );
        let actor: Option<uuid::Uuid> = crate::schema::sync_actions::table
            .filter(crate::schema::sync_actions::event_type.eq("ticket.workflow_state_changed"))
            .filter(crate::schema::sync_actions::aggregate_id.eq(ticket.id.to_string()))
            .order(crate::schema::sync_actions::sync_id.desc())
            .select(crate::schema::sync_actions::actor_uuid)
            .first(&mut conn)
            .unwrap();
        assert_eq!(actor, Some(requester.uuid), "the reopen is the requester's");
    }

    /// The ticket events a reply wrote, oldest first: `(event_type, data)`.
    fn ticket_events_since(
        conn: &mut DbConnection,
        ticket_id: i32,
        since: i64,
    ) -> Vec<(String, serde_json::Value)> {
        use crate::schema::sync_actions;
        sync_actions::table
            .filter(sync_actions::aggregate.eq(crate::models::SyncAggregate::Ticket))
            .filter(sync_actions::aggregate_id.eq(ticket_id.to_string()))
            .filter(sync_actions::sync_id.gt(since))
            .order(sync_actions::sync_id.asc())
            .select((sync_actions::event_type, sync_actions::data))
            .load(conn)
            .unwrap()
    }

    fn last_sync_id(conn: &mut DbConnection) -> i64 {
        use crate::schema::sync_actions;
        sync_actions::table
            .select(diesel::dsl::max(sync_actions::sync_id))
            .first::<Option<i64>>(conn)
            .unwrap()
            .unwrap_or(0)
    }

    /// A reply moves its ticket's last activity with one ticket event that
    /// carries it, so lists sorted by it move the ticket on every client. A
    /// reply that reopens the ticket sends that one event as the reopen.
    #[test]
    fn a_reply_moves_the_last_activity_with_one_ticket_event() {
        use crate::models::WorkflowStateCategory as Cat;
        use crate::repository::workflow_states;
        let mut conn = setup_test_connection();
        let requester = TestFixtures::create_user(&mut conn, "lastact_requester", "user");
        let ticket = TestFixtures::create_ticket(&mut conn, "VPN", Some(requester.uuid), None);

        let since = last_sync_id(&mut conn);
        reply(&mut conn, ticket.id, requester.uuid);
        let after = crate::repository::tickets::get_ticket_by_id(&mut conn, ticket.id).unwrap();
        let events = ticket_events_since(&mut conn, ticket.id, since);
        assert_eq!(events.len(), 1, "{events:?}");
        let (event_type, data) = &events[0];
        assert_eq!(event_type, crate::repository::tickets::LAST_ACTIVITY_MOVED);
        assert_eq!(data["id"], json!(ticket.id));
        assert_eq!(data["last_activity_at"], json!(after.updated_at));
        assert_eq!(data["updated_at"], json!(after.updated_at));

        // Done, then the requester replies: the reopen carries it.
        let done = workflow_states::first_in_category(&mut conn, Cat::Done).unwrap();
        crate::repository::tickets::update_ticket_partial(
            &mut conn,
            ticket.id,
            crate::models::TicketUpdate {
                workflow_state_id: Some(done.id),
                ..Default::default()
            },
            None,
        )
        .unwrap();
        let since = last_sync_id(&mut conn);
        reply(&mut conn, ticket.id, requester.uuid);
        let after = crate::repository::tickets::get_ticket_by_id(&mut conn, ticket.id).unwrap();
        let events = ticket_events_since(&mut conn, ticket.id, since);
        let types: Vec<&str> = events.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(types, vec!["ticket.workflow_state_changed"]);
        assert_eq!(events[0].1["last_activity_at"], json!(after.updated_at));
    }

    /// A requester's reply to a request merged away doesn't reopen it, even
    /// one left done by an older merge; the reply itself is saved.
    #[test]
    fn a_requester_reply_to_a_merged_request_doesnt_reopen_it() {
        use crate::models::WorkflowStateCategory as Cat;
        let mut conn = setup_test_connection();
        let requester = TestFixtures::create_user(&mut conn, "merged_reply_requester", "user");
        let done =
            crate::repository::workflow_states::first_in_category(&mut conn, Cat::Done).unwrap();
        let destination =
            TestFixtures::create_ticket(&mut conn, "Printer", Some(requester.uuid), None);
        let ticket =
            TestFixtures::create_ticket(&mut conn, "Printer again", Some(requester.uuid), None);
        diesel::update(tickets::table.find(ticket.id))
            .set(tickets::workflow_state_id.eq(done.id))
            .execute(&mut conn)
            .unwrap();
        TestFixtures::mark_merged(&mut conn, &ticket, &destination, requester.uuid);

        let saved = create_comment(
            &mut conn,
            NewComment {
                content: "Still broken".into(),
                ticket_id: ticket.id,
                user_uuid: requester.uuid,
                ..Default::default()
            },
            None,
        );
        assert!(saved.is_ok(), "the reply is saved: {saved:?}");
        assert_eq!(state_of(&mut conn, ticket.id).0, done.id, "still done");
    }

    #[test]
    fn create_and_retrieve_comment() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "commenter", "user");
        let ticket = TestFixtures::create_ticket(&mut conn, "Ticket", Some(user.uuid), None);

        let comment = TestFixtures::create_comment(&mut conn, ticket.id, user.uuid, "Hello world");
        assert_eq!(comment.content, "Hello world");
        assert_eq!(comment.ticket_id, ticket.id);

        let comments = get_comments_by_ticket_id(
            &mut conn,
            ticket.id,
            crate::repository::ticket_visibility::CommentAudience::system(),
        )
        .unwrap();
        assert_eq!(comments.len(), 1);
        assert_eq!(comments[0].id, comment.id);
    }

    /// A `ticket_link` in a new comment becomes a reference row and one
    /// `ticket_reference.added` on the referenced ticket, carrying ids and
    /// the referenced ticket's assignee but no title; self-references and
    /// unknown ids are dropped, and the outbox trigger enqueues the event.
    #[test]
    fn ticket_links_become_references_on_the_referenced_ticket() {
        use crate::schema::{comment_ticket_references, notification_outbox, sync_actions};

        let mut conn = setup_test_connection();
        let author = TestFixtures::create_user(&mut conn, "ref_author", "user");
        let owner = TestFixtures::create_user(&mut conn, "ref_owner", "user");
        let source = TestFixtures::create_ticket(&mut conn, "Source", Some(author.uuid), None);
        let target = TestFixtures::create_ticket(&mut conn, "Target", Some(author.uuid), None);
        diesel::update(tickets::table.find(target.id))
            .set(tickets::assignee_uuid.eq(owner.uuid))
            .execute(&mut conn)
            .expect("assign target");

        let link = |id: i32| {
            format!(
                r#"<span data-ticket-link="true" data-ticket-id="{id}" data-href="/tickets/{id}"></span>"#
            )
        };
        let content = format!(
            "<p>See {} and {} (self) and {} (missing)</p>",
            link(target.id),
            link(source.id),
            link(i32::MAX)
        );
        let comment = create_comment(
            &mut conn,
            NewComment {
                content,
                ticket_id: source.id,
                user_uuid: author.uuid,
                is_internal: true,
                ..Default::default()
            },
            None,
        )
        .expect("create comment");

        let refs: Vec<i32> = comment_ticket_references::table
            .filter(comment_ticket_references::comment_id.eq(comment.id))
            .select(comment_ticket_references::referenced_ticket_id)
            .load(&mut conn)
            .expect("reference rows");
        assert_eq!(refs, vec![target.id], "only the real, non-self target");

        let (sync_id, aggregate_id, data, groups): (
            i64,
            String,
            serde_json::Value,
            Vec<Option<String>>,
        ) = sync_actions::table
            .filter(sync_actions::event_type.eq("ticket_reference.added"))
            .order(sync_actions::sync_id.desc())
            .select((
                sync_actions::sync_id,
                sync_actions::aggregate_id,
                sync_actions::data,
                sync_actions::groups,
            ))
            .first(&mut conn)
            .expect("one reference event");
        assert_eq!(aggregate_id, format!("{}:{}", target.id, comment.id));
        assert_eq!(
            data,
            json!({
                "ticket_id": target.id,
                "comment_id": comment.id,
                "source_ticket_id": source.id,
                "is_internal": true,
                "referenced_assignee_uuid": owner.uuid,
            }),
            "ids and the recipient only, never a title"
        );
        assert!(
            groups.contains(&Some(format!("ticket:{}", target.id))),
            "grouped on the referenced ticket: {groups:?}"
        );
        assert!(
            !groups.contains(&Some(format!("ticket:{}", source.id))),
            "not on the source ticket's timeline: {groups:?}"
        );
        let enqueued: i64 = notification_outbox::table
            .filter(notification_outbox::sync_id.eq(sync_id))
            .count()
            .get_result(&mut conn)
            .expect("outbox count");
        assert_eq!(enqueued, 1, "the outbox trigger picks it up");
    }

    /// Internal notes must not reach a requester through the REST readers.
    ///
    /// Ticket-level access is coarse: a requester can legitimately see their own
    /// ticket. Before `CommentAudience` these readers returned every comment on
    /// it, so the agent's internal notes went out in the same payload. The sync
    /// bootstrap, the sync delta, SSE and the portal all already drew this line;
    /// REST was the one path that did not.
    #[test]
    fn public_audience_never_sees_internal_notes() {
        use crate::repository::ticket_visibility::CommentAudience;

        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "aud_user", "user");
        let ticket = TestFixtures::create_ticket(&mut conn, "Audience", Some(user.uuid), None);

        TestFixtures::create_comment(&mut conn, ticket.id, user.uuid, "visible to the requester");
        let internal = diesel::insert_into(comments::table)
            .values(NewComment {
                content: "internal staff note".into(),
                ticket_id: ticket.id,
                user_uuid: user.uuid,
                is_internal: true,
                ..Default::default()
            })
            .get_result::<Comment>(&mut conn)
            .expect("insert internal comment");
        assert!(internal.is_internal, "fixture must be an internal note");

        let staff = get_comments_by_ticket_id(&mut conn, ticket.id, CommentAudience::All).unwrap();
        assert_eq!(staff.len(), 2, "staff see both comments");

        let requester =
            get_comments_by_ticket_id(&mut conn, ticket.id, CommentAudience::PublicOnly).unwrap();
        assert_eq!(requester.len(), 1, "the requester sees only the public one");
        assert!(
            requester.iter().all(|c| !c.is_internal),
            "no internal note may survive the public audience"
        );

        // The attachment-hydrating reader shares the same filter, so it cannot
        // drift from the plain one.
        let hydrated = get_comments_with_attachments_by_ticket_id(
            &mut conn,
            ticket.id,
            CommentAudience::PublicOnly,
        )
        .unwrap();
        assert_eq!(hydrated.len(), 1);
    }

    /// The `(content_format = html, render_kind = NULL)` pair routes
    /// to the frontend's legacy email-iframe quarantine; new rows must
    /// never produce it. The create choke point stamps `simple` when
    /// an html caller leaves the tier unset, preserves an explicit
    /// tier, and leaves non-html rows alone.
    #[test]
    fn html_comment_without_render_kind_is_stamped_simple() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "cmt_tier", "user");
        let ticket = TestFixtures::create_ticket(&mut conn, "Tier", Some(user.uuid), None);

        let base = |content_format: ContentFormat, render_kind: Option<&str>| NewComment {
            content: "hello".into(),
            ticket_id: ticket.id,
            user_uuid: user.uuid,
            content_format,
            render_kind: render_kind.map(String::from),
            ..Default::default()
        };

        let stamped = create_comment(&mut conn, base(ContentFormat::Html, None), None).unwrap();
        assert_eq!(stamped.render_kind.as_deref(), Some("simple"));

        let explicit =
            create_comment(&mut conn, base(ContentFormat::Html, Some("rich")), None).unwrap();
        assert_eq!(explicit.render_kind.as_deref(), Some("rich"));

        let plain = create_comment(&mut conn, base(ContentFormat::Plaintext, None), None).unwrap();
        assert_eq!(plain.render_kind, None);
    }

    #[test]
    fn with_attachments_batches_author_and_attachments() {
        let mut conn = setup_test_connection();
        let author = TestFixtures::create_user(&mut conn, "cmt_author", "user");
        let ticket = TestFixtures::create_ticket(&mut conn, "Ticket", Some(author.uuid), None);
        let comment = TestFixtures::create_comment(&mut conn, ticket.id, author.uuid, "hi");
        let att = TestFixtures::create_attachment(&mut conn, comment.id, "file.pdf");

        let result = get_comments_with_attachments_by_ticket_id(
            &mut conn,
            ticket.id,
            crate::repository::ticket_visibility::CommentAudience::system(),
        )
        .unwrap();
        let cwa = result
            .iter()
            .find(|c| c.comment.id == comment.id)
            .expect("comment present");
        let user = cwa.user.as_ref().expect("author enriched from batch");
        assert_eq!(user.uuid, author.uuid);
        assert_eq!(user.name, author.name);
        assert!(
            cwa.attachments.iter().any(|a| a.id == att.id),
            "attachment batched onto its comment"
        );
    }

    #[test]
    fn multiple_comments_all_returned() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "order", "user");
        let ticket = TestFixtures::create_ticket(&mut conn, "T", Some(user.uuid), None);

        let c1 = TestFixtures::create_comment(&mut conn, ticket.id, user.uuid, "First");
        let c2 = TestFixtures::create_comment(&mut conn, ticket.id, user.uuid, "Second");

        let comments = get_comments_by_ticket_id(
            &mut conn,
            ticket.id,
            crate::repository::ticket_visibility::CommentAudience::system(),
        )
        .unwrap();
        assert_eq!(comments.len(), 2);
        let ids: Vec<i32> = comments.iter().map(|c| c.id).collect();
        assert!(ids.contains(&c1.id));
        assert!(ids.contains(&c2.id));
    }

    #[test]
    fn public_comments_exclude_internal_and_deleted() {
        use diesel::prelude::*;

        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "visible", "user");
        let ticket = TestFixtures::create_ticket(&mut conn, "V", Some(user.uuid), None);

        // Public.
        let public =
            TestFixtures::create_comment(&mut conn, ticket.id, user.uuid, "requester can see this");

        // Internal: set the flag post-insert since the fixture hardcodes
        // is_internal=false.
        let internal =
            TestFixtures::create_comment(&mut conn, ticket.id, user.uuid, "tech-only note");
        diesel::update(comments::table.find(internal.id))
            .set(comments::is_internal.eq(true))
            .execute(&mut conn)
            .unwrap();

        // Soft-deleted.
        let deleted = TestFixtures::create_comment(&mut conn, ticket.id, user.uuid, "retracted");
        diesel::update(comments::table.find(deleted.id))
            .set(comments::deleted_at.eq(Some(chrono::Utc::now().naive_utc())))
            .execute(&mut conn)
            .unwrap();

        let visible = get_public_comments_by_ticket_id(&mut conn, ticket.id).unwrap();
        let ids: Vec<i32> = visible.iter().map(|c| c.id).collect();
        assert_eq!(ids, vec![public.id]);
    }

    #[test]
    fn create_comment_updates_ticket_timestamp() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "tsuser", "user");
        let ticket = TestFixtures::create_ticket(&mut conn, "TS", Some(user.uuid), None);
        let original_updated = ticket.updated_at;

        // Small delay to ensure timestamp differs
        std::thread::sleep(std::time::Duration::from_millis(10));

        let new_comment = NewComment {
            content: "bump".to_string(),
            ticket_id: ticket.id,
            user_uuid: user.uuid,
            ..Default::default()
        };
        create_comment(&mut conn, new_comment, None).unwrap();

        let updated_ticket =
            crate::repository::tickets::get_ticket_by_id(&mut conn, ticket.id).unwrap();
        assert!(updated_ticket.updated_at >= original_updated);
    }

    #[test]
    fn create_and_retrieve_attachment() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "attuser", "user");
        let ticket = TestFixtures::create_ticket(&mut conn, "T", Some(user.uuid), None);
        let comment = TestFixtures::create_comment(&mut conn, ticket.id, user.uuid, "With file");

        let att = TestFixtures::create_attachment(&mut conn, comment.id, "doc.pdf");
        assert_eq!(att.name, "doc.pdf");

        let atts = get_attachments_by_comment_id(&mut conn, comment.id).unwrap();
        assert_eq!(atts.len(), 1);
        assert_eq!(atts[0].id, att.id);
    }

    #[test]
    fn delete_comment_cascades_attachments() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "deluser", "user");
        let ticket = TestFixtures::create_ticket(&mut conn, "T", Some(user.uuid), None);
        let comment = TestFixtures::create_comment(&mut conn, ticket.id, user.uuid, "Bye");
        let att = TestFixtures::create_attachment(&mut conn, comment.id, "file.txt");

        delete_comment(&mut conn, comment.id, None).unwrap();

        assert!(get_comment_by_id(&mut conn, comment.id).is_err());
        assert!(get_attachment_by_id(&mut conn, att.id).is_err());
    }

    #[test]
    fn delete_single_attachment() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "delatt", "user");
        let ticket = TestFixtures::create_ticket(&mut conn, "T", Some(user.uuid), None);
        let comment = TestFixtures::create_comment(&mut conn, ticket.id, user.uuid, "Keep me");
        let att = TestFixtures::create_attachment(&mut conn, comment.id, "remove.pdf");

        delete_attachment(&mut conn, att.id).unwrap();

        assert!(get_attachment_by_id(&mut conn, att.id).is_err());
        // Comment should still exist
        assert!(get_comment_by_id(&mut conn, comment.id).is_ok());
    }
}
