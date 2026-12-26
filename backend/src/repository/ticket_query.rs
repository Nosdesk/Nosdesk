//! Ticket Query Builder
//!
//! Provides a fluent, type-safe API for building ticket queries with
//! automatic permission filtering.

use diesel::prelude::*;
use uuid::Uuid;

use crate::db::DbConnection;
use crate::extractors::AuthContext;
use crate::models::{
    Ticket, TicketListItem, TicketPriority, UserInfoWithAvatar, WorkflowStateCategory,
};
use crate::repository::places::ticket_places::{self, PlaceFilter, ResolvedPlaceFilter};
use crate::repository::places::PlaceReader;
use crate::schema::{ticket_watchers, tickets, workflow_states};

/// Parse comma-separated legacy status filter ("open" / "in-progress" /
/// "closed") into the workflow state categories that map to those buckets.
fn parse_status_filter(status_str: &str) -> Vec<WorkflowStateCategory> {
    let mut out = Vec::new();
    for raw in status_str.split(',') {
        match raw.trim().to_lowercase().as_str() {
            "open" => {
                out.push(WorkflowStateCategory::Triage);
                out.push(WorkflowStateCategory::Backlog);
            }
            "in-progress" => {
                out.push(WorkflowStateCategory::Active);
                out.push(WorkflowStateCategory::InReview);
            }
            "closed" => {
                out.push(WorkflowStateCategory::Done);
                out.push(WorkflowStateCategory::Cancelled);
            }
            _ => {}
        }
    }
    out
}

/// The priority a filter names; an unknown one filters on medium, as it always
/// has.
fn parse_priority(priority_str: &str) -> TicketPriority {
    TicketPriority::parse(priority_str).unwrap_or_default()
}

/// Priority by severity (`TicketPriority::rank`), for sorting. The database
/// enum's own order puts urgent below high, so it isn't sorted on directly.
fn priority_rank() -> diesel::expression::SqlLiteral<diesel::sql_types::Integer> {
    let arms: String = TicketPriority::ALL
        .iter()
        .map(|p| format!(" WHEN '{}' THEN {}", p.as_str(), p.rank()))
        .collect();
    diesel::dsl::sql::<diesel::sql_types::Integer>(&format!("CASE tickets.priority{arms} END"))
}

/// Builder for constructing ticket queries with fluent API
#[derive(Default)]
pub struct TicketQuery {
    // Visibility filters
    visible_to_user: Option<Uuid>,
    visible_to_groups: Vec<i32>,
    visible_category_ids: Option<Vec<i32>>,

    // Content filters
    search: Option<String>,
    status: Option<String>,
    priority: Option<String>,
    category_id: Option<i32>,
    assignee_uuid: Option<Uuid>,
    assignee_unassigned: bool,
    requester_uuid: Option<Uuid>,
    /// One client's jobs (`Some(Some(id))`), or those with no client
    /// (`Some(None)`). A ticket's client is on its row, so the list's own
    /// visibility already holds it to tickets the viewer sees.
    client: Option<Option<i32>>,
    /// Leave out requests held for approval, when the workspace holds them
    /// back, as the working queues do.
    hide_held: bool,
    /// Jobs at a site, a location (and inside it) or an address. Read
    /// through the places reader of whoever lists, so a requester, who sees
    /// no ticket's place, gets no ticket for any of them.
    place: PlaceFilter,
    /// Who reads the places: set by [`Self::visible_to`]; with no viewer the
    /// list is the system's.
    place_reader: Option<PlaceReader>,
    /// `place` with its location's subtree read. Populated by
    /// `resolve_place_filter`.
    resolved_place: Option<ResolvedPlaceFilter>,

    // Date filters
    created_after: Option<chrono::NaiveDateTime>,
    created_before: Option<chrono::NaiveDateTime>,
    modified_after: Option<chrono::NaiveDateTime>,
    modified_before: Option<chrono::NaiveDateTime>,
    closed_after: Option<chrono::NaiveDateTime>,
    closed_before: Option<chrono::NaiveDateTime>,

    // Pagination & sorting
    page: i64,
    page_size: i64,
    sort_field: Option<String>,
    sort_direction: Option<String>,

    // Resolved-at-query-time: workflow state ids whose category matches the
    // requested legacy status bucket(s). Populated by `resolve_visibility`.
    matching_workflow_state_ids: Vec<i32>,
}

impl TicketQuery {
    /// Create a new ticket query builder
    pub fn new() -> Self {
        Self {
            page: 1,
            page_size: 10,
            matching_workflow_state_ids: Vec::new(),
            ..Default::default()
        }
    }

    /// Apply visibility rules based on auth context
    ///
    /// For regular users: only shows tickets they requested or are assigned to
    /// For technicians/admins: shows all tickets (no filter applied)
    /// For group-based access: includes tickets visible to user's groups (future)
    pub fn visible_to(mut self, auth: &AuthContext) -> Self {
        if !auth.can_handle_tickets() {
            self.visible_to_user = Some(auth.user_uuid);
            self.visible_to_groups = auth.group_ids.clone();
        }
        self.place_reader = Some(PlaceReader::from_auth(auth));
        self
    }

    /// Only jobs at the place `filter` names: a site, a location and the
    /// ones inside it, or an address by its hash.
    pub fn place(mut self, filter: PlaceFilter) -> Self {
        self.place = filter;
        self
    }

    /// Search in title and ticket ID
    pub fn search(mut self, term: Option<String>) -> Self {
        self.search = term.filter(|s| !s.is_empty());
        self
    }

    /// Filter by status (comma-separated for multiple)
    pub fn status(mut self, status: Option<String>) -> Self {
        self.status = status.filter(|s| s != "all");
        self
    }

    /// Filter by client: an id, or `none` for tickets with no client.
    pub fn client(mut self, client: Option<String>) -> Self {
        self.client = match client.as_deref().map(str::trim) {
            None | Some("") | Some("all") => None,
            Some("none") => Some(None),
            // A value that isn't an id names no client, so finds nothing.
            Some(id) => Some(Some(id.parse().unwrap_or(-1))),
        };
        self
    }

    /// Filter by priority
    pub fn priority(mut self, priority: Option<String>) -> Self {
        self.priority = priority.filter(|p| p != "all");
        self
    }

    /// Filter by category
    pub fn category(mut self, category: Option<String>) -> Self {
        if let Some(cat) = category {
            if cat != "all" {
                self.category_id = cat.parse().ok();
            }
        }
        self
    }

    /// Filter by assignee UUID
    pub fn assignee(mut self, assignee: Option<String>) -> Self {
        if let Some(a) = assignee {
            if a == "unassigned" {
                self.assignee_unassigned = true;
            } else if a != "all" {
                self.assignee_uuid = Uuid::parse_str(&a).ok();
            }
        }
        self
    }

    /// Leave out requests waiting for approval in a workspace that holds
    /// them back, so a list matches the queue it leads to.
    pub fn hide_held(mut self, hide: bool) -> Self {
        self.hide_held = hide;
        self
    }

    /// Filter by requester UUID
    pub fn requester(mut self, requester: Option<String>) -> Self {
        if let Some(r) = requester {
            if r != "all" {
                self.requester_uuid = Uuid::parse_str(&r).ok();
            }
        }
        self
    }

    /// Filter by creation date range
    pub fn created_between(mut self, after: Option<String>, before: Option<String>) -> Self {
        if let Some(date_str) = after {
            if let Ok(date) = chrono::NaiveDate::parse_from_str(&date_str, "%Y-%m-%d") {
                self.created_after = date.and_hms_opt(0, 0, 0);
            }
        }
        if let Some(date_str) = before {
            if let Ok(date) = chrono::NaiveDate::parse_from_str(&date_str, "%Y-%m-%d") {
                self.created_before = date.and_hms_opt(23, 59, 59);
            }
        }
        self
    }

    /// Filter by creation date (exact day)
    pub fn created_on(mut self, date: Option<String>) -> Self {
        if let Some(date_str) = date {
            if let Ok(date) = chrono::NaiveDate::parse_from_str(&date_str, "%Y-%m-%d") {
                self.created_after = date.and_hms_opt(0, 0, 0);
                self.created_before = date.and_hms_opt(23, 59, 59);
            }
        }
        self
    }

    /// Filter by modification date range
    pub fn modified_between(mut self, after: Option<String>, before: Option<String>) -> Self {
        if let Some(date_str) = after {
            if let Ok(date) = chrono::NaiveDate::parse_from_str(&date_str, "%Y-%m-%d") {
                self.modified_after = date.and_hms_opt(0, 0, 0);
            }
        }
        if let Some(date_str) = before {
            if let Ok(date) = chrono::NaiveDate::parse_from_str(&date_str, "%Y-%m-%d") {
                self.modified_before = date.and_hms_opt(23, 59, 59);
            }
        }
        self
    }

    /// Filter by modification date (exact day)
    pub fn modified_on(mut self, date: Option<String>) -> Self {
        if let Some(date_str) = date {
            if let Ok(date) = chrono::NaiveDate::parse_from_str(&date_str, "%Y-%m-%d") {
                self.modified_after = date.and_hms_opt(0, 0, 0);
                self.modified_before = date.and_hms_opt(23, 59, 59);
            }
        }
        self
    }

    /// Filter by closed date range
    pub fn closed_between(mut self, after: Option<String>, before: Option<String>) -> Self {
        if let Some(date_str) = after {
            if let Ok(date) = chrono::NaiveDate::parse_from_str(&date_str, "%Y-%m-%d") {
                self.closed_after = date.and_hms_opt(0, 0, 0);
            }
        }
        if let Some(date_str) = before {
            if let Ok(date) = chrono::NaiveDate::parse_from_str(&date_str, "%Y-%m-%d") {
                self.closed_before = date.and_hms_opt(23, 59, 59);
            }
        }
        self
    }

    /// Filter by closed date (exact day)
    pub fn closed_on(mut self, date: Option<String>) -> Self {
        if let Some(date_str) = date {
            if let Ok(date) = chrono::NaiveDate::parse_from_str(&date_str, "%Y-%m-%d") {
                self.closed_after = date.and_hms_opt(0, 0, 0);
                self.closed_before = date.and_hms_opt(23, 59, 59);
            }
        }
        self
    }

    /// Set pagination
    pub fn paginate(mut self, page: i64, page_size: i64) -> Self {
        self.page = page.max(1);
        self.page_size = page_size.clamp(1, 100);
        self
    }

    /// Set sorting
    pub fn sort(mut self, field: Option<String>, direction: Option<String>) -> Self {
        self.sort_field = field;
        self.sort_direction = direction;
        self
    }

    /// Resolve workflow_state ids whose category matches the requested
    /// legacy status bucket. Run before `apply_filters` so the boxed
    /// query can splat the ids directly.
    fn resolve_status_filter(&mut self, conn: &mut DbConnection) {
        let Some(ref status_str) = self.status else {
            return;
        };
        let categories = parse_status_filter(status_str);
        if categories.is_empty() {
            return;
        }
        self.matching_workflow_state_ids = workflow_states::table
            .filter(workflow_states::category.eq_any(categories))
            .select(workflow_states::id)
            .load(conn)
            .unwrap_or_default();
    }

    /// Read the locations inside the one the place filter names. Run before
    /// `apply_filters`, as the status filter is.
    fn resolve_place_filter(&mut self, conn: &mut DbConnection) -> QueryResult<()> {
        if self.place.is_empty() {
            return Ok(());
        }
        let reader = self.place_reader.clone().unwrap_or(PlaceReader::System);
        self.resolved_place = Some(ticket_places::resolve_filter(conn, &reader, &self.place)?);
        Ok(())
    }

    /// Resolve visible category IDs for a non-admin user based on group memberships.
    /// Queries category_group_visibility to find which categories the user's groups can access,
    /// plus all public categories (those with no group restrictions).
    fn resolve_visibility(&mut self, conn: &mut DbConnection) {
        use crate::schema::category_group_visibility;
        use crate::schema::ticket_categories;

        if self.visible_to_user.is_none() {
            return; // Admin/tech — no filtering needed
        }

        // Get category IDs accessible via user's groups
        let group_category_ids: Vec<i32> = if !self.visible_to_groups.is_empty() {
            category_group_visibility::table
                .filter(category_group_visibility::group_id.eq_any(&self.visible_to_groups))
                .select(category_group_visibility::category_id)
                .distinct()
                .load(conn)
                .unwrap_or_default()
        } else {
            vec![]
        };

        // Get public category IDs (no entries in category_group_visibility)
        // A category is public if it has zero rows in category_group_visibility
        let restricted_category_ids: Vec<i32> = category_group_visibility::table
            .select(category_group_visibility::category_id)
            .distinct()
            .load(conn)
            .unwrap_or_default();

        let public_category_ids: Vec<i32> = ticket_categories::table
            .filter(ticket_categories::is_active.eq(true))
            .filter(diesel::dsl::not(
                ticket_categories::id.eq_any(&restricted_category_ids),
            ))
            .select(ticket_categories::id)
            .load(conn)
            .unwrap_or_default();

        // Combine: public + group-accessible
        let mut visible: Vec<i32> = public_category_ids;
        for id in group_category_ids {
            if !visible.contains(&id) {
                visible.push(id);
            }
        }

        self.visible_category_ids = Some(visible);
    }

    /// Build and apply all filters to a boxed query
    fn apply_filters<'a>(
        &self,
        mut query: tickets::BoxedQuery<'a, diesel::pg::Pg>,
    ) -> tickets::BoxedQuery<'a, diesel::pg::Pg> {
        // Guest-submission verification gate: hide tickets that are still
        // waiting for the submitter to confirm their email. Techs only see
        // them once the verification link has been clicked (at which point
        // `verification_state` flips to 'verified') or for authenticated
        // submissions where the column stays NULL.
        query = query.filter(
            tickets::verification_state
                .is_null()
                .or(tickets::verification_state.ne("pending")),
        );
        if self.hide_held {
            query = query.filter(
                tickets::approval_state
                    .is_null()
                    .or(tickets::approval_state.ne(crate::repository::ticket_approvals::PENDING)),
            );
        }

        // Visibility filter - user sees own tickets + tickets in visible categories
        if let Some(user_uuid) = self.visible_to_user {
            // Tickets the user watches are explicitly granted visibility
            // (the same mechanism `ticket_visibility::can_view_ticket` and
            // the sync read paths honour). Without this, a watcher-granted
            // ticket showed in the detail view and the sync pool but was
            // absent from this REST list -> the two surfaces disagreed.
            let watched = ticket_watchers::table
                .filter(ticket_watchers::user_uuid.eq(user_uuid))
                .select(ticket_watchers::ticket_id);
            if let Some(ref visible_cats) = self.visible_category_ids {
                // User can see: their own tickets OR watched tickets OR
                // tickets in visible categories OR uncategorized tickets
                query = query.filter(
                    tickets::requester_uuid
                        .eq(Some(user_uuid))
                        .or(tickets::assignee_uuid.eq(Some(user_uuid)))
                        .or(tickets::id.eq_any(watched))
                        .or(tickets::category_id.is_null())
                        .or(tickets::category_id.eq_any(
                            visible_cats
                                .iter()
                                .map(|&id| Some(id))
                                .collect::<Vec<Option<i32>>>(),
                        )),
                );
            } else {
                // No visibility resolved (shouldn't happen), fall back to own
                // + watched tickets only
                query = query.filter(
                    tickets::requester_uuid
                        .eq(Some(user_uuid))
                        .or(tickets::assignee_uuid.eq(Some(user_uuid)))
                        .or(tickets::id.eq_any(watched)),
                );
            }
        }

        // Search filter: the title, or the ticket's number ("42" or "#42")
        if let Some(ref search_term) = self.search {
            let pattern = format!("%{}%", search_term.to_lowercase());
            query = query.filter(
                tickets::title
                    .ilike(pattern.clone())
                    .or(tickets::number.eq_any(
                        search_term
                            .trim()
                            .trim_start_matches('#')
                            .parse::<i32>()
                            .ok()
                            .map(|number| vec![number])
                            .unwrap_or_default(),
                    )),
            );
        }

        // Status filter — translate legacy buckets to workflow state ids
        if let Some(ref status_str) = self.status {
            let categories = parse_status_filter(status_str);
            if !categories.is_empty() && !self.matching_workflow_state_ids.is_empty() {
                query = query.filter(
                    tickets::workflow_state_id.eq_any(self.matching_workflow_state_ids.clone()),
                );
            } else if !categories.is_empty() {
                // No matching workflow states means the filter is satisfiable
                // by no row — apply an impossible predicate so the result set
                // is empty.
                query = query.filter(tickets::id.eq(-1));
            }
        }

        // Priority filter
        if let Some(ref priority_str) = self.priority {
            let priority = parse_priority(priority_str);
            query = query.filter(tickets::priority.eq(priority));
        }

        // Category filter
        if let Some(category_id) = self.category_id {
            query = query.filter(tickets::category_id.eq(Some(category_id)));
        }

        // Assignee filter
        if self.assignee_unassigned {
            query = query.filter(tickets::assignee_uuid.is_null());
        } else if let Some(assignee) = self.assignee_uuid {
            query = query.filter(tickets::assignee_uuid.eq(Some(assignee)));
        }

        // Requester filter
        if let Some(requester) = self.requester_uuid {
            query = query.filter(tickets::requester_uuid.eq(Some(requester)));
        }

        // Client filter
        match self.client {
            Some(Some(client)) => query = query.filter(tickets::client_id.eq(Some(client))),
            Some(None) => query = query.filter(tickets::client_id.is_null()),
            None => {}
        }

        // Date filters
        if let Some(dt) = self.created_after {
            query = query.filter(tickets::created_at.ge(dt));
        }
        if let Some(dt) = self.created_before {
            query = query.filter(tickets::created_at.le(dt));
        }
        if let Some(dt) = self.modified_after {
            query = query.filter(tickets::updated_at.ge(dt));
        }
        if let Some(dt) = self.modified_before {
            query = query.filter(tickets::updated_at.le(dt));
        }
        if let Some(dt) = self.closed_after {
            query = query.filter(tickets::closed_at.gt(dt));
        }
        if let Some(dt) = self.closed_before {
            query = query.filter(tickets::closed_at.lt(dt));
        }

        // Place filter, through the places reader.
        if let Some(ref place) = self.resolved_place {
            let reader = self.place_reader.clone().unwrap_or(PlaceReader::System);
            query = ticket_places::narrow_tickets(query, &reader, place);
        }

        query
    }

    /// Apply sorting to query
    fn apply_sorting<'a>(
        &self,
        mut query: tickets::BoxedQuery<'a, diesel::pg::Pg>,
    ) -> tickets::BoxedQuery<'a, diesel::pg::Pg> {
        match (self.sort_field.as_deref(), self.sort_direction.as_deref()) {
            (Some("id"), Some("asc")) => query = query.order(tickets::id.asc()),
            (Some("id"), _) => query = query.order(tickets::id.desc()),
            (Some("title"), Some("asc")) => query = query.order(tickets::title.asc()),
            (Some("title"), _) => query = query.order(tickets::title.desc()),
            // Status sort folds onto workflow_state_id; the seed ordering
            // (Triage=1 → Cancelled=6) is monotonically increasing in
            // category, so this preserves the previous "open / in-progress
            // / closed" relative ordering at the bucket level.
            (Some("status"), Some("asc")) => query = query.order(tickets::workflow_state_id.asc()),
            (Some("status"), _) => query = query.order(tickets::workflow_state_id.desc()),
            // Ties break on id, so pages of one priority neither repeat nor
            // skip a ticket.
            (Some("priority"), Some("asc")) => {
                query = query.order((priority_rank().asc(), tickets::id.asc()))
            }
            (Some("priority"), _) => {
                query = query.order((priority_rank().desc(), tickets::id.desc()))
            }
            (Some("created_at"), Some("asc")) => query = query.order(tickets::created_at.asc()),
            (Some("created_at"), _) => query = query.order(tickets::created_at.desc()),
            _ => query = query.order(tickets::id.desc()),
        }
        query
    }

    /// Execute the query and return paginated results with user info
    pub fn execute_with_users(
        mut self,
        conn: &mut DbConnection,
    ) -> Result<PaginatedResult<TicketListItem>, diesel::result::Error> {
        // Resolve category visibility for non-admin users
        self.resolve_visibility(conn);
        self.resolve_status_filter(conn);
        self.resolve_place_filter(conn)?;
        if self.hide_held && !crate::repository::ticket_approvals::holds_waiting_requests(conn)? {
            self.hide_held = false;
        }

        // Build count query
        let count_query = self.apply_filters(tickets::table.into_boxed());
        let total: i64 = count_query.count().get_result(conn)?;

        // Build main query with sorting and pagination
        let mut query = self.apply_filters(tickets::table.into_boxed());
        query = self.apply_sorting(query);

        let offset = (self.page - 1) * self.page_size;
        query = query.offset(offset).limit(self.page_size);

        let tickets: Vec<Ticket> = query.load(conn)?;

        // Enrich with user information. Batch the requester + assignee
        // lookups into one query keyed by the distinct uuids on the page,
        // rather than two per-row `get_user_by_uuid` calls.
        let user_uuids: Vec<Uuid> = tickets
            .iter()
            .flat_map(|t| t.requester_uuid.into_iter().chain(t.assignee_uuid))
            .collect();
        let users =
            crate::repository::users::get_user_map_by_uuids_with_persona(&user_uuids, conn)?;

        let items = tickets
            .into_iter()
            .map(|ticket| {
                let requester_user = ticket
                    .requester_uuid
                    .and_then(|uuid| users.get(&uuid))
                    .map(UserInfoWithAvatar::from);

                let assignee_user = ticket
                    .assignee_uuid
                    .and_then(|uuid| users.get(&uuid))
                    .map(UserInfoWithAvatar::from);

                TicketListItem {
                    ticket,
                    requester_user,
                    assignee_user,
                }
            })
            .collect();

        let total_pages = (total as f64 / self.page_size as f64).ceil() as i64;

        Ok(PaginatedResult {
            data: items,
            total,
            page: self.page,
            page_size: self.page_size,
            total_pages,
        })
    }
}

/// Paginated query result
#[derive(Debug, serde::Serialize)]
pub struct PaginatedResult<T> {
    pub data: Vec<T>,
    pub total: i64,
    pub page: i64,
    #[serde(rename = "pageSize")]
    pub page_size: i64,
    #[serde(rename = "totalPages")]
    pub total_pages: i64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extractors::AuthContext;
    use crate::test_helpers::{setup_test_connection, TestFixtures};

    #[test]
    fn resolve_visibility_computes_correct_ids() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "vis_user", "user");
        let group = TestFixtures::create_group(&mut conn, "vis_group");
        TestFixtures::add_user_to_group(&mut conn, user.uuid, group.id);

        let public_cat = TestFixtures::create_category(&mut conn, "Public");
        let restricted_ok = TestFixtures::create_category(&mut conn, "GroupCat");
        TestFixtures::set_category_visibility(&mut conn, restricted_ok.id, &[group.id]);
        let other_group = TestFixtures::create_group(&mut conn, "Other");
        let restricted_no = TestFixtures::create_category(&mut conn, "OtherCat");
        TestFixtures::set_category_visibility(&mut conn, restricted_no.id, &[other_group.id]);

        let mut query = TicketQuery::new();
        query.visible_to_user = Some(user.uuid);
        query.visible_to_groups = vec![group.id];
        query.resolve_visibility(&mut conn);

        let ids = query.visible_category_ids.unwrap();
        assert!(ids.contains(&public_cat.id));
        assert!(ids.contains(&restricted_ok.id));
        assert!(!ids.contains(&restricted_no.id));
    }

    #[test]
    fn regular_user_sees_own_tickets_and_visible_categories() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "reg_user", "user");
        let other = TestFixtures::create_user(&mut conn, "other_user", "user");
        let group = TestFixtures::create_group(&mut conn, "rg");
        TestFixtures::add_user_to_group(&mut conn, user.uuid, group.id);

        let public_cat = TestFixtures::create_category(&mut conn, "Pub");
        let secret_cat = TestFixtures::create_category(&mut conn, "Sec");
        let secret_group = TestFixtures::create_group(&mut conn, "sg");
        TestFixtures::set_category_visibility(&mut conn, secret_cat.id, &[secret_group.id]);

        // Ticket the user requested (should see)
        TestFixtures::create_ticket(&mut conn, "My ticket", Some(user.uuid), None);
        // Ticket in public category by someone else (should see)
        TestFixtures::create_ticket(
            &mut conn,
            "Public ticket",
            Some(other.uuid),
            Some(public_cat.id),
        );
        // Ticket in secret category (should NOT see)
        TestFixtures::create_ticket(
            &mut conn,
            "Secret ticket",
            Some(other.uuid),
            Some(secret_cat.id),
        );

        let auth = AuthContext::test_context(user.uuid, "user", vec![group.id]);
        let result = TicketQuery::new()
            .visible_to(&auth)
            .paginate(1, 50)
            .execute_with_users(&mut conn)
            .unwrap();

        let titles: Vec<&str> = result
            .data
            .iter()
            .map(|i| i.ticket.title.as_str())
            .collect();
        assert!(titles.contains(&"My ticket"));
        assert!(titles.contains(&"Public ticket"));
        assert!(!titles.contains(&"Secret ticket"));
    }

    #[test]
    fn admin_sees_all_tickets() {
        let mut conn = setup_test_connection();
        let admin = TestFixtures::create_user(&mut conn, "admin", "admin");
        let other = TestFixtures::create_user(&mut conn, "someone", "user");

        let secret_cat = TestFixtures::create_category(&mut conn, "SecretAdm");
        let sg = TestFixtures::create_group(&mut conn, "sg2");
        TestFixtures::set_category_visibility(&mut conn, secret_cat.id, &[sg.id]);

        TestFixtures::create_ticket(&mut conn, "T1", Some(other.uuid), Some(secret_cat.id));
        TestFixtures::create_ticket(&mut conn, "T2", Some(other.uuid), None);

        let auth = AuthContext::test_context(admin.uuid, "admin", vec![]);
        let result = TicketQuery::new()
            .visible_to(&auth)
            .paginate(1, 50)
            .execute_with_users(&mut conn)
            .unwrap();

        assert!(result.total >= 2);
    }

    #[test]
    fn search_finds_a_ticket_by_its_number() {
        let mut conn = setup_test_connection();
        let admin = TestFixtures::create_user(&mut conn, "num_admin", "admin");
        let ticket = TestFixtures::create_ticket(&mut conn, "Numbered", None, None);
        let ticket = TestFixtures::renumber_ticket(&mut conn, ticket);
        let auth = AuthContext::test_context(admin.uuid, "admin", vec![]);
        let ids_for = |conn: &mut crate::db::DbConnection, term: String| -> Vec<i32> {
            TicketQuery::new()
                .visible_to(&auth)
                .search(Some(term))
                .paginate(1, 50)
                .execute_with_users(conn)
                .unwrap()
                .data
                .iter()
                .map(|i| i.ticket.id)
                .collect()
        };

        for term in [ticket.number.to_string(), format!("#{}", ticket.number)] {
            assert_eq!(ids_for(&mut conn, term.clone()), vec![ticket.id], "{term}");
        }
        assert!(
            !ids_for(&mut conn, ticket.id.to_string()).contains(&ticket.id),
            "the id isn't the number people search for"
        );
    }

    #[test]
    fn paginated_list_batch_enriches_requester_and_assignee() {
        let mut conn = setup_test_connection();
        let requester = TestFixtures::create_user(&mut conn, "req_user", "user");
        let assignee = TestFixtures::create_user(&mut conn, "asg_user", "user");
        let ticket = TestFixtures::create_ticket(&mut conn, "Enriched", Some(requester.uuid), None);
        diesel::update(crate::schema::tickets::table.find(ticket.id))
            .set(crate::schema::tickets::assignee_uuid.eq(Some(assignee.uuid)))
            .execute(&mut conn)
            .expect("set assignee");

        // Requester views their own ticket; the batched enrichment should
        // populate both the requester and assignee user views.
        let auth = AuthContext::test_context(requester.uuid, "user", vec![]);
        let result = TicketQuery::new()
            .visible_to(&auth)
            .paginate(1, 50)
            .execute_with_users(&mut conn)
            .unwrap();

        let item = result
            .data
            .iter()
            .find(|i| i.ticket.id == ticket.id)
            .expect("ticket present in page");
        let req = item.requester_user.as_ref().expect("requester enriched");
        assert_eq!(req.uuid, requester.uuid);
        assert_eq!(req.name, requester.name);
        let asg = item.assignee_user.as_ref().expect("assignee enriched");
        assert_eq!(asg.uuid, assignee.uuid);
        assert_eq!(asg.name, assignee.name);
    }

    #[test]
    fn pagination_values_are_correct() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "pag_user", "admin");

        for i in 0..5 {
            TestFixtures::create_ticket(&mut conn, &format!("Pag {i}"), Some(user.uuid), None);
        }

        let auth = AuthContext::test_context(user.uuid, "admin", vec![]);
        let result = TicketQuery::new()
            .visible_to(&auth)
            .paginate(1, 2)
            .execute_with_users(&mut conn)
            .unwrap();

        assert_eq!(result.page, 1);
        assert_eq!(result.page_size, 2);
        assert_eq!(result.data.len(), 2);
        assert!(result.total >= 5);
        assert!(result.total_pages >= 3);
    }

    /// Sorting by priority follows severity: descending puts urgent first,
    /// then high, medium, low and none. (The database enum lists urgent before
    /// high, so sorting by its order put high on top.)
    #[test]
    fn priority_sort_follows_severity() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "prio_sort_user", "admin");
        let tag = format!("prio-sort-{}", uuid::Uuid::new_v4().simple());
        for priority in [
            TicketPriority::Low,
            TicketPriority::Urgent,
            TicketPriority::None,
            TicketPriority::High,
            TicketPriority::Medium,
        ] {
            let title = format!("{tag} {}", priority.as_str());
            let ticket = TestFixtures::create_ticket(&mut conn, &title, Some(user.uuid), None);
            diesel::update(tickets::table.find(ticket.id))
                .set(tickets::priority.eq(priority))
                .execute(&mut conn)
                .unwrap();
        }
        let auth = AuthContext::test_context(user.uuid, "admin", vec![]);
        let mut sorted = |direction: &str| -> Vec<&'static str> {
            TicketQuery::new()
                .visible_to(&auth)
                .search(Some(tag.clone()))
                .sort(Some("priority".into()), Some(direction.into()))
                .paginate(1, 50)
                .execute_with_users(&mut conn)
                .unwrap()
                .data
                .iter()
                .map(|item| item.ticket.priority.as_str())
                .collect()
        };
        assert_eq!(sorted("desc"), ["urgent", "high", "medium", "low", "none"]);
        assert_eq!(sorted("asc"), ["none", "low", "medium", "high", "urgent"]);
    }

    /// Tickets of one priority come in a fixed order (newest first when
    /// descending), so paging through them neither repeats nor skips one.
    #[test]
    fn tickets_of_one_priority_page_in_a_fixed_order() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "prio_page_user", "admin");
        let tag = format!("prio-page-{}", uuid::Uuid::new_v4().simple());
        let mut ids: Vec<i32> = (0..5)
            .map(|n| {
                TestFixtures::create_ticket(&mut conn, &format!("{tag} {n}"), Some(user.uuid), None)
                    .id
            })
            .collect();
        let auth = AuthContext::test_context(user.uuid, "admin", vec![]);
        let mut page = |n: i64, direction: &str| -> Vec<i32> {
            TicketQuery::new()
                .visible_to(&auth)
                .search(Some(tag.clone()))
                .sort(Some("priority".into()), Some(direction.into()))
                .paginate(n, 2)
                .execute_with_users(&mut conn)
                .unwrap()
                .data
                .iter()
                .map(|item| item.ticket.id)
                .collect()
        };
        let descending: Vec<i32> = (1..=3).flat_map(|n| page(n, "desc")).collect();
        let ascending: Vec<i32> = (1..=3).flat_map(|n| page(n, "asc")).collect();
        assert_eq!(ascending, ids);
        ids.reverse();
        assert_eq!(descending, ids);
    }

    #[test]
    fn status_and_priority_filters_work() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "flt_user", "admin");

        // Create tickets with different statuses
        TestFixtures::create_ticket(&mut conn, "Open one", Some(user.uuid), None);

        let auth = AuthContext::test_context(user.uuid, "admin", vec![]);
        let result = TicketQuery::new()
            .visible_to(&auth)
            .status(Some("open".into()))
            .priority(Some("medium".into()))
            .paginate(1, 50)
            .execute_with_users(&mut conn)
            .unwrap();

        // All returned tickets should be open + medium priority
        for item in &result.data {
            let cat = crate::repository::workflow_states::category_of(
                &mut conn,
                item.ticket.workflow_state_id,
            )
            .unwrap()
            .unwrap();
            assert!(matches!(
                cat,
                crate::models::WorkflowStateCategory::Triage
                    | crate::models::WorkflowStateCategory::Backlog
            ));
            assert_eq!(item.ticket.priority, TicketPriority::Medium);
        }
        assert!(result.total >= 1);
    }
}
