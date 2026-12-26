import type { WorkflowStateCategory } from './workflow';

/** Compact group reference. Shared shape for both the directory groups an
 *  asset is synced into (`Asset.groups`) and the native asset groups it is
 *  classified under (`Asset.asset_groups`). */
export interface AssetGroup {
  id: number;
  uuid: string;
  name: string;
  color?: string | null;
}

export interface AssetMedia {
  id: number;
  asset_id: number;
  url: string;
  thumbnail_url?: string | null;
  name: string;
  file_size?: number | null;
  mime_type?: string | null;
  kind: string;
  sort_order: number;
  caption?: string | null;
  uploaded_by?: string | null;
  created_at: string;
  /** The asset record the file belongs to, if any. Staff only: a record's
   *  files are left out of what anyone else sees. */
  record_id?: number | null;
}

/** Asset row as the REST + sync surfaces ship it. IT-flavoured
 *  fields (hostname, OS, warranty, Microsoft Graph IDs etc.)
 *  live inside `attributes` after Pass B. The legacy top-level
 *  `intune_device_id` / `entra_device_id` / `warranty_status`
 *  / etc. are gone; read them via `attributes['hostname']`. */
export interface Asset {
  id: number;
  name: string;
  kind: string;
  attributes: Record<string, unknown>;
  serial_number: string;
  model: string;
  manufacturer?: string | null;
  location?: string | null;
  /** Free-text notes. Staff only: absent for anyone else. */
  notes?: string | null;
  /** Lifecycle state. One of `AssetStatus`; defaults to
   *  `in_service`. Changed via the lifecycle transition endpoint,
   *  not a plain asset edit. */
  status: string;
  /** The workspace's named status inside `status` (`AssetNamedStatus.id`);
   *  null or absent is the plain category, which reads as the category's
   *  default named status when the workspace has one. */
  status_id?: number | null;
  primary_user_uuid?: string | null;
  /** The accountable "managed by" custodian, distinct from
   *  primary_user_uuid (the "used by" holder). */
  managed_by_user_uuid?: string | null;
  created_at: string;
  updated_at: string;
  purchase_date?: string | null;
  /** What was paid for the asset; on a stock-tracked asset (`quantity`
   *  set) the cost of one unit. Staff only: absent for anyone else. Written
   *  as `{ amount, currency? }`, the workspace currency filling the code. */
  purchase_cost?: AssetRecordCost | null;
  asset_tag?: string | null;
  /** Where the asset is: a site (`Site.id`) and a location inside it. Null
   *  when nowhere is recorded, or for a viewer who can't see the site (who
   *  then gets no `location` text either). Moved through the move ledger,
   *  never a plain asset edit. */
  site_id?: number | null;
  location_id?: number | null;
  /** Where the asset usually lives, likewise. */
  home_site_id?: number | null;
  home_location_id?: number | null;
  /** Whose equipment it is (`Client.id`), set by hand and never from where
   *  it stands. Null for the workspace's own, or for a viewer who can't see
   *  the asset's site. */
  client_id?: number | null;
  /** BigDecimal-as-string. NUMERIC(12,3) on the backend. */
  quantity?: string | null;
  unit?: string | null;
  /** `'intune'` / `'entra'` when sync-owned; null otherwise. */
  external_sync_source?: string | null;
  /** BigDecimal-as-string. Optional low-stock threshold; when
   *  set and `quantity` is at or below this value, the asset is
   *  rendered as low-stock in the UI. */
  low_stock_threshold?: string | null;
  is_editable: boolean;
  /** Linked catalog model (asset_models row), or null/absent for a
   *  model-less asset. The manufacturer/model columns above hold the
   *  stamped snapshot regardless. */
  model_id?: number | null;
  // Joined enrichments from the REST endpoint
  primary_user?: {
    uuid: string;
    name: string;
    /** Absent for someone else when the viewer is a requester-role member. */
    email?: string;
    role?: string;
    avatar_url?: string | null;
    avatar_thumb?: string | null;
    /** Set when the person was erased; `name` is then empty. */
    erased_at?: string | null;
  } | null;
  /** Directory-group memberships (Intune/Entra-synced or manual). */
  groups?: AssetGroup[];
  /** Native asset groups (workspace-local classification). */
  asset_groups?: AssetGroup[];
  /** The open loan, or null when the asset isn't out. Set on paginated list
   *  rows (`/assets/paginated`, `assets.query`); absent elsewhere. */
  current_loan?: AssetCurrentLoan | null;
  /** The newest lifecycle event, or null when there is none. Set on
   *  paginated list rows; absent elsewhere. */
  latest_lifecycle?: AssetLatestLifecycle | null;
}

/** An asset's open loan as a list row carries it. */
export interface AssetCurrentLoan {
  /** Null once the borrower's account is gone; the loan stays. */
  borrower_user_uuid: string | null;
  /** The borrower's display name in this workspace; null with the uuid. */
  borrower_name: string | null;
  loaned_at: string;
  /** Due-back calendar date (`YYYY-MM-DD`), or null for an open-ended loan. */
  due_back: string | null;
}

/** An asset's newest lifecycle event as a list row carries it. `reason` and
 *  `actor_*` are staff only: null for anyone else. */
export interface AssetLatestLifecycle {
  from_status: string | null;
  to_status: string;
  reason: string | null;
  occurred_at: string;
  actor_uuid: string | null;
  actor_name: string | null;
}

/** Canonical asset lifecycle states. Mirrors the backend
 *  `models::AssetStatus`; the list is fixed in code (statuses carry
 *  behaviour, so they are not per-workspace config). */
export type AssetStatus =
  | 'in_service'
  | 'in_stock'
  | 'on_order'
  | 'in_transit'
  | 'in_repair'
  | 'on_loan'
  | 'retired'
  | 'lost'
  | 'disposed';

export const ASSET_STATUSES: AssetStatus[] = [
  'in_service',
  'in_stock',
  'on_order',
  'in_transit',
  'in_repair',
  'on_loan',
  'retired',
  'lost',
  'disposed',
];

/** One row of an asset's append-only lifecycle log. `metadata`
 *  carries state-specific fields (repair vendor/RMA/offsite, loan
 *  recipient/due-back) so new workflows need no schema change.
 *  `reason`, `ticket_id`, `actor_uuid` and `metadata` are staff only:
 *  null (metadata `{}`) for anyone else. */
export interface AssetLifecycleEvent {
  id: number;
  asset_id: number;
  from_status?: string | null;
  to_status: string;
  /** The named statuses inside `from_status` and `to_status`; null is the
   *  plain category. A change of named status within one category has the
   *  same `from_status` and `to_status`. */
  from_status_id?: number | null;
  to_status_id?: number | null;
  reason?: string | null;
  ticket_id?: number | null;
  metadata: Record<string, unknown>;
  actor_uuid?: string | null;
  occurred_at: string;
}

/** An asset's disposal record. `itad_vendor`, `notes`, `certificate_file_id`
 *  and `actor_uuid` are staff only: null for anyone else. */
export interface AssetDisposal {
  id: number;
  asset_id: number;
  lifecycle_event_id: number | null;
  /** NIST SP 800-88 category: clear | purge | destroy | none. */
  sanitization_method: string;
  data_bearing: boolean;
  certificate_file_id: number | null;
  itad_vendor: string | null;
  notes: string | null;
  actor_uuid: string | null;
  occurred_at: string;
}

/** A device loan: an asset in a borrower's custody for a span. Active while
 * `returned_at` is null; overdue while active and `due_back` is in the past. */
export interface AssetLoan {
  id: number;
  asset_id: number;
  /** Null once the borrower's account is purged; the loan stays. */
  borrower_user_uuid: string | null;
  loaned_at: string;
  due_back?: string | null;
  returned_at?: string | null;
  ticket_id?: number | null;
  notes?: string | null;
  actor_uuid?: string | null;
  returned_by_uuid?: string | null;
  /** The named status the return puts back, inside the status the loan
   *  left. */
  status_id_before?: number | null;
}

/** A manufacturer (make) in the asset model catalog. */
export interface Manufacturer {
  id: number;
  name: string;
  created_at: string;
  updated_at: string;
  created_by?: string | null;
}

/** An asset model ("device type"): a real make+model assets are stamped
 *  from. Belongs to a manufacturer, carries a kind + default specs. */
export interface AssetModel {
  id: number;
  manufacturer_id: number;
  name: string;
  kind: string;
  part_number?: string | null;
  default_attributes: Record<string, unknown>;
  notes?: string | null;
  created_at: string;
  updated_at: string;
  created_by?: string | null;
}

/** Wire shape for POST /assets (create) and the wider parts
 *  of PUT /assets/:id. IT-flavoured fields go in `attributes`
 *  now; this DTO mirrors the universal columns plus the
 *  kind/attributes pair. */
export interface AssetFormData {
  name: string;
  serial_number?: string;
  model?: string;
  manufacturer?: string | null;
  location?: string | null;
  primary_user_uuid?: string | null;
  purchase_date?: string | null;
  asset_tag?: string | null;
  kind?: string;
  attributes?: Record<string, unknown>;
  quantity?: string | null;
  unit?: string | null;
  low_stock_threshold?: string | null;
}

/** What an outcome means, whatever a record type calls it. */
export type AssetRecordOutcomeCategory = 'done' | 'not_done' | 'no_fault' | 'replaced';

/** One of a record type's outcomes. `label` is absent on a built-in outcome
 *  nobody renamed: show `asset-record-outcome-<type slug>-<key>`. */
export interface AssetRecordOutcome {
  key: string;
  category: AssetRecordOutcomeCategory;
  label?: string | null;
}

/** The fields every record type shares. */
export type AssetRecordCoreField =
  | 'vendor'
  | 'reference'
  | 'cost'
  | 'outcome'
  | 'ticket'
  | 'holder'
  | 'location'
  | 'summary';

/** How a type treats a shared field; absent means optional. */
export type AssetRecordCoreFieldMode = 'hidden' | 'optional' | 'required';

/** A workspace's kind of work on its assets. A built-in type's `label` is
 *  null until someone renames it: show `asset-record-type-<slug>`. */
export interface AssetRecordType {
  id: number;
  slug: string;
  label: string | null;
  description: string | null;
  icon: string | null;
  color: string | null;
  /** The type's own fields, in the custom-fields schema subset. */
  field_schema: Record<string, unknown>;
  /** `field_schema`'s property names in display order. */
  field_order: string[];
  core_fields: Partial<Record<AssetRecordCoreField, AssetRecordCoreFieldMode>>;
  outcomes: AssetRecordOutcome[];
  /** Asset kind slugs offered this type; null for every kind. */
  applies_to_kinds: string[] | null;
  /** The asset status whose transition opens a record of this type. */
  opens_with_status: string | null;
  is_builtin: boolean;
  sort_order: number;
  archived_at: string | null;
  created_at: string;
  updated_at: string;
  created_by: string | null;
}

/** A record type as the admin list gives it. */
export interface AdminAssetRecordType extends AssetRecordType {
  record_count: number;
}

/** The record form's list of types, and the currency its cost field
 *  offers: the workspace currency, else the default locale's suggestion. */
export interface AssetRecordTypeList {
  types: AssetRecordType[];
  currency: string | null;
  suggested_currency: string | null;
  /** The workspace timezone, which a timed record's day is read in. */
  timezone?: string | null;
}

/** A built-in record type, and whether the workspace has added it (an
 *  archived one counts). */
export interface AssetRecordCatalogueEntry {
  slug: string;
  icon: string;
  sort_order: number;
  opens_with_status: string | null;
  field_schema: Record<string, unknown>;
  field_order: string[];
  core_fields: Partial<Record<AssetRecordCoreField, AssetRecordCoreFieldMode>>;
  outcomes: AssetRecordOutcome[];
  added: boolean;
  /** The workspace's type, once added. */
  type: AssetRecordType | null;
}

/** A cost: a decimal amount in its currency, and the same in minor units. */
export interface AssetRecordCost {
  amount: string;
  currency: string;
  amount_minor: number;
}

/** Where a record's holder and location came from. `history`: the move
 *  ledger knew where the asset was that day, and nothing knew who had it. */
export type AssetRecordSnapshotSource = 'entered' | 'loan' | 'current' | 'history' | 'none';

/** Work done on an asset. `occurred_on` is the day of the work;
 *  `recorded_at` and `recorded_by` are when and by whom it was entered.
 *  Staff only. */
export interface AssetRecord {
  id: number;
  asset_id: number;
  record_type_id: number;
  /** The type's slug. */
  record_type: string | null;
  summary: string | null;
  notes: string | null;
  occurred_on: string;
  occurred_at: string | null;
  /** Null while the work is open. */
  completed_on: string | null;
  completed_at: string | null;
  outcome: string | null;
  vendor: string | null;
  performed_by_uuid: string | null;
  reference: string | null;
  cost: AssetRecordCost | null;
  ticket_id: number | null;
  replacement_asset_id: number | null;
  holder_uuid: string | null;
  location: string | null;
  /** Where the asset was on the day of the work, by its move ledger. */
  site_id?: number | null;
  location_id?: number | null;
  snapshot_source: AssetRecordSnapshotSource;
  attributes: Record<string, unknown>;
  plugin_fields: Record<string, unknown>;
  lifecycle_event_id: number | null;
  schedule_id: number | null;
  source: string;
  source_ref: string | null;
  import_job_id: string | null;
  rule_id: number | null;
  recorded_at: string;
  recorded_by: string | null;
  updated_at: string;
  updated_by: string | null;
  version: number;
  files: AssetMedia[];
}

/** Something worth a second look that didn't stop a write. */
export type AssetRecordWarning =
  | { code: 'before_purchase'; purchase_date: string }
  | { code: 'completed_long_after' }
  | { code: 'holder_unknown' };

/** A written record and its warnings. */
export interface AssetRecordWrite {
  record: AssetRecord;
  warnings: AssetRecordWarning[];
}

/** Counts and costs for some of an asset's records. Costs are summed per
 *  currency and never converted, largest first. */
export interface AssetRecordTotals {
  count: number;
  /** `amount` is null for a code the server can't format. */
  costs: { currency: string; amount: string | null; amount_minor: number }[];
}

/** What an asset's records add up to. `count`, `costs` and `by_type` take
 *  every record; `by_year` (by the year of `occurred_on`) completed ones
 *  only, since open work is pinned above the years. */
export interface AssetRecordSummary extends AssetRecordTotals {
  /** The day the newest completed work was completed, or null. */
  last_on: string | null;
  open: number;
  by_type: { record_type: string | null; count: number }[];
  by_year: Record<string, AssetRecordTotals>;
}

/** A page of an asset's records, newest work first. */
export interface AssetRecordPage {
  records: AssetRecord[];
  /** Pass as `before` for the next page; null on the last. */
  next_cursor: string | null;
}

/** The parts of an asset the Records list names it by. */
export interface AssetRecordAsset {
  id: number;
  name: string;
  asset_tag: string | null;
}

/** A record in the workspace-wide list, with its asset. `group` is the key
 *  of the group it falls in when the list is grouped. */
export interface AssetRecordListRow extends AssetRecord {
  asset: AssetRecordAsset;
  group?: string;
}

/** A sum in one currency, never converted. `amount` is null for a code the
 *  server can't format. */
export interface AssetRecordCurrencyTotal {
  currency: string;
  amount: string | null;
  amount_minor: number;
}

/** One group of the filtered set and what all of it adds up to. `key` is
 *  the vendor in lower case (empty for work done in house), the type's id,
 *  the asset's id, or the month as YYYY-MM. */
export interface AssetRecordListGroup {
  key: string;
  /** The vendor's most used spelling, for a vendor group. */
  label: string | null;
  count: number;
  open: number;
  totals: AssetRecordCurrencyTotal[];
}

/** A page of the workspace's records. `total`, `open`, `totals` and
 *  `groups` cover every record the filters match, whatever page this is.
 *  `totals` lists other currencies by code, then the workspace currency. */
export interface AssetRecordList {
  records: AssetRecordListRow[];
  total: number;
  open: number;
  totals: AssetRecordCurrencyTotal[];
  /** The workspace currency, else the default locale's suggestion. */
  currency: string | null;
  /** Grouped only, in the order the list shows them. */
  groups: AssetRecordListGroup[] | null;
  /** The axis `groups` are along, so a list held while another axis loads
   *  isn't shown under the new one's labels. */
  group: 'vendor' | 'type' | 'asset' | 'month' | null;
  offset: number;
  /** Pass as `offset` for the next page; null on the last. */
  next_offset: number | null;
}

/** What the Records list's filters offer, over every record. */
export interface AssetRecordFacets {
  /** How many records the workspace has. */
  total: number;
  /** Most used first, under their most used spelling. */
  vendors: { vendor: string; count: number }[];
  /** The assets with the most records first. */
  assets: { asset: AssetRecordAsset; count: number }[];
}

/** Where an asset timeline entry comes from. `record` and `replacement`
 *  are staff only; `field` is workspace admins' only; `move` reaches a
 *  viewer who sees every site it names. */
export type AssetTimelineSource =
  | 'status'
  | 'record'
  | 'replacement'
  | 'loan'
  | 'ticket'
  | 'marker'
  | 'field'
  | 'move'
  | 'standin';

/** Why an asset moved. */
export type AssetMoveReason =
  | 'move'
  | 'standin_start'
  | 'standin_end'
  | 'replacement'
  | 'repair'
  | 'import'
  | 'from_text';

/** One side of a move: the place's ids and its name path when the move was
 *  written. The ids are null once the place is deleted; the label stays. */
export interface AssetMovePlace {
  site_id: number | null;
  location_id: number | null;
  label: string | null;
}

/** One move of an asset between places. `from` and `to` are null for no
 *  recorded place. */
export interface AssetMove {
  id: number;
  asset_id: number;
  from: AssetMovePlace | null;
  to: AssetMovePlace | null;
  occurred_at: string;
  /** The move also made `to` the asset's usual place. */
  sets_home: boolean;
  reason: AssetMoveReason;
  standin_id: number | null;
  ticket_id: number | null;
  record_id: number | null;
  loan_id: number | null;
  note: string | null;
  source: 'manual' | 'api' | 'import' | 'rule' | 'transition';
  recorded_at: string;
  recorded_by: string | null;
}

/** A place as the viewer sees it now: ids and the name path. */
export interface AssetPlaceView {
  site_id: number;
  location_id: number | null;
  label: string;
}

/** Where an asset is and usually lives (`GET /assets/{id}/place`). */
export interface AssetWhereabouts {
  asset_id: number;
  current: AssetPlaceView | null;
  usual: AssetPlaceView | null;
  /** It has a usual place and is somewhere else. */
  away: boolean;
  /** When it reached where it is. */
  since: string | null;
  /** Its latest moves, newest first. */
  moves: AssetMove[];
  /** For staff: the live stand-in span on either side of the asset
   *  (`role` `original`: something stands in for it; `standin`: it stands in
   *  for another). Null when none is live, and for anyone else. */
  standin?: AssetStandinEntry | null;
}

/** Why a stand-in span ended. */
export type AssetStandinEndReason = 'returned' | 'became_replacement' | 'cancelled';

/** An asset a stand-in span names: its name and tag only for a credential
 *  that reads assets. */
export interface AssetStandinAsset {
  id: number;
  name?: string;
  asset_tag?: string | null;
}

/** A stand-in span as a timeline, an asset's place and a place's timeline
 *  give it. */
export interface AssetStandinEntry {
  id: number;
  /** On an asset's timeline and its place: which side the asset is on. */
  role?: 'original' | 'standin';
  original: AssetStandinAsset;
  /** Null for a described item. */
  standin: AssetStandinAsset | null;
  /** The stand-in's name at the start, or the described item's line. Null
   *  for an asset's name to a credential that can't read assets. */
  standin_label: string | null;
  /** A described item, not an asset here ("Rental from Videocraft"). */
  described: boolean;
  /** Where it stood in, by the place's name path at the start. */
  place: { site_id: number; location_id: number | null; label: string | null } | null;
  started_at: string;
  ended_at: string | null;
  end_reason: AssetStandinEndReason | null;
  /** Whole days, to now while live. */
  days: number;
  ticket_id: number | null;
  record_id: number | null;
  loan_id: number | null;
}

/** A stand-in span as its own routes give it (`GET /assets/standins`). */
export interface AssetStandin extends Omit<AssetStandinEntry, 'role'> {
  live: boolean;
  standin_status_before: string | null;
  standin_status_id_before: number | null;
  notes: string | null;
  source: 'manual' | 'api' | 'import' | 'rule' | 'transition';
  started_by: string | null;
  ended_by: string | null;
  recorded_at: string;
}

/** How a changed field's values read. A list reads by its items. */
export type AssetFieldFormat =
  | 'text'
  | 'number'
  | 'boolean'
  | 'date'
  | 'date_time'
  | 'money'
  | 'user'
  | 'asset'
  | 'group'
  | 'kind'
  | 'json';

/** One field a write changed. */
export interface AssetFieldChange {
  /** The column (`location`, `purchase_cost`), or the attribute's key. */
  field: string;
  /** Whether `field` is an attribute key. */
  attribute: boolean;
  /** The attribute's title in its kind, when it has one. */
  label: string | null;
  format: AssetFieldFormat;
  before: unknown;
  after: unknown;
}

/** One write to an asset's fields, from the audit log. A reference that
 *  `names` doesn't name was removed. */
export interface AssetTimelineField {
  changes: AssetFieldChange[];
  names: {
    users: Record<string, string>;
    assets: Record<string, { name: string; asset_tag: string | null }>;
    groups: Record<string, string>;
    kinds: Record<string, string>;
  };
}

/** A ticket linked to the asset, as the timeline shows it. `created_at`,
 *  `closed_at` and `linked_at` are staff only; an API token that can't read
 *  tickets gets the `id` alone. */
export interface AssetTimelineTicket {
  id: number;
  number?: number;
  title?: string;
  state?: { id: number; name: string; category: WorkflowStateCategory } | null;
  created_at?: string;
  closed_at?: string | null;
  /** When the ticket was linked to the asset. */
  linked_at?: string;
}

/** A record naming a replacement asset, on either asset's timeline. */
export interface AssetTimelineReplacement {
  record_id: number;
  /** The record type's slug. */
  record_type: string | null;
  outcome: string | null;
  /** The other asset; null once it is gone. */
  other_asset: { id: number; name: string; asset_tag: string | null } | null;
}

/** A status change, with the disposal on the one that disposed of the
 *  asset and, for staff, the records the transition opened. */
export interface AssetTimelineStatus extends AssetLifecycleEvent {
  disposal: AssetDisposal | null;
  record_ids?: number[];
}

interface AssetTimelineEntryBase {
  /** Unique within the timeline. */
  key: string;
  /** The asset the entry is on: a predecessor's, with
   *  `include_predecessors`. */
  asset_id: number;
  /** The day it happened, in the workspace timezone. */
  day: string;
  /** The moment, when known; null on a date-only entry. */
  at: string | null;
  /** When it was written down. */
  recorded_at: string;
  recorded_by: string | null;
  /** Who did it. */
  actor_uuid: string | null;
}

/** One entry of an asset's timeline: `data` is the row as its own endpoint
 *  gives it to the viewer. */
export type AssetTimelineEntry = AssetTimelineEntryBase &
  (
    | { source: 'status'; data: AssetTimelineStatus }
    | { source: 'record'; data: AssetRecord }
    | {
        source: 'replacement';
        kind: 'replaces' | 'replaced_by';
        data: AssetTimelineReplacement;
      }
    | { source: 'loan'; kind: 'lent' | 'returned'; data: AssetLoan }
    | { source: 'ticket'; data: AssetTimelineTicket }
    | { source: 'marker'; kind: 'purchased' | 'added'; data: Record<string, never> }
    | { source: 'field'; data: AssetTimelineField }
    | { source: 'move'; data: AssetMove }
    | { source: 'standin'; kind: 'started' | 'ended'; data: AssetStandinEntry }
  );

/** A page of an asset's timeline, newest first. */
export interface AssetTimelinePage {
  entries: AssetTimelineEntry[];
  /** Pass as `before` for the next page; null on the last. */
  next_cursor: string | null;
  /** With field changes: the audit log's retention horizon, the furthest
   *  back they can go. A workspace moved by archive has none from before
   *  the move, which the archive doesn't carry. */
  field_history_from?: string;
}
