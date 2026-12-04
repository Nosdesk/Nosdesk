use chrono::Utc;
use diesel::prelude::*;
use diesel::result::Error;
use diesel::QueryResult;
use serde_json::json;
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::*;
use crate::repository::pinned_workspace;
use crate::schema::*;
use crate::services::assets::projection::VisibleAttributes;
use crate::sync::emit::{self, SyncEmit};
use crate::sync::groups;

/// Observer fired after a device is deleted. Implementor removes
/// the device from the search index so the row doesn't haunt
/// search results after removal.
pub trait AssetDeletedObserver: Send + Sync {
    fn device_deleted(&self, device_id: i32);
}

/// Construct the sync-emit payload for an asset row. Shape
/// must stay in lockstep with `sync-models/asset.json`; the
/// frontend pool deserialises this directly into its Asset
/// cache entry. The deviation from the wire device shape is
/// intentional: the sync stream is the trimmed
/// reference-cache projection (slug, name, kind, attributes),
/// while the full REST device DTO carries Microsoft Graph and
/// warranty columns that aren't needed for picker / chip
/// rendering.
pub fn asset_sync_payload(device: &Asset) -> serde_json::Value {
    json!({
        "id": device.id,
        "name": device.name,
        "kind": device.kind,
        "serial_number": device.serial_number,
        "manufacturer": device.manufacturer,
        "model": device.model,
        "asset_tag": device.asset_tag,
        "location": device.location,
        "status": device.status,
        "status_id": device.status_id,
        "primary_user_uuid": device.primary_user_uuid,
        "managed_by_user_uuid": device.managed_by_user_uuid,
        "attributes": device.attributes,
        "quantity": device.quantity,
        "unit": device.unit,
        "external_sync_source": device.external_sync_source,
        "low_stock_threshold": device.low_stock_threshold,
        // Staff only: `services::assets::projection` drops it for anyone else.
        "purchase_cost": crate::services::assets::purchase_cost::json_of(device),
        // Where it is and usually lives: ids only. The projection drops them,
        // with the free-text location, for a reader who can't see the site.
        "site_id": device.site_id,
        "location_id": device.location_id,
        "home_site_id": device.home_site_id,
        "home_location_id": device.home_location_id,
        // Whose equipment it is: dropped with the place keys for a reader
        // who can't see the asset's site.
        "client_id": device.client_id,
    })
}

/// Every asset's kind in the pinned workspace, for checking the assets an
/// import names.
pub fn all_kinds_by_id(
    conn: &mut DbConnection,
) -> QueryResult<std::collections::HashMap<i32, String>> {
    Ok(assets::table
        .select((assets::id, assets::kind))
        .load::<(i32, String)>(conn)?
        .into_iter()
        .collect())
}

/// The kind of each of `ids` that exists in the pinned workspace, for
/// checking a reference to an asset.
pub fn kinds_of(
    conn: &mut DbConnection,
    ids: &[i32],
) -> QueryResult<std::collections::HashMap<i32, String>> {
    Ok(assets::table
        .filter(assets::id.eq_any(ids))
        .select((assets::id, assets::kind))
        .load::<(i32, String)>(conn)?
        .into_iter()
        .collect())
}

pub(crate) fn emit_asset_event(
    conn: &mut DbConnection,
    device: &Asset,
    op: SyncOp,
    event_type: &'static str,
) -> QueryResult<()> {
    emit::record(
        conn,
        SyncEmit {
            aggregate: SyncAggregate::Asset,
            aggregate_id: device.id.to_string(),
            op,
            event_type,
            data: asset_sync_payload(device),
            groups: groups::workspace(),
            causation_id: None,
        },
    )?;
    Ok(())
}

/// Set whose equipment `asset_id` is: a client, or none. Only
/// `places::clients::set_asset_client` calls it, once it has locked the
/// asset and checked the client under its reader.
pub fn set_client(
    conn: &mut DbConnection,
    asset_id: i32,
    client_id: Option<i32>,
) -> QueryResult<Asset> {
    let asset: Asset = diesel::update(assets::table.find(asset_id))
        .set(assets::client_id.eq(client_id))
        .get_result(conn)?;
    // emit::record fires inside emit_asset_event.
    emit_asset_event(conn, &asset, SyncOp::Update, "asset.updated")?;
    Ok(asset)
}

/// What requester-role members may see of the pinned workspace's assets. A
/// workspace with no settings row yet has the default, every asset. With no
/// workspace pinned there is no setting to read, so the answer is none: a
/// caller that forgot the pin never shows requesters an asset.
pub fn requester_asset_visibility(
    conn: &mut DbConnection,
) -> QueryResult<RequesterAssetVisibility> {
    let stored: Option<String> = site_settings::table
        .filter(
            site_settings::workspace_id
                .nullable()
                .eq(pinned_workspace().nullable()),
        )
        .select(site_settings::requester_asset_visibility)
        .first(conn)
        .optional()?;
    if let Some(stored) = stored {
        return Ok(
            RequesterAssetVisibility::parse(&stored).unwrap_or(RequesterAssetVisibility::None)
        );
    }
    let pinned: Option<i32> = diesel::select(pinned_workspace().nullable()).get_result(conn)?;
    Ok(if pinned.is_some() {
        RequesterAssetVisibility::All
    } else {
        RequesterAssetVisibility::None
    })
}

/// Which assets a viewer gets at all: the one rule for the REST routes, the
/// sync snapshot, delta and live stream, and every response that embeds an
/// asset. Staff and the system get every asset; a requester what
/// [`requester_asset_visibility`] gives them: every asset, the ones their
/// client owns (`client`, location 1.2, P16), or none. What of each asset
/// they get is `services::assets::projection`'s.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetSight {
    /// Every asset.
    All,
    /// The assets owned (`assets.client_id`) by these clients; none when
    /// empty.
    OwnedBy(std::collections::BTreeSet<i32>),
}

impl AssetSight {
    /// No asset: what a viewer gets when the setting or their clients
    /// couldn't be read.
    pub fn none() -> Self {
        Self::OwnedBy(std::collections::BTreeSet::new())
    }

    /// Whether the viewer gets no asset whatever it is: the workspace shows
    /// requesters none, or shows them their client's and they are in none.
    pub fn sees_none(&self) -> bool {
        matches!(self, Self::OwnedBy(clients) if clients.is_empty())
    }

    /// Whether the viewer gets an asset owned by `client_id` (`None` for the
    /// workspace's own).
    pub fn sees(&self, client_id: Option<i32>) -> bool {
        match self {
            Self::All => true,
            Self::OwnedBy(clients) => client_id.is_some_and(|c| clients.contains(&c)),
        }
    }

    /// `query` narrowed to the assets the viewer gets.
    pub fn narrow<'a>(
        &self,
        query: assets::BoxedQuery<'a, diesel::pg::Pg>,
    ) -> assets::BoxedQuery<'a, diesel::pg::Pg> {
        match self {
            Self::All => query,
            Self::OwnedBy(clients) => query
                .filter(assets::client_id.eq_any(clients.iter().copied().collect::<Vec<i32>>())),
        }
    }

    /// The sight as one word for a sync client to compare: `all`, `none`, or
    /// `client:` and the owners' ids, in order.
    pub fn scope(&self) -> String {
        match self {
            Self::All => "all".to_string(),
            Self::OwnedBy(clients) if clients.is_empty() => "none".to_string(),
            Self::OwnedBy(clients) => format!(
                "client:{}",
                clients
                    .iter()
                    .map(i32::to_string)
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        }
    }

    /// The owners an SQL filter keeps: `None` for every asset.
    pub fn owners(&self) -> Option<Vec<i32>> {
        match self {
            Self::All => None,
            Self::OwnedBy(clients) => Some(clients.iter().copied().collect()),
        }
    }

    /// `rows` without the assets the viewer doesn't get; `client_of` reads
    /// a row's owner.
    pub fn retain<T>(&self, rows: &mut Vec<T>, client_of: impl Fn(&T) -> Option<i32>) {
        if let Self::OwnedBy(_) = self {
            rows.retain(|row| self.sees(client_of(row)));
        }
    }

    /// Of `asset_ids`, the ones the viewer gets, read in one query; every
    /// one for [`Self::All`].
    pub fn visible_ids(
        &self,
        conn: &mut DbConnection,
        asset_ids: &[i32],
    ) -> QueryResult<std::collections::HashSet<i32>> {
        if asset_ids.is_empty() || self.sees_none() {
            return Ok(std::collections::HashSet::new());
        }
        if let Self::All = self {
            return Ok(asset_ids.iter().copied().collect());
        }
        Ok(self
            .narrow(assets::table.into_boxed())
            .filter(assets::id.eq_any(asset_ids.to_vec()))
            .select(assets::id)
            .load::<i32>(conn)?
            .into_iter()
            .collect())
    }

    /// Whether the viewer gets asset `asset_id`. Every id under
    /// [`Self::All`]: the route's own read answers for one that doesn't
    /// exist. Otherwise false for one that doesn't.
    pub fn sees_asset(&self, conn: &mut DbConnection, asset_id: i32) -> QueryResult<bool> {
        match self {
            Self::All => Ok(true),
            Self::OwnedBy(_) => Ok(self.visible_ids(conn, &[asset_id])?.contains(&asset_id)),
        }
    }
}

/// The owner (`client_id`) of each of `asset_ids` that exists, for deciding
/// records that name an asset by id ([`AssetSight`]).
pub fn owners_of(
    conn: &mut DbConnection,
    asset_ids: &[i32],
) -> QueryResult<std::collections::HashMap<i32, Option<i32>>> {
    if asset_ids.is_empty() {
        return Ok(std::collections::HashMap::new());
    }
    Ok(assets::table
        .filter(assets::id.eq_any(asset_ids.to_vec()))
        .select((assets::id, assets::client_id))
        .load::<(i32, Option<i32>)>(conn)?
        .into_iter()
        .collect())
}

/// Which assets `reader` gets, from the pinned workspace's setting and, for
/// `client`, the requester's own clients
/// (`places::access::own_client_ids`). The one place the setting is turned
/// into a decision; every exit asks this.
pub fn asset_sight(
    conn: &mut DbConnection,
    reader: &crate::repository::places::PlaceReader,
) -> QueryResult<AssetSight> {
    if reader.sees_everything() {
        return Ok(AssetSight::All);
    }
    Ok(match requester_asset_visibility(conn)? {
        RequesterAssetVisibility::All => AssetSight::All,
        RequesterAssetVisibility::None => AssetSight::none(),
        RequesterAssetVisibility::Client => AssetSight::OwnedBy(
            crate::repository::places::access::own_client_ids(conn, reader)?.unwrap_or_default(),
        ),
    })
}

// Asset operations
pub fn get_all_devices(conn: &mut DbConnection) -> QueryResult<Vec<Asset>> {
    assets::table.order_by(assets::id.asc()).load::<Asset>(conn)
}

type AssetBoxedQuery<'a> = assets::BoxedQuery<'a, diesel::pg::Pg>;

/// Apply search, warranty, manufacturer, and stock filters to
/// a device query. Shared between data and count queries to
/// avoid duplicating filter logic.
fn apply_device_filters<'a>(
    mut query: AssetBoxedQuery<'a>,
    search: Option<&'a str>,
    warranty: Option<&'a str>,
    manufacturer_filter: Option<&'a str>,
    location_filter: Option<&'a str>,
    status_filter: Option<&'a str>,
    group_filter: Option<&'a str>,
    low_stock_only: bool,
    warranty_kinds: Option<Vec<String>>,
) -> AssetBoxedQuery<'a> {
    if let Some(search_term) = search {
        if !search_term.is_empty() {
            let pattern = format!("%{}%", search_term.to_lowercase());
            // Hostname, OS, and other IT-flavoured columns moved
            // into the attributes JSONB in Pass B. Tantivy is the
            // index for fuzzy/cross-field search now; this SQL
            // fallback only covers the universal columns that
            // still live on `assets`.
            query = query.filter(
                assets::name
                    .ilike(pattern.clone())
                    .or(assets::serial_number.ilike(pattern.clone()))
                    .or(assets::asset_tag.ilike(pattern.clone()))
                    .or(assets::model.ilike(pattern.clone()))
                    .or(assets::manufacturer.ilike(pattern.clone()))
                    .or(assets::id.eq_any(
                        search_term
                            .parse::<i32>()
                            .ok()
                            .map(|id| vec![id])
                            .unwrap_or_default(),
                    )),
            );
        }
    }
    if let Some(w) = warranty {
        // warranty_status moved into attributes JSONB. JSON path
        // comparison stays inside the boxed query so the filter
        // stays composable with the universal-column filters.
        // Accepts a comma-separated list so the chip UI can
        // multi-select (Active + Warning, etc); a single value
        // still works as before.
        if w != "all" && !w.is_empty() {
            let values: Vec<String> = w
                .split(',')
                .map(|s| s.trim())
                .filter(|s| !s.is_empty() && *s != "all")
                .map(|s| s.to_string())
                .collect();
            if !values.is_empty() {
                // Bind via ANY(...) over a text array so the value
                // count is dynamic without dropping out of the
                // boxed query. Diesel's `eq_any` doesn't compose
                // with `sql::<Bool>` fragments, so this stays raw.
                // Compare case-insensitively because the request
                // pipeline lowercases filter values while the
                // stored JSON uses capitalised buckets ("Active",
                // "Warning", "Expired", "Unknown").
                let values_lower: Vec<String> = values.iter().map(|v| v.to_lowercase()).collect();
                query = query.filter(
                    diesel::dsl::sql::<diesel::sql_types::Bool>(
                        "LOWER(attributes->>'warranty_status') = ANY(",
                    )
                    .bind::<diesel::sql_types::Array<diesel::sql_types::Text>, _>(values_lower)
                    .sql(")"),
                );
                // Only assets whose kind shows the viewer their warranty
                // status: a value they don't get isn't read back.
                if let Some(kinds) = warranty_kinds {
                    query = query.filter(assets::kind.eq_any(kinds));
                }
            }
        }
    }
    if let Some(m) = manufacturer_filter {
        if m != "all" {
            query = query.filter(assets::manufacturer.eq(m));
        }
    }
    if let Some(l) = location_filter {
        if l != "all" && !l.is_empty() {
            let values: Vec<String> = l
                .split(',')
                .map(|s| s.trim())
                .filter(|s| !s.is_empty() && *s != "all")
                .map(|s| s.to_lowercase())
                .collect();
            if !values.is_empty() {
                query = query.filter(
                    diesel::dsl::sql::<diesel::sql_types::Bool>(
                        "LOWER(COALESCE(location, '')) = ANY(",
                    )
                    .bind::<diesel::sql_types::Array<diesel::sql_types::Text>, _>(values)
                    .sql(")"),
                );
            }
        }
    }
    if let Some(s) = status_filter {
        // Lifecycle status is a real column with snake_case values
        // (`in_service`, `in_repair`, …). CSV multi-select from the
        // chip UI; no case folding needed unlike warranty/location.
        if s != "all" && !s.is_empty() {
            let values: Vec<String> = s
                .split(',')
                .map(|v| v.trim())
                .filter(|v| !v.is_empty() && *v != "all")
                .map(|v| v.to_string())
                .collect();
            if !values.is_empty() {
                query = query.filter(assets::status.eq_any(values));
            }
        }
    }
    if let Some(g) = group_filter {
        // CSV of native asset-group ids; an asset matches if it belongs to ANY
        // of them. Sub-select keeps the membership join out of the row shape so
        // the boxed query stays composable and rows don't fan out per group.
        if g != "all" && !g.is_empty() {
            let ids: Vec<i32> = g
                .split(',')
                .filter_map(|s| s.trim().parse::<i32>().ok())
                .collect();
            if !ids.is_empty() {
                query = query.filter(
                    assets::id.eq_any(
                        asset_group_assignments::table
                            .filter(asset_group_assignments::group_id.eq_any(ids))
                            .select(asset_group_assignments::asset_id),
                    ),
                );
            }
        }
    }
    if low_stock_only {
        // Both columns must be set, and current quantity must be
        // at or below the threshold. NUMERIC comparison is exact.
        query = query.filter(
            assets::quantity
                .is_not_null()
                .and(assets::low_stock_threshold.is_not_null())
                .and(assets::quantity.le(assets::low_stock_threshold)),
        );
    }
    query
}

/// Restrict to assets of any kind in a comma-separated slug list.
fn filter_kinds<'a>(query: AssetBoxedQuery<'a>, kinds: Option<&str>) -> AssetBoxedQuery<'a> {
    let slugs: Vec<String> = kinds
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "all")
        .map(str::to_string)
        .collect();
    if slugs.is_empty() {
        query
    } else {
        query.filter(assets::kind.eq_any(slugs))
    }
}

/// The `status_id=` filter: comma-separated named status ids, an asset
/// matching ANY. A live default also matches the plain assets of its
/// category, which read as it.
pub struct StatusIdFilter {
    ids: Vec<i32>,
    plain_categories: Vec<String>,
}

/// [`StatusIdFilter`] from the query value; `None` when it names nothing.
pub fn status_id_filter(
    conn: &mut DbConnection,
    csv: Option<&str>,
) -> QueryResult<Option<StatusIdFilter>> {
    let ids: Vec<i32> = csv
        .unwrap_or_default()
        .split(',')
        .filter_map(|s| s.trim().parse::<i32>().ok())
        .collect();
    if ids.is_empty() {
        return Ok(None);
    }
    let plain_categories = crate::repository::asset_statuses::by_ids(conn, &ids)?
        .into_values()
        .filter(|s| s.is_default && s.archived_at.is_none())
        .map(|s| s.category)
        .collect();
    Ok(Some(StatusIdFilter {
        ids,
        plain_categories,
    }))
}

/// Restrict to assets [`StatusIdFilter`] matches.
fn filter_status_ids<'a>(
    query: AssetBoxedQuery<'a>,
    filter: Option<&StatusIdFilter>,
) -> AssetBoxedQuery<'a> {
    let Some(filter) = filter else {
        return query;
    };
    query.filter(
        assets::status_id
            .eq_any(filter.ids.clone())
            .or(assets::status_id
                .is_null()
                .and(assets::status.eq_any(filter.plain_categories.clone()))
                .nullable()),
    )
}

/// A filter on the location text reads it only on the assets whose site the
/// viewer sees (`sites`, `None` for staff), or that have none: on the others
/// it is text the projection holds back, which a filter would name.
fn location_text_seen<'a>(
    query: AssetBoxedQuery<'a>,
    location_filter: Option<&str>,
    sites: Option<Vec<i32>>,
) -> AssetBoxedQuery<'a> {
    let filtering = location_filter.is_some_and(|l| {
        l.split(',')
            .map(str::trim)
            .any(|v| !v.is_empty() && v != "all")
    });
    match sites {
        Some(ids) if filtering => {
            query.filter(assets::site_id.is_null().or(assets::site_id.eq_any(ids)))
        }
        _ => query,
    }
}

/// Filter inputs shared by the paginated list and CSV export.
pub struct AssetListFilters<'a> {
    pub search: Option<&'a str>,
    pub warranty: Option<&'a str>,
    pub location: Option<&'a str>,
    pub status: Option<&'a str>,
    /// Named status ids ([`StatusIdFilter`]).
    pub status_id: Option<&'a str>,
    pub groups: Option<&'a str>,
    pub low_stock_only: bool,
    /// Only these assets (an import's records, `?import=`).
    pub ids: Option<&'a [i32]>,
    /// The attributes the viewer gets, which a filter on one reads only
    /// where it is shown. `None` for staff.
    pub visible: Option<&'a VisibleAttributes>,
}

/// Load every asset matching the list filters for CSV export.
/// RLS on `assets` scopes rows to the workspace; no manual
/// `workspace_id` predicate.
pub fn list_for_export(
    conn: &mut DbConnection,
    filters: AssetListFilters<'_>,
) -> QueryResult<Vec<Asset>> {
    let mut query = apply_device_filters(
        assets::table.into_boxed(),
        filters.search,
        filters.warranty,
        None,
        filters.location,
        filters.status,
        filters.groups,
        filters.low_stock_only,
        filters
            .visible
            .and_then(|v| v.kinds_showing("warranty_status")),
    );
    if let Some(ids) = filters.ids {
        query = query.filter(assets::id.eq_any(ids));
    }
    query = location_text_seen(
        query,
        filters.location,
        filters.visible.and_then(|v| v.location_text_sites()),
    );
    let status_ids = status_id_filter(conn, filters.status_id)?;
    query = filter_status_ids(query, status_ids.as_ref());
    query.order(assets::name.asc()).load(conn)
}

// Get paginated devices with filtering and sorting
pub fn get_paginated_devices(
    conn: &mut DbConnection,
    page: i64,
    page_size: i64,
    sort_field: Option<String>,
    sort_direction: Option<String>,
    search: Option<String>,
    status: Option<String>,
    status_id: Option<&str>,
    warranty: Option<String>,
    location: Option<String>,
    groups: Option<String>,
    kind: Option<String>,
    low_stock_only: bool,
    ids: Option<&[i32]>,
    visible: &VisibleAttributes,
    sight: &AssetSight,
) -> Result<(Vec<AssetListRow>, i64), Error> {
    let warranty_kinds = visible.kinds_showing("warranty_status");
    let status_ids = status_id_filter(conn, status_id)?;
    // manufacturer slot is `None`: there is no manufacturer-filter
    // consumer yet. The former `?type=` param fed this slot, which
    // silently filtered on `manufacturer`; that dead pathway is gone.
    let total = apply_device_filters(
        sight.narrow(assets::table.into_boxed()),
        search.as_deref(),
        warranty.as_deref(),
        None,
        location.as_deref(),
        status.as_deref(),
        groups.as_deref(),
        low_stock_only,
        warranty_kinds.clone(),
    );
    let mut total = filter_kinds(total, kind.as_deref());
    total = location_text_seen(total, location.as_deref(), visible.location_text_sites());
    total = filter_status_ids(total, status_ids.as_ref());
    if let Some(ids) = ids {
        total = total.filter(assets::id.eq_any(ids));
    }
    let total: i64 = total.count().get_result(conn)?;

    let mut query = apply_device_filters(
        sight.narrow(assets::table.into_boxed()),
        search.as_deref(),
        warranty.as_deref(),
        None,
        location.as_deref(),
        status.as_deref(),
        groups.as_deref(),
        low_stock_only,
        warranty_kinds,
    );
    query = filter_kinds(query, kind.as_deref());
    query = location_text_seen(query, location.as_deref(), visible.location_text_sites());
    query = filter_status_ids(query, status_ids.as_ref());
    if let Some(ids) = ids {
        query = query.filter(assets::id.eq_any(ids));
    }

    // Apply sorting. `attr:<key>` sorts on a kind attribute; `borrower` and
    // `last_status_change` on the open loan and the newest lifecycle event.
    let ascending = sort_direction.as_deref() == Some("asc");
    let attribute_sort = sort_field
        .as_deref()
        .and_then(|f| f.strip_prefix("attr:"))
        .filter(|key| is_attribute_key(key));
    // An order by an attribute reads it only on the kinds that show it the
    // viewer; with none, the list keeps its order by name.
    let attribute_sort = attribute_sort
        .map(|key| (key, visible.kinds_showing(key)))
        .filter(|(_, kinds)| kinds.as_ref().is_none_or(|k| !k.is_empty()));
    if let Some((key, kinds)) = attribute_sort {
        let money = is_money_attribute(conn, key)?;
        query = order_by_attribute(query, key, ascending, money, kinds);
    } else if let Some(expression) = derived_sort_expression(sort_field.as_deref()) {
        query = order_by_derived(query, expression, ascending);
    } else {
        query = order_by_column(query, sort_field.as_deref(), sort_direction.as_deref());
    }

    let offset = (page - 1) * page_size;
    let rows = query
        .select((
            assets::all_columns,
            diesel::dsl::sql::<diesel::sql_types::Nullable<diesel::sql_types::Jsonb>>(
                CURRENT_LOAN_JSON,
            ),
            diesel::dsl::sql::<diesel::sql_types::Nullable<diesel::sql_types::Jsonb>>(
                LATEST_LIFECYCLE_JSON,
            ),
        ))
        .offset(offset)
        .limit(page_size)
        .load::<(Asset, Option<serde_json::Value>, Option<serde_json::Value>)>(conn)?;

    let results = rows
        .into_iter()
        .map(|(asset, loan, lifecycle)| {
            Ok(AssetListRow {
                asset,
                current_loan: decode_json(loan)?,
                latest_lifecycle: decode_json(lifecycle)?,
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;

    Ok((results, total))
}

/// The name a user goes by in this workspace: the profile's display name
/// when set, else the account name, as `get_user_map_by_uuids_with_persona`
/// resolves it. `{uuid}` is the user column to resolve, `{ws}` the row's
/// workspace column.
macro_rules! persona_name_sql {
    ($uuid:literal, $ws:literal) => {
        concat!(
            "(SELECT COALESCE(NULLIF(BTRIM(up.display_name), ''), u.name) \
             FROM users u LEFT JOIN user_profiles up \
             ON up.user_uuid = u.uuid AND up.workspace_id = ",
            $ws,
            " WHERE u.uuid = ",
            $uuid,
            ")"
        )
    };
}

/// The asset's open loan as JSON (`AssetCurrentLoan`), or NULL. The partial
/// unique index `uq_asset_loans_active_per_asset` allows at most one, and
/// serves the probe. Correlated to the outer `assets` row, so it runs once
/// per returned row, not per asset in the workspace.
const CURRENT_LOAN_JSON: &str = concat!(
    "(SELECT to_jsonb(l) FROM (SELECT al.borrower_user_uuid, ",
    persona_name_sql!("al.borrower_user_uuid", "al.workspace_id"),
    " AS borrower_name, al.loaned_at, al.due_back \
     FROM asset_loans al WHERE al.asset_id = assets.id AND al.returned_at IS NULL \
     ORDER BY al.loaned_at DESC, al.id DESC LIMIT 1) l)"
);

/// The asset's newest lifecycle event as JSON (`AssetLatestLifecycle`), or
/// NULL. Newest by `(occurred_at, id)`; `idx_asset_lifecycle_events_asset`
/// (asset_id, occurred_at DESC) serves the probe.
const LATEST_LIFECYCLE_JSON: &str = concat!(
    "(SELECT to_jsonb(e) FROM (SELECT ev.from_status, ev.to_status, ev.from_status_id, \
     ev.to_status_id, ev.reason, ev.occurred_at, ev.actor_uuid, ",
    persona_name_sql!("ev.actor_uuid", "ev.workspace_id"),
    " AS actor_name FROM asset_lifecycle_events ev WHERE ev.asset_id = assets.id \
     ORDER BY ev.occurred_at DESC, ev.id DESC LIMIT 1) e)"
);

/// Sort key for `sortField=borrower`: the open loan's borrower name, case
/// folded. NULL (no open loan, or a purged borrower) sorts last.
const BORROWER_SORT: &str = concat!(
    "(SELECT LOWER(",
    persona_name_sql!("al.borrower_user_uuid", "al.workspace_id"),
    ") FROM asset_loans al WHERE al.asset_id = assets.id AND al.returned_at IS NULL \
     ORDER BY al.loaned_at DESC, al.id DESC LIMIT 1)"
);

/// Sort key for `sortField=last_status_change`: when the newest lifecycle
/// event happened. NULL (no events) sorts last.
const LAST_STATUS_CHANGE_SORT: &str =
    "(SELECT MAX(ev.occurred_at) FROM asset_lifecycle_events ev WHERE ev.asset_id = assets.id)";

/// The SQL sort key for a sort field derived from a related table, if
/// `sort_field` names one.
fn derived_sort_expression(sort_field: Option<&str>) -> Option<&'static str> {
    match sort_field {
        Some("borrower") => Some(BORROWER_SORT),
        Some("last_status_change") => Some(LAST_STATUS_CHANGE_SORT),
        _ => None,
    }
}

/// Order by a derived sort key, NULLs last either way; name then id break
/// ties so pages don't shuffle.
fn order_by_derived<'a>(
    query: AssetBoxedQuery<'a>,
    expression: &'static str,
    ascending: bool,
) -> AssetBoxedQuery<'a> {
    let direction = if ascending {
        " ASC NULLS LAST"
    } else {
        " DESC NULLS LAST"
    };
    query
        .order(diesel::dsl::sql::<diesel::sql_types::Text>(expression).sql(direction))
        .then_order_by(assets::name.asc())
        .then_order_by(assets::id.asc())
}

/// Decode one of the JSON subselects into its typed row.
fn decode_json<T: serde::de::DeserializeOwned>(
    value: Option<serde_json::Value>,
) -> Result<Option<T>, Error> {
    value
        .map(serde_json::from_value)
        .transpose()
        .map_err(|e| Error::DeserializationError(Box::new(e)))
}

/// A kind attribute key as the schema validator allows it
/// (`^[a-z][a-z0-9_]*$`), so an `attr:` sort names nothing else.
fn is_attribute_key(key: &str) -> bool {
    let mut chars = key.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && key.len() <= 64
}

/// Whether any kind in the pinned workspace holds money under `key`.
fn is_money_attribute(conn: &mut DbConnection, key: &str) -> QueryResult<bool> {
    Ok(crate::repository::asset_kinds::list_kinds(conn)?
        .iter()
        .filter_map(|k| k.attribute_schema.get("properties")?.get(key))
        .any(crate::services::custom_fields::money::is_money))
}

/// Order by one attribute's JSON value. jsonb ordering compares numbers
/// numerically, strings (ISO dates included) as text, and booleans false
/// before true. Money (`{amount, currency}`) would compare its amount as
/// text, so a money key orders by currency, then amount as a number; totals
/// are never converted between currencies. With `kinds`, only assets of
/// those kinds are ordered by the key (the kinds that show it the viewer);
/// the rest sort as if they had none. Assets without the key sort last
/// either way; name breaks ties.
fn order_by_attribute<'a>(
    query: AssetBoxedQuery<'a>,
    key: &str,
    ascending: bool,
    money: bool,
    kinds: Option<Vec<String>>,
) -> AssetBoxedQuery<'a> {
    use diesel::sql_types::{Array, Bool, Jsonb, Nullable, Numeric, Text};
    let direction = if ascending {
        " ASC NULLS LAST"
    } else {
        " DESC NULLS LAST"
    };
    // Each expression reads as `CASE WHEN (every kind OR kind = ANY(kinds))
    // THEN ... END`, so a value on a kind outside `kinds` is NULL.
    let every = kinds.is_none();
    let kinds = kinds.unwrap_or_default();
    if money {
        // Amounts are canonical decimals (`services::custom_fields::money`);
        // the guard keeps a stray value from failing the cast.
        return query
            .order(
                diesel::dsl::sql::<Nullable<Text>>("CASE WHEN (")
                    .bind::<Bool, _>(every)
                    .sql(" OR kind = ANY(")
                    .bind::<Array<Text>, _>(kinds.clone())
                    .sql(")) THEN (attributes -> ")
                    .bind::<Text, _>(key.to_string())
                    .sql(") ->> 'currency' END")
                    .sql(direction),
            )
            .then_order_by(
                diesel::dsl::sql::<Nullable<Numeric>>("CASE WHEN (")
                    .bind::<Bool, _>(every)
                    .sql(" OR kind = ANY(")
                    .bind::<Array<Text>, _>(kinds)
                    .sql(")) AND (attributes -> ")
                    .bind::<Text, _>(key.to_string())
                    .sql(") ->> 'amount' ~ '^-?[0-9]+(\\.[0-9]+)?$' THEN ((attributes -> ")
                    .bind::<Text, _>(key.to_string())
                    .sql(") ->> 'amount')::numeric END")
                    .sql(direction),
            )
            .then_order_by(assets::name.asc());
    }
    query
        .order(
            diesel::dsl::sql::<Nullable<Jsonb>>("CASE WHEN (")
                .bind::<Bool, _>(every)
                .sql(" OR kind = ANY(")
                .bind::<Array<Text>, _>(kinds)
                .sql(")) THEN attributes -> ")
                .bind::<Text, _>(key.to_string())
                .sql(" END")
                .sql(direction),
        )
        .then_order_by(assets::name.asc())
}

fn order_by_column<'a>(
    mut query: AssetBoxedQuery<'a>,
    sort_field: Option<&str>,
    sort_direction: Option<&str>,
) -> AssetBoxedQuery<'a> {
    match (sort_field, sort_direction) {
        (Some("id"), Some("asc")) => query = query.order(assets::id.asc()),
        (Some("id"), _) => query = query.order(assets::id.desc()),
        (Some("name"), Some("asc")) => query = query.order(assets::name.asc()),
        (Some("name"), _) => query = query.order(assets::name.desc()),
        (Some("model"), Some("asc")) => query = query.order(assets::model.asc()),
        (Some("model"), _) => query = query.order(assets::model.desc()),
        (Some("manufacturer"), Some("asc")) => query = query.order(assets::manufacturer.asc()),
        (Some("manufacturer"), _) => query = query.order(assets::manufacturer.desc()),
        (Some("location"), Some("asc")) => query = query.order(assets::location.asc().nulls_last()),
        (Some("location"), _) => query = query.order(assets::location.desc().nulls_last()),
        (Some("status"), Some("asc")) => query = query.order(assets::status.asc()),
        (Some("status"), _) => query = query.order(assets::status.desc()),
        (Some("serial_number"), Some("asc")) => query = query.order(assets::serial_number.asc()),
        (Some("serial_number"), _) => query = query.order(assets::serial_number.desc()),
        (Some("created_at"), Some("asc")) => query = query.order(assets::created_at.asc()),
        (Some("created_at"), _) => query = query.order(assets::created_at.desc()),
        (Some("updated_at"), Some("asc")) => query = query.order(assets::updated_at.asc()),
        (Some("updated_at"), _) => query = query.order(assets::updated_at.desc()),
        // Stock-tracked rows sort by on-hand quantity. NULL is
        // ordered last in both directions so non-stock-tracked
        // assets cluster at the bottom regardless of asc/desc.
        (Some("quantity"), Some("asc")) => query = query.order(assets::quantity.asc().nulls_last()),
        (Some("quantity"), _) => query = query.order(assets::quantity.desc().nulls_last()),
        _ => query = query.order(assets::name.asc()),
    }
    query
}

#[derive(Debug, QueryableByName)]
pub struct AssetLocationSummary {
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub location: String,
    #[diesel(sql_type = diesel::sql_types::BigInt)]
    pub asset_count: i64,
}

// sync-audit-only: read-only SELECT aggregate (distinct locations), no row write to emit
///
/// `sites` (`None` for staff) keeps to the assets with no site or one of
/// those sites: another asset's text is a note the viewer doesn't get.
/// `owners` (`None` for every asset) keeps to the assets those clients own
/// (`AssetSight::owners`).
pub fn list_asset_locations(
    conn: &mut DbConnection,
    sites: Option<&[i32]>,
    owners: Option<&[i32]>,
) -> QueryResult<Vec<AssetLocationSummary>> {
    diesel::sql_query(
        "SELECT BTRIM(location) AS location, COUNT(*)::bigint AS asset_count \
         FROM assets \
         WHERE NULLIF(BTRIM(location), '') IS NOT NULL \
           AND ($1 OR site_id IS NULL OR site_id = ANY($2)) \
           AND ($3 OR client_id = ANY($4)) \
         GROUP BY BTRIM(location) \
         ORDER BY LOWER(BTRIM(location)) ASC \
         LIMIT 200",
    )
    .bind::<diesel::sql_types::Bool, _>(sites.is_none())
    .bind::<diesel::sql_types::Array<diesel::sql_types::Integer>, _>(
        sites.unwrap_or_default().to_vec(),
    )
    .bind::<diesel::sql_types::Bool, _>(owners.is_none())
    .bind::<diesel::sql_types::Array<diesel::sql_types::Integer>, _>(
        owners.unwrap_or_default().to_vec(),
    )
    .load(conn)
}

/// The whitespace a typed location is trimmed of before it is matched, as
/// `str::trim` trims the strings asked for and the web app the strings it
/// lists: spaces, tabs, line breaks and no-break spaces. `btrim` alone takes
/// spaces only, so "Server room<tab>" would be listed and never moved.
const LOCATION_TEXT_TRIM: &str = "lower(btrim(location, E' \\t\\n\\r\\f\\u000b\\u00a0'))";

/// The assets whose location text, trimmed, is one of `texts` in any case,
/// as (their text trimmed, asset id), by id.
pub fn ids_by_location_text(
    conn: &mut DbConnection,
    texts: &[String],
) -> QueryResult<Vec<(String, i32)>> {
    if texts.is_empty() {
        return Ok(Vec::new());
    }
    let lowered: Vec<String> = texts.iter().map(|t| t.trim().to_lowercase()).collect();
    let rows: Vec<(Option<String>, i32)> = assets::table
        .filter(
            diesel::dsl::sql::<diesel::sql_types::Bool>(&format!("{LOCATION_TEXT_TRIM} = ANY("))
                .bind::<diesel::sql_types::Array<diesel::sql_types::Text>, _>(lowered)
                .sql(")"),
        )
        .select((assets::location, assets::id))
        .order(assets::id)
        .load(conn)?;
    Ok(rows
        .into_iter()
        .filter_map(|(text, id)| text.map(|t| (t.trim().to_string(), id)))
        .collect())
}

/// Every location spelling assets hold, trimmed, each once.
pub fn distinct_locations(conn: &mut DbConnection) -> QueryResult<Vec<String>> {
    let rows: Vec<Option<String>> = assets::table
        .select(assets::location)
        .filter(assets::location.is_not_null())
        .distinct()
        .load(conn)?;
    let mut out: Vec<String> = rows
        .into_iter()
        .flatten()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

pub fn get_device_by_id(conn: &mut DbConnection, device_id: i32) -> QueryResult<Asset> {
    assets::table.find(device_id).first(conn)
}

/// The names of those of `ids` that are `workspace_id`'s assets, the
/// workspace named outright for a reader row security doesn't narrow (the
/// webhook outbox drain).
pub fn names_in_workspace(
    conn: &mut DbConnection,
    workspace_id: i32,
    ids: &[i32],
) -> QueryResult<std::collections::HashMap<i32, String>> {
    if ids.is_empty() {
        return Ok(std::collections::HashMap::new());
    }
    Ok(assets::table
        .filter(assets::workspace_id.eq(workspace_id))
        .filter(assets::id.eq_any(ids))
        .select((assets::id, assets::name))
        .load::<(i32, String)>(conn)?
        .into_iter()
        .collect())
}

/// The workspace that owns an asset, for the asset media route, which derives
/// the workspace from the resource because a direct browser load carries no
/// selection header. Call it elevated (BYPASSRLS): it reveals only a workspace
/// id, and the caller gates on membership under that workspace's pin.
pub fn asset_workspace_id(conn: &mut DbConnection, asset_id: i32) -> QueryResult<Option<i32>> {
    assets::table
        .filter(assets::id.eq(asset_id))
        .select(assets::workspace_id)
        .first::<i32>(conn)
        .optional()
}

/// Look up an asset in the connection's pinned workspace by the
/// `entra_device_id` attribute key. The ID moved out of its own column in
/// Pass B; this helper hides the JSONB path so Intune sync handlers stay
/// readable. Directory sync runs elevated, so the lookup names the workspace.
pub fn get_device_by_entra_id(
    conn: &mut DbConnection,
    entra_device_id: &str,
) -> QueryResult<Asset> {
    assets::table
        .filter(assets::workspace_id.eq(pinned_workspace()))
        .filter(
            diesel::dsl::sql::<diesel::sql_types::Bool>("attributes->>'entra_device_id' = ")
                .bind::<diesel::sql_types::Text, _>(entra_device_id.to_string()),
        )
        .first(conn)
}

/// [`get_device_by_entra_id`] by Azure AD device ID.
pub fn get_device_by_microsoft_id(
    conn: &mut DbConnection,
    microsoft_device_id: &str,
) -> QueryResult<Asset> {
    assets::table
        .filter(assets::workspace_id.eq(pinned_workspace()))
        .filter(
            diesel::dsl::sql::<diesel::sql_types::Bool>("attributes->>'microsoft_device_id' = ")
                .bind::<diesel::sql_types::Text, _>(microsoft_device_id.to_string()),
        )
        .first(conn)
}

/// Canonicalise a serial number: trim surrounding whitespace and treat an
/// empty / whitespace-only value as "no serial" (`None`). Storing "no serial"
/// as NULL — never `""` — is what lets the partial unique index
/// `idx_asset_serial_unique` exempt serial-less assets: Postgres treats each
/// NULL as distinct, but `''` is a real value, so two empty-string serials in a
/// workspace collide. The DB index also excludes blanks as a backstop, but
/// normalising here keeps the data model clean at the source. See issue #24.
fn normalize_serial(serial: Option<String>) -> Option<String> {
    serial
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// A whitespace-only value is no value: `None`, so the column is cleared.
fn blank_is_null(value: Option<String>) -> Option<String> {
    value.filter(|v| !v.trim().is_empty())
}

pub fn create_device(conn: &mut DbConnection, new_device: NewAsset) -> QueryResult<Asset> {
    create_device_linked(conn, new_device, None)
}

/// [`create_device`], linked to the catalog model `model_id` when given.
/// The asset is created with the link, so one `asset.created` carries it.
pub fn create_device_linked(
    conn: &mut DbConnection,
    new_device: NewAsset,
    model_id: Option<i32>,
) -> QueryResult<Asset> {
    insert_device(conn, new_device, model_id, None)
}

/// [`create_device_linked`] in `status`, and named status `status_id`
/// inside it, rather than the column default. Only
/// [`asset_lifecycle::create`](crate::repository::asset_lifecycle::create)
/// calls it, once the status rules let an asset start there.
pub(crate) fn create_device_in(
    conn: &mut DbConnection,
    new_device: NewAsset,
    model_id: Option<i32>,
    status: crate::models::AssetStatus,
    status_id: Option<i32>,
) -> QueryResult<Asset> {
    insert_device(conn, new_device, model_id, Some((status, status_id)))
}

fn insert_device(
    conn: &mut DbConnection,
    mut new_device: NewAsset,
    model_id: Option<i32>,
    status: Option<(crate::models::AssetStatus, Option<i32>)>,
) -> QueryResult<Asset> {
    new_device.serial_number = normalize_serial(new_device.serial_number);
    // Wrap the INSERT + sync emit in a single transaction so a
    // crash between the two never leaves the row inserted
    // without a corresponding sync_actions event.
    // emit::record fires inside emit_asset_event.
    conn.transaction::<Asset, Error, _>(|conn| {
        let mut device: Asset = match status {
            Some((status, status_id)) => diesel::insert_into(assets::table)
                .values((
                    &new_device,
                    assets::status.eq(status.as_str()),
                    assets::status_id.eq(status_id),
                ))
                .get_result(conn)?,
            None => diesel::insert_into(assets::table)
                .values(&new_device)
                .get_result(conn)?,
        };
        if let Some(model_id) = model_id {
            device = diesel::update(assets::table.find(device.id))
                .set(assets::model_id.eq(model_id))
                .get_result(conn)?;
        }
        emit_asset_event(conn, &device, SyncOp::Insert, "asset.created")?;
        Ok(device)
    })
}

pub fn update_device(
    conn: &mut DbConnection,
    device_id: i32,
    device_update: AssetUpdate,
) -> QueryResult<Asset> {
    let mut update = device_update;
    // Same canonicalisation as create: a blank serial means "no serial", so it
    // clears the column (NULL, never `""`, which would collide on the unique
    // index; see issue #24). Blank location, notes and asset tag clear too.
    update.serial_number = update.serial_number.map(normalize_serial);
    update.location = update.location.map(blank_is_null);
    update.notes = update.notes.map(blank_is_null);
    update.asset_tag = update.asset_tag.map(blank_is_null);
    update.updated_at = Some(Utc::now().naive_utc());

    // emit::record fires inside emit_asset_event.
    conn.transaction::<Asset, Error, _>(|conn| {
        let device: Asset = diesel::update(assets::table.find(device_id))
            .set(&update)
            .get_result(conn)?;
        emit_asset_event(conn, &device, SyncOp::Update, "asset.updated")?;
        Ok(device)
    })
}

/// Set a stock-tracked asset's on-hand `quantity` and send `asset.updated`, so
/// every open client shows the new count. The usage and audit ledgers call it
/// inside the transaction that writes their row.
pub fn set_quantity(
    conn: &mut DbConnection,
    asset_id: i32,
    quantity: &bigdecimal::BigDecimal,
) -> QueryResult<Asset> {
    // emit::record fires inside emit_asset_event.
    conn.transaction::<Asset, Error, _>(|conn| {
        let device: Asset = diesel::update(assets::table.find(asset_id))
            .set(assets::quantity.eq(quantity))
            .get_result(conn)?;
        emit_asset_event(conn, &device, SyncOp::Update, "asset.updated")?;
        Ok(device)
    })
}

/// Clear `user_uuid`, an account being purged, from every asset that names
/// it: its user, its manager, its creator, and the person attributes its
/// kind declares (`user-uuid`, alone or in a list). Each asset whose synced
/// row changed (user, manager or attributes) gets `asset.updated` in its own
/// workspace.
/// Called by [`purge_user`](crate::repository::users::purge_user) on a bypass
/// connection, which sees every workspace's assets. Puts the caller's pin
/// back. Returns the number of assets whose synced row changed.
pub fn clear_purged_person_from_assets(
    conn: &mut DbConnection,
    user_uuid: &Uuid,
) -> QueryResult<usize> {
    use std::collections::{BTreeMap, BTreeSet};

    // emit::record fires inside emit_asset_event, once per changed asset.
    conn.transaction::<usize, Error, _>(|conn| {
        let as_user: Vec<(i32, i32)> =
            diesel::update(assets::table.filter(assets::primary_user_uuid.eq(user_uuid)))
                .set(assets::primary_user_uuid.eq::<Option<Uuid>>(None))
                .returning((assets::workspace_id, assets::id))
                .get_results(conn)?;
        // The key sets it NULL on its own when the user row goes, unseen by
        // clients; clearing it here lets the event below carry it.
        let as_manager: Vec<(i32, i32)> =
            diesel::update(assets::table.filter(assets::managed_by_user_uuid.eq(user_uuid)))
                .set(assets::managed_by_user_uuid.eq::<Option<Uuid>>(None))
                .returning((assets::workspace_id, assets::id))
                .get_results(conn)?;
        // Not in the asset's sync row.
        diesel::update(assets::table.filter(assets::created_by.eq(user_uuid)))
            .set(assets::created_by.eq::<Option<Uuid>>(None))
            .execute(conn)?;

        let mut changed: BTreeMap<i32, BTreeSet<i32>> = BTreeMap::new();
        for (workspace_id, asset_id) in as_user.into_iter().chain(as_manager) {
            changed.entry(workspace_id).or_default().insert(asset_id);
        }
        for (workspace_id, asset_id) in clear_person_attributes(conn, user_uuid)? {
            changed.entry(workspace_id).or_default().insert(asset_id);
        }
        let mut count = 0;
        for (workspace_id, ids) in changed {
            crate::sync::session::with_workspace_pinned(conn, workspace_id, |conn| {
                let rows: Vec<Asset> = assets::table
                    .filter(assets::id.eq_any(ids.iter().copied().collect::<Vec<_>>()))
                    .load(conn)?;
                for device in &rows {
                    emit_asset_event(conn, device, SyncOp::Update, "asset.updated")?;
                }
                count += rows.len();
                Ok::<_, Error>(())
            })?;
        }
        Ok(count)
    })
}

/// Remove `user_uuid` from the person attributes of every asset holding it,
/// each workspace read under its own pin so its kinds say which keys name a
/// person. Returns `(workspace, asset)` for each asset changed.
fn clear_person_attributes(
    conn: &mut DbConnection,
    user_uuid: &Uuid,
) -> QueryResult<Vec<(i32, i32)>> {
    use crate::services::custom_fields::references::{target_of, Target};
    use std::collections::BTreeMap;

    // A cheap match first, in either spelling of the UUID and any case;
    // the kinds decide what is a reference, by the UUID it parses to.
    let spellings = vec![
        format!("%{}%", user_uuid.hyphenated()),
        format!("%{}%", user_uuid.simple()),
    ];
    let is_person = |v: &serde_json::Value| {
        v.as_str()
            .and_then(|s| Uuid::parse_str(s).ok())
            .is_some_and(|u| u == *user_uuid)
    };
    let held: Vec<(i32, i32, String, serde_json::Value)> = assets::table
        .filter(
            diesel::dsl::sql::<diesel::sql_types::Bool>("lower(attributes::text) LIKE ANY(")
                .bind::<diesel::sql_types::Array<diesel::sql_types::Text>, _>(spellings)
                .sql(")"),
        )
        .select((
            assets::workspace_id,
            assets::id,
            assets::kind,
            assets::attributes,
        ))
        .load(conn)?;
    let mut by_workspace: BTreeMap<i32, Vec<(i32, String, serde_json::Value)>> = BTreeMap::new();
    for (workspace_id, id, kind, attributes) in held {
        by_workspace
            .entry(workspace_id)
            .or_default()
            .push((id, kind, attributes));
    }
    let mut changed = Vec::new();
    for (workspace_id, rows) in by_workspace {
        crate::sync::session::with_workspace_pinned(conn, workspace_id, |conn| {
            let kinds = crate::repository::asset_kinds::list_kinds(conn)?;
            for (id, kind, mut attributes) in rows {
                let Some(props) = kinds
                    .iter()
                    .find(|k| k.workspace_id == workspace_id && k.slug == kind)
                    .and_then(|k| k.attribute_schema.get("properties"))
                    .and_then(serde_json::Value::as_object)
                else {
                    continue;
                };
                let Some(map) = attributes.as_object_mut() else {
                    continue;
                };
                let mut touched = false;
                for (key, prop) in props {
                    if target_of(prop) != Some(Target::User) {
                        continue;
                    }
                    match map.get_mut(key) {
                        Some(v @ serde_json::Value::String(_)) if is_person(v) => {
                            map.remove(key);
                            touched = true;
                        }
                        Some(serde_json::Value::Array(items)) => {
                            let before = items.len();
                            items.retain(|item| !is_person(item));
                            touched |= items.len() != before;
                        }
                        _ => {}
                    }
                }
                if touched {
                    // The caller sends asset.updated for each asset changed here.
                    diesel::update(assets::table.find(id))
                        .set(assets::attributes.eq(&attributes))
                        .execute(conn)?;
                    changed.push((workspace_id, id));
                }
            }
            Ok::<_, Error>(())
        })?;
    }
    Ok(changed)
}

pub fn delete_device(
    conn: &mut DbConnection,
    device_id: i32,
    observer: Option<&dyn AssetDeletedObserver>,
) -> QueryResult<usize> {
    // emit::record fires inside emit_asset_event.
    let count = conn.transaction::<usize, Error, _>(|conn| {
        // Capture the row before deletion so the sync payload can
        // carry the final state to subscribers that joined after
        // the row was already gone from `assets`.
        // Locked, so the records read below are the ones the delete takes.
        let device: Option<Asset> = assets::table
            .find(device_id)
            .for_update()
            .first(conn)
            .optional()?;
        // The asset's records go by cascade; each still gets its delete
        // event, before the asset's own.
        if device.is_some() {
            crate::repository::asset_records::emit_deleted_for_asset(conn, device_id)?;
        }
        let removed = diesel::delete(assets::table.find(device_id)).execute(conn)?;
        if removed > 0 {
            if let Some(device) = device.as_ref() {
                emit_asset_event(conn, device, SyncOp::Delete, "asset.deleted")?;
            }
        }
        Ok(removed)
    })?;
    if count > 0 {
        if let Some(observer) = observer {
            observer.device_deleted(device_id);
        }
    }
    Ok(count)
}

pub fn get_devices_for_user(conn: &mut DbConnection, user_uuid: &Uuid) -> QueryResult<Vec<Asset>> {
    use crate::schema::assets::dsl::*;

    assets
        .filter(primary_user_uuid.eq(user_uuid))
        .order(name.asc())
        .load(conn)
}

pub fn get_paginated_devices_excluding_ids(
    conn: &mut DbConnection,
    page: i64,
    page_size: i64,
    search: Option<&str>,
    exclude_ids: &[i32],
    sight: &AssetSight,
) -> QueryResult<(Vec<Asset>, i64)> {
    let mut count_query = apply_device_filters(
        sight.narrow(assets::table.into_boxed()),
        search,
        None,
        None,
        None,
        None,
        None,
        false,
        None,
    );
    if !exclude_ids.is_empty() {
        count_query = count_query.filter(assets::id.ne_all(exclude_ids));
    }
    let total_count = count_query.count().get_result::<i64>(conn)?;

    let mut data_query = apply_device_filters(
        sight.narrow(assets::table.into_boxed()),
        search,
        None,
        None,
        None,
        None,
        None,
        false,
        None,
    );
    if !exclude_ids.is_empty() {
        data_query = data_query.filter(assets::id.ne_all(exclude_ids));
    }
    let results = data_query
        .order(assets::name.asc())
        .limit(page_size)
        .offset((page - 1) * page_size)
        .load(conn)?;

    Ok((results, total_count))
}

/// Map a batch of Entra device IDs (now attribute keys, not
/// columns) to local asset ids. Returns `(entra_id, asset_id)`
/// pairs for the pinned workspace's rows whose
/// `attributes->>'entra_device_id'` is in the set. The Intune sync
/// uses this to resolve group memberships against the local roster.
// sync-audit-only: read-only lookup used by Intune sync to map external IDs to local asset IDs
pub fn get_devices_by_entra_ids(
    conn: &mut DbConnection,
    entra_ids: &[&str],
) -> QueryResult<Vec<(String, i32)>> {
    use diesel::sql_types::{Array, Text};
    let owned: Vec<String> = entra_ids.iter().map(|s| s.to_string()).collect();
    diesel::sql_query(
        "SELECT attributes->>'entra_device_id' AS entra_id, id \
         FROM assets \
         WHERE attributes->>'entra_device_id' = ANY($1) \
           AND workspace_id = NULLIF(current_setting('app.workspace_id', true), '')::int",
    )
    .bind::<Array<Text>, _>(owned)
    .load::<EntraIdRow>(conn)
    .map(|rows| rows.into_iter().map(|r| (r.entra_id, r.id)).collect())
}

#[derive(diesel::QueryableByName)]
struct EntraIdRow {
    #[diesel(sql_type = diesel::sql_types::Text)]
    entra_id: String,
    #[diesel(sql_type = diesel::sql_types::Int4)]
    id: i32,
}

/// Batch-load the pinned workspace's device rows whose `attributes->>{attr}`
/// is in `values`, keyed by that attribute value. `attr` is a fixed internal
/// key (`entra_device_id` / `microsoft_device_id`), never caller input.
fn devices_by_attr(
    conn: &mut DbConnection,
    attr: &str,
    values: &[&str],
) -> QueryResult<std::collections::HashMap<String, Asset>> {
    use diesel::sql_types::{Array, Bool, Text};
    let owned: Vec<String> = values.iter().map(|s| s.to_string()).collect();
    let predicate = format!("attributes->>'{attr}' = ANY(");
    let rows: Vec<Asset> = assets::table
        .filter(assets::workspace_id.eq(pinned_workspace()))
        .filter(
            diesel::dsl::sql::<Bool>(&predicate)
                .bind::<Array<Text>, _>(owned)
                .sql(")"),
        )
        .load(conn)?;
    let mut map = std::collections::HashMap::new();
    for asset in rows {
        if let Some(key) = asset
            .attributes
            .get(attr)
            .and_then(|v| v.as_str())
            .map(str::to_string)
        {
            map.insert(key, asset);
        }
    }
    Ok(map)
}

/// Batched full-row `get_device_by_entra_id`, keyed by Entra Object ID.
pub fn get_devices_by_entra_ids_full(
    conn: &mut DbConnection,
    entra_ids: &[&str],
) -> QueryResult<std::collections::HashMap<String, Asset>> {
    devices_by_attr(conn, "entra_device_id", entra_ids)
}

/// Batched full-row `get_device_by_microsoft_id`, keyed by Azure AD device ID.
pub fn get_devices_by_microsoft_ids_full(
    conn: &mut DbConnection,
    microsoft_ids: &[&str],
) -> QueryResult<std::collections::HashMap<String, Asset>> {
    devices_by_attr(conn, "microsoft_device_id", microsoft_ids)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::NewAsset;
    use crate::test_helpers::{setup_test_connection, TestFixtures};

    fn minimal_device(name: &str) -> NewAsset {
        NewAsset {
            name: name.to_string(),
            serial_number: None,
            manufacturer: None,
            model: None,
            location: None,
            notes: None,
            primary_user_uuid: None,
            purchase_date: None,
            asset_tag: None,
            kind: "device".to_string(),
            attributes: serde_json::json!({}),
            quantity: None,
            unit: None,
            external_sync_source: None,
            low_stock_threshold: None,
            created_by: None,
            purchase_cost_minor: None,
            purchase_cost_currency: None,
        }
    }

    #[test]
    fn create_and_get_device() {
        let mut conn = setup_test_connection();
        let dev = create_device(&mut conn, minimal_device("TestDev")).unwrap();

        let fetched = get_device_by_id(&mut conn, dev.id).unwrap();
        assert_eq!(fetched.name, "TestDev");
    }

    #[test]
    fn devices_by_entra_and_microsoft_id_batches() {
        let mut conn = setup_test_connection();
        let mut d1 = minimal_device("Entra1");
        d1.attributes = serde_json::json!({ "entra_device_id": "e-1" });
        let a1 = create_device(&mut conn, d1).unwrap();

        let mut d2 = minimal_device("Ms1");
        d2.attributes = serde_json::json!({ "microsoft_device_id": "m-2" });
        let a2 = create_device(&mut conn, d2).unwrap();

        let by_entra = get_devices_by_entra_ids_full(&mut conn, &["e-1", "missing"]).unwrap();
        assert_eq!(by_entra.get("e-1").map(|a| a.id), Some(a1.id));
        assert!(!by_entra.contains_key("missing"));

        let by_ms = get_devices_by_microsoft_ids_full(&mut conn, &["m-2"]).unwrap();
        assert_eq!(by_ms.get("m-2").map(|a| a.id), Some(a2.id));
    }

    #[test]
    fn normalize_serial_blanks_become_none() {
        assert_eq!(normalize_serial(None), None);
        assert_eq!(normalize_serial(Some(String::new())), None);
        assert_eq!(normalize_serial(Some("   ".into())), None);
        assert_eq!(
            normalize_serial(Some("  SN-1  ".into())),
            Some("SN-1".to_string())
        );
        assert_eq!(
            normalize_serial(Some("SN-2".into())),
            Some("SN-2".to_string())
        );
    }

    #[test]
    fn blank_serials_do_not_collide_but_real_ones_still_do() {
        let mut conn = setup_test_connection();
        // Issue #24: two assets with no serial (empty / whitespace-only) must
        // both create — normalised to NULL, which the partial unique index
        // exempts. Before the fix the second collided on idx_asset_serial_unique.
        let a = NewAsset {
            serial_number: Some(String::new()),
            ..minimal_device("Blank A")
        };
        let b = NewAsset {
            serial_number: Some("   ".into()),
            ..minimal_device("Blank B")
        };
        let a = create_device(&mut conn, a).unwrap();
        let b = create_device(&mut conn, b).unwrap();
        assert_eq!(a.serial_number, None, "a blank serial is stored as NULL");
        assert_eq!(b.serial_number, None);

        // A real serial is still unique per workspace, and two serials that
        // differ only by surrounding whitespace are the same after trimming.
        create_device(
            &mut conn,
            NewAsset {
                serial_number: Some("SN-DUP".into()),
                ..minimal_device("Real 1")
            },
        )
        .unwrap();
        let dup = create_device(
            &mut conn,
            NewAsset {
                serial_number: Some(" SN-DUP ".into()),
                ..minimal_device("Real 2")
            },
        );
        assert!(
            dup.is_err(),
            "a duplicate non-blank serial (after trim) must still collide"
        );
    }

    #[test]
    fn get_all_devices_test() {
        let mut conn = setup_test_connection();
        let d1 = create_device(&mut conn, minimal_device("Dev1")).unwrap();
        let d2 = create_device(&mut conn, minimal_device("Dev2")).unwrap();

        let all = get_all_devices(&mut conn).unwrap();
        let ids: Vec<i32> = all.iter().map(|d| d.id).collect();
        assert!(ids.contains(&d1.id));
        assert!(ids.contains(&d2.id));
    }

    #[test]
    fn update_device_test() {
        let mut conn = setup_test_connection();
        let dev = create_device(&mut conn, minimal_device("OldName")).unwrap();

        let upd = AssetUpdate {
            name: Some("NewName".to_string()),
            ..Default::default()
        };

        let updated = update_device(&mut conn, dev.id, upd).unwrap();
        assert_eq!(updated.name, "NewName");
    }

    /// Parse a PUT body the way the handler does.
    fn body(json: serde_json::Value) -> AssetUpdate {
        serde_json::from_value(json).unwrap()
    }

    #[test]
    fn update_leaves_absent_fields_and_clears_null_ones() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "Holder", "user");
        let dev = create_device(&mut conn, minimal_device("Clearable")).unwrap();
        let set = body(serde_json::json!({
            "serial_number": "SN-CLEAR-1",
            "location": "Level 3",
            "notes": "Spare charger in drawer",
            "primary_user_uuid": user.uuid,
            "managed_by_user_uuid": user.uuid,
            "purchase_date": "2026-01-15",
            "asset_tag": "TAG-1",
        }));
        update_device(&mut conn, dev.id, set).unwrap();

        // Absent keys leave every column alone.
        let kept = update_device(
            &mut conn,
            dev.id,
            body(serde_json::json!({ "name": "Renamed" })),
        )
        .unwrap();
        assert_eq!(kept.name, "Renamed");
        assert_eq!(kept.serial_number.as_deref(), Some("SN-CLEAR-1"));
        assert_eq!(kept.location.as_deref(), Some("Level 3"));
        assert_eq!(kept.notes.as_deref(), Some("Spare charger in drawer"));
        assert_eq!(kept.primary_user_uuid, Some(user.uuid));
        assert_eq!(kept.managed_by_user_uuid, Some(user.uuid));
        assert!(kept.purchase_date.is_some());
        assert_eq!(kept.asset_tag.as_deref(), Some("TAG-1"));

        // Explicit nulls clear them.
        let cleared = update_device(
            &mut conn,
            dev.id,
            body(serde_json::json!({
                "serial_number": null,
                "location": null,
                "notes": null,
                "primary_user_uuid": null,
                "managed_by_user_uuid": null,
                "purchase_date": null,
                "asset_tag": null,
            })),
        )
        .unwrap();
        assert_eq!(cleared.name, "Renamed");
        assert!(cleared.serial_number.is_none());
        assert!(cleared.location.is_none());
        assert!(cleared.notes.is_none());
        assert!(cleared.primary_user_uuid.is_none());
        assert!(cleared.managed_by_user_uuid.is_none());
        assert!(cleared.purchase_date.is_none());
        assert!(cleared.asset_tag.is_none());
    }

    #[test]
    fn blank_text_clears_to_null() {
        let mut conn = setup_test_connection();
        let dev = create_device(&mut conn, minimal_device("Blanked")).unwrap();
        update_device(
            &mut conn,
            dev.id,
            body(serde_json::json!({ "serial_number": "SN-BLANK-1", "location": "Desk", "asset_tag": "T-2" })),
        )
        .unwrap();
        let blanked = update_device(
            &mut conn,
            dev.id,
            body(serde_json::json!({ "serial_number": "  ", "location": "", "asset_tag": " " })),
        )
        .unwrap();
        assert!(
            blanked.serial_number.is_none(),
            "blank serial is NULL, never ''"
        );
        assert!(blanked.location.is_none());
        assert!(blanked.asset_tag.is_none());
    }

    #[test]
    fn delete_device_test() {
        let mut conn = setup_test_connection();
        let dev = create_device(&mut conn, minimal_device("Gone")).unwrap();

        let count = delete_device(&mut conn, dev.id, None).unwrap();
        assert_eq!(count, 1);

        let result = get_device_by_id(&mut conn, dev.id);
        assert!(result.is_err());
    }
}
