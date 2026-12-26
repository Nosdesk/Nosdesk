//! Sites CSV importer (location 1.2, P13): sites and the locations inside
//! them, from a spreadsheet or the sites export.
//!
//! A row names one site and, optionally, one location inside it. The site
//! is found by its external reference, else its code, else the name of a
//! live site of the client the row's Client cell names (names are unique
//! per client, so two clients can each have a "Head office"), or of the
//! workspace's own with that cell blank; a row that finds none makes one,
//! for that client. A Client cell names a client by its name or code; one
//! the workspace hasn't got is the row's error, as an import never makes a
//! client (the first client closes unassigned sites to requesters, which
//! is the Clients page's to say). A location is a path from
//! the top of the site ("Level 2 > Comms room", `>` or `›` between levels),
//! or a name under the path in the Parent location column. Each level a
//! path names is found by name under the one above it, or made. So the same
//! file imported again changes nothing.
//!
//! Many rows can name one site: a flat file repeats a site on each of its
//! locations. A blank cell never writes, and a cell that gives a site (or a
//! location's kind) another value than an earlier row of the file gave it
//! is that row's error, so the file can't disagree with itself.
//!
//! Columns: the sites export's (`services::places::export`), less
//! `archived`, plus `parent`, `location` and `location_kind`:
//!   - name            required; for a new site, its name
//!   - code            optional; finds the site, unique in the workspace
//!   - client          optional; the client whose site it is, by name or
//!                     code; blank keeps the site's client
//!   - external_ref    optional; finds the site, its id where it came from
//!   - kind, status (planned | active | closed), street, city, region,
//!     postal_code, country, time_zone, notes
//!   - latitude, longitude   a pin set by hand, both or neither
//!   - residential     yes or no: a home, whose address stays out of sync
//!   - resident        optional; whose home it is, by email: one of the
//!                     workspace's people. Erasing them erases the home
//!   - parent, location, location_kind
//!
//! Every read and write goes through `repository::places` with the system
//! reader: an import is a workspace admin's job over every place. Sites are
//! written as `source = import` naming the job, quietly
//! (`imports::apply`). Nothing here geocodes: a site with an address waits
//! for the geocoder's background job while the workspace's map is on.
//! Imports of sites can't be removed; archive a site from Places.

use std::collections::{BTreeMap, HashMap, HashSet};

use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::{Client, Site, SiteLocation, SiteSource, SiteStatus};
use crate::repository::places::clients;
use crate::repository::places::locations::{self, LocationEdit, LocationInput};
use crate::repository::places::placing::{self, PATH_SEPARATOR};
use crate::repository::places::sites::{self, SiteEdit, SiteInput};
use crate::repository::places::{check_coordinates, PlaceError, PlaceReader, LOCATION_DEPTH_MAX};
use crate::services::location::AddressFields;
use crate::utils::money::{self, DecimalMark};

use super::csv_parser::ParsedCsv;
use super::types::{
    CommitError, Committed, FieldChange, FieldGroup, FieldSpec, ImportContext, ImportType,
    ImportedRecords, Importer, RecordId, RowOutcome, RowPlan, RowResult, ValueType,
};
use super::values::{self, Choice};

/// The template's columns, in order.
pub const HEADERS: &[&str] = &[
    "name",
    "code",
    "client",
    "external_ref",
    "kind",
    "status",
    "street",
    "city",
    "region",
    "postal_code",
    "country",
    "latitude",
    "longitude",
    "time_zone",
    "residential",
    "resident",
    "notes",
    "parent",
    "location",
    "location_kind",
];

/// The site's own fields, as the rows' cells and a site's planned values
/// name them.
const SITE_FIELDS: [&str; 17] = [
    "name",
    "code",
    "client",
    "external_ref",
    "kind",
    "status",
    "street",
    "city",
    "region",
    "postal_code",
    "country",
    "latitude",
    "longitude",
    "time_zone",
    "residential",
    "resident",
    "notes",
];

/// The fields compared ignoring case: what sites, clients and people are
/// found by.
const FOLDED: [&str; 4] = ["name", "code", "client", "resident"];

/// An import is a workspace admin's job over every place.
const READER: PlaceReader = PlaceReader::System;

pub struct SiteImporter;

impl Importer for SiteImporter {
    fn template_headers(&self) -> &'static [&'static str] {
        HEADERS
    }

    fn fields(&self, _conn: &mut DbConnection) -> Result<Vec<FieldSpec>, diesel::result::Error> {
        use FieldGroup::{Core, Links};
        use ValueType::{Boolean, Email, Enum, Number, Text};
        let t = ImportType::Sites;
        Ok(vec![
            FieldSpec::fixed(t, "name", "Name", Core, Text, true),
            FieldSpec::fixed(t, "code", "Code", Core, Text, false),
            FieldSpec::fixed(t, "client", "Client", Core, Text, false),
            FieldSpec::fixed(t, "external_ref", "External reference", Core, Text, false),
            FieldSpec::fixed(t, "kind", "Kind", Core, Text, false),
            FieldSpec::fixed(t, "status", "Status", Core, Enum, false).with_enum(
                [SiteStatus::Planned, SiteStatus::Active, SiteStatus::Closed]
                    .iter()
                    .map(|s| s.as_str().to_string())
                    .collect(),
            ),
            FieldSpec::fixed(t, "street", "Street", Core, Text, false),
            FieldSpec::fixed(t, "city", "City", Core, Text, false),
            FieldSpec::fixed(t, "region", "State or region", Core, Text, false),
            FieldSpec::fixed(t, "postal_code", "Postal code", Core, Text, false),
            FieldSpec::fixed(t, "country", "Country", Core, Text, false),
            FieldSpec::fixed(t, "latitude", "Latitude", Core, Number, false),
            FieldSpec::fixed(t, "longitude", "Longitude", Core, Number, false),
            FieldSpec::fixed(t, "time_zone", "Time zone", Core, Text, false),
            FieldSpec::fixed(t, "residential", "Residential", Core, Boolean, false),
            FieldSpec::fixed(t, "resident", "Resident", Core, Email, false),
            FieldSpec::fixed(t, "notes", "Notes", Core, Text, false),
            FieldSpec::fixed(t, "parent", "Parent location", Links, Text, false),
            FieldSpec::fixed(t, "location", "Location", Links, Text, false),
            FieldSpec::fixed(t, "location_kind", "Location kind", Links, Text, false),
        ])
    }

    fn synonyms(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("site", "name"),
            ("sitename", "name"),
            ("placename", "name"),
            ("sitecode", "code"),
            ("shortcode", "code"),
            ("clientname", "client"),
            ("customer", "client"),
            ("customername", "client"),
            ("tenant", "client"),
            ("organization", "client"),
            ("organisation", "client"),
            ("company", "client"),
            ("externalref", "external_ref"),
            ("externalid", "external_ref"),
            ("id", "external_ref"),
            ("siteid", "external_ref"),
            ("sourceid", "external_ref"),
            ("reference", "external_ref"),
            ("ref", "external_ref"),
            ("type", "kind"),
            ("sitetype", "kind"),
            ("sitekind", "kind"),
            ("sitestatus", "status"),
            ("address", "street"),
            ("streetaddress", "street"),
            ("address1", "street"),
            ("addressline1", "street"),
            ("physicaladdress", "street"),
            ("suburb", "city"),
            ("town", "city"),
            ("locality", "city"),
            ("state", "region"),
            ("province", "region"),
            ("county", "region"),
            ("postcode", "postal_code"),
            ("zip", "postal_code"),
            ("zipcode", "postal_code"),
            ("lat", "latitude"),
            ("lng", "longitude"),
            ("lon", "longitude"),
            ("long", "longitude"),
            ("tz", "time_zone"),
            ("home", "residential"),
            ("ishome", "residential"),
            ("residentemail", "resident"),
            ("occupant", "resident"),
            ("homeof", "resident"),
            ("comments", "notes"),
            ("comment", "notes"),
            ("description", "notes"),
            ("accessnotes", "notes"),
            ("parentlocation", "parent"),
            ("inside", "parent"),
            ("locationpath", "location"),
            ("room", "location"),
            ("area", "location"),
            ("locationtype", "location_kind"),
        ]
    }

    fn value_choices(
        &self,
        _conn: &mut DbConnection,
        field: &FieldSpec,
    ) -> Result<Option<Vec<Choice>>, diesel::result::Error> {
        Ok((field.id == "status").then(|| {
            vec![
                Choice::new("planned", "Planned"),
                Choice::new("active", "Active"),
                Choice::new("closed", "Closed"),
            ]
        }))
    }

    fn value_synonyms(&self, field: &str) -> &'static [(&'static str, &'static str)] {
        match field {
            "status" => &[
                ("open", "active"),
                ("operational", "active"),
                ("in use", "active"),
                ("live", "active"),
                ("current", "active"),
                ("staging", "planned"),
                ("proposed", "planned"),
                ("future", "planned"),
                ("coming soon", "planned"),
                ("decommissioning", "closed"),
                ("decommissioned", "closed"),
                ("retired", "closed"),
                ("inactive", "closed"),
                ("former", "closed"),
            ],
            _ => &[],
        }
    }

    fn dry_run(
        &self,
        conn: &mut DbConnection,
        parsed: &ParsedCsv,
        ctx: &ImportContext,
    ) -> Result<RowPlan, diesel::result::Error> {
        if let Some(err) = check_headers(&parsed.headers) {
            return Ok(RowPlan {
                file_error: Some(err),
                ..Default::default()
            });
        }
        let mut planner = Planner::load(conn)?;
        let mut plan = RowPlan::default();
        for record in parsed.records() {
            let row_num = record.source_row;
            let mut values = record.values;
            let result = match planner.plan(&mut values, ctx) {
                Ok(work) => {
                    let result = work.result(row_num, planner.site_id(work.site));
                    planner.apply(&work, row_num, None, &[]);
                    result
                }
                Err(errors) => skipped(row_num, &values, errors),
            };
            plan.rows.push(result);
        }
        Ok(plan)
    }

    fn commit(
        &self,
        conn: &mut DbConnection,
        parsed: &ParsedCsv,
        ctx: &ImportContext,
    ) -> Result<Committed, CommitError> {
        if check_headers(&parsed.headers).is_some() {
            return Err(diesel::result::Error::QueryBuilderError(
                "header validation should have caught this; refusing to commit".into(),
            )
            .into());
        }
        let mut planner = Planner::load(conn)?;
        let mut rows = Vec::with_capacity(parsed.rows.len());
        let mut written: Vec<i32> = Vec::new();
        for record in parsed.records() {
            let row_num = record.source_row;
            let mut values = record.values;
            let work = match planner.plan(&mut values, ctx) {
                Ok(work) => work,
                Err(errors) => {
                    rows.push(skipped(row_num, &values, errors));
                    continue;
                }
            };
            let refused = |e: PlaceError| refusal(row_num, e);
            let (site_id, made) = write_row(conn, &planner, &work, ctx).map_err(refused)?;
            let result = work
                .result(row_num, Some(site_id))
                .with_record(RecordId::Int(site_id));
            if matches!(result.outcome, RowOutcome::Create | RowOutcome::Update) {
                written.push(site_id);
            }
            planner.apply(&work, row_num, Some(site_id), &made);
            rows.push(result);
        }
        Ok(Committed {
            records: ImportedRecords::Sites(written),
            rows,
            created: Vec::new(),
        })
    }
}

/// A write the database refused after the plan allowed it: the row's error,
/// which stops the commit.
fn refusal(row: usize, e: PlaceError) -> CommitError {
    match e {
        PlaceError::Db(e) => CommitError::Db(e),
        other => {
            let (column, message) = place_message(other);
            CommitError::Row {
                row,
                column,
                message,
            }
        }
    }
}

/// Make the writes a planned row asks for. Answers the site's id and the
/// ids of the locations it made, in path order.
fn write_row(
    conn: &mut DbConnection,
    planner: &Planner,
    work: &RowWork,
    ctx: &ImportContext,
) -> Result<(i32, Vec<i32>), PlaceError> {
    let after = &work.after;
    let site_id = match work.site {
        SiteRef::New => {
            let site = sites::create(
                conn,
                &READER,
                site_input(after, work.client, planner.resident_of(after), ctx),
            )?;
            site.id
        }
        SiteRef::Planned(index) => {
            let id = planner.sites[index].id.ok_or(PlaceError::NotFound)?;
            let edit = site_edit(&work.changes, work.client, planner.resident_of(after));
            if !edit_is_empty(&edit) {
                sites::update(conn, &READER, id, edit)?;
            }
            id
        }
    };
    if let Some((latitude, longitude)) = work.pin {
        sites::set_pin(conn, &READER, site_id, latitude, longitude)?;
    }

    let mut parent: Option<i32> = None;
    let mut made = Vec::new();
    let last = work.path.len().saturating_sub(1);
    for (depth, step) in work.path.iter().enumerate() {
        let id = match step {
            Step::Existing(index) => planner.locations[*index].id.ok_or(PlaceError::NotFound)?,
            Step::New(name) => {
                let location = locations::create(
                    conn,
                    &READER,
                    site_id,
                    LocationInput {
                        parent_id: parent,
                        name: name.clone(),
                        kind: if depth == last {
                            work.location_kind.clone()
                        } else {
                            None
                        },
                        created_by: ctx.actor,
                        ..Default::default()
                    },
                )?;
                made.push(location.id);
                location.id
            }
        };
        parent = Some(id);
    }
    if let (Some(change), Some(id)) = (&work.kind_change, parent) {
        locations::update(
            conn,
            &READER,
            id,
            LocationEdit {
                kind: Some(change.after.clone()),
                ..Default::default()
            },
        )?;
    }
    Ok((site_id, made))
}

/// A new site from its planned values, for `client`, the home of `resident`.
fn site_input(
    after: &Values,
    client: Option<i32>,
    resident: Option<Uuid>,
    ctx: &ImportContext,
) -> SiteInput {
    let text = |field: &str| after.get(field).cloned().flatten();
    SiteInput {
        name: text("name").unwrap_or_default(),
        code: text("code"),
        kind: text("kind"),
        status: text("status"),
        street: text("street"),
        city: text("city"),
        region: text("region"),
        postal_code: text("postal_code"),
        country: text("country"),
        time_zone: text("time_zone"),
        notes: text("notes"),
        residential: text("residential").as_deref() == Some(YES),
        origin_person_uuid: resident,
        external_ref: text("external_ref"),
        source: Some(SiteSource::Import),
        import_job_id: Some(ctx.job_id),
        created_by: ctx.actor,
        client_id: client,
    }
}

/// The edit that writes `changes` to a site, `client` being the site's
/// client after them and `resident` whose home it is. A pin is set on its
/// own. A blank cell never writes, so a client and a resident are changed and
/// never cleared.
fn site_edit(
    changes: &BTreeMap<String, FieldChange>,
    client: Option<i32>,
    resident: Option<Uuid>,
) -> SiteEdit {
    let set = |field: &str| changes.get(field).map(|c| c.after.clone());
    SiteEdit {
        name: set("name").flatten(),
        code: set("code"),
        kind: set("kind"),
        status: set("status").flatten(),
        street: set("street"),
        city: set("city"),
        region: set("region"),
        postal_code: set("postal_code"),
        country: set("country"),
        time_zone: set("time_zone"),
        notes: set("notes"),
        residential: set("residential").map(|v| v.as_deref() == Some(YES)),
        origin_person_uuid: resident
            .filter(|_| changes.contains_key("resident"))
            .map(Some),
        external_ref: set("external_ref"),
        client_id: client.filter(|_| changes.contains_key("client")).map(Some),
    }
}

fn edit_is_empty(edit: &SiteEdit) -> bool {
    edit.name.is_none()
        && edit.code.is_none()
        && edit.kind.is_none()
        && edit.status.is_none()
        && edit.street.is_none()
        && edit.city.is_none()
        && edit.region.is_none()
        && edit.postal_code.is_none()
        && edit.country.is_none()
        && edit.time_zone.is_none()
        && edit.notes.is_none()
        && edit.residential.is_none()
        && edit.origin_person_uuid.is_none()
        && edit.external_ref.is_none()
        && edit.client_id.is_none()
}

const YES: &str = "yes";
const NO: &str = "no";

/// A site's values by field, as text: what rows are compared with. A pin is
/// two numbers as Rust writes them, which is how the export writes them.
type Values = BTreeMap<&'static str, Option<String>>;

/// A site the file can name: one the workspace has, or one an earlier row
/// makes.
#[derive(Debug, Clone)]
struct PlannedSite {
    /// `None` until the commit makes it.
    id: Option<i32>,
    archived: bool,
    /// The workspace had it before the import.
    existed: bool,
    values: Values,
    /// The row of the file that first set each field.
    set_by: HashMap<&'static str, usize>,
    /// The client whose site it is. Names are unique per client (two
    /// clients can each have a "Head office"), so a name finds a site only
    /// with its client.
    client: Option<i32>,
}

/// A live location the file can name.
#[derive(Debug, Clone)]
struct PlannedLocation {
    id: Option<i32>,
    site: usize,
    parent: Option<usize>,
    name: String,
    kind: Option<String>,
    /// The row of the file that set its kind.
    kind_set_by: Option<usize>,
}

/// The site a row is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SiteRef {
    /// One the planner holds, by index.
    Planned(usize),
    /// One the row makes.
    New,
}

/// One level of a row's location path.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Step {
    /// A live location the planner holds, by index.
    Existing(usize),
    /// One the row makes, named so.
    New(String),
}

/// What one row comes to.
#[derive(Debug, Clone)]
struct RowWork {
    site: SiteRef,
    /// The site's values once the row is written.
    after: Values,
    /// The fields the row's cells set.
    set: Vec<&'static str>,
    /// What the row changes on a site that is there before it, field by
    /// field.
    changes: BTreeMap<String, FieldChange>,
    /// A pin the row sets by hand.
    pin: Option<(f64, f64)>,
    path: Vec<Step>,
    location_kind: Option<String>,
    /// The kind the row gives a location that is there before it.
    kind_change: Option<FieldChange>,
    /// The site's client once the row is written.
    client: Option<i32>,
    label: String,
    key: Option<String>,
}

impl RowWork {
    fn creates(&self) -> bool {
        self.site == SiteRef::New || self.path.iter().any(|s| matches!(s, Step::New(_)))
    }

    /// The row's result: Create when it makes a site or a location, Update
    /// when it changes one, else Unchanged. `site_id` is the site's, once
    /// it has one.
    fn result(&self, row: usize, site_id: Option<i32>) -> RowResult {
        let outcome = if self.creates() {
            RowOutcome::Create
        } else if !self.changes.is_empty() || self.kind_change.is_some() {
            RowOutcome::Update
        } else {
            RowOutcome::Unchanged
        };
        let mut result = RowResult::planned(row, outcome)
            .with_key(self.key.clone())
            .with_label(self.label.clone());
        if let (Some(id), SiteRef::Planned(_)) = (site_id, self.site) {
            result = result.with_record(RecordId::Int(id));
        }
        result.fields_written = self.changes.clone();
        if let Some(change) = &self.kind_change {
            result
                .fields_written
                .insert("location_kind".to_string(), change.clone());
        }
        result
    }
}

/// The workspace's sites and live locations, and what the file's rows have
/// planned so far. The dry run and the commit plan every row the same way,
/// so the commit does what the dry run said; the commit fills in ids as it
/// writes.
struct Planner {
    sites: Vec<PlannedSite>,
    locations: Vec<PlannedLocation>,
    clients: ClientDirectory,
    /// The workspace's people by the address it writes to them at, lowercased.
    people: HashMap<String, Uuid>,
    by_external_ref: HashMap<String, usize>,
    /// By lowercased code.
    by_code: HashMap<String, usize>,
    /// Live sites by client and lowercased name.
    by_name: HashMap<(Option<i32>, String), usize>,
    /// Archived sites by client and lowercased name, the last archived of a
    /// name.
    archived_names: HashMap<(Option<i32>, String), usize>,
    /// Live locations by site, parent and lowercased name.
    children: HashMap<(usize, Option<usize>, String), usize>,
    /// Live locations by site and lowercased name, anywhere in the site.
    named: HashMap<(usize, String), Vec<usize>>,
}

impl Planner {
    /// The person a site's values name as its resident.
    fn resident_of(&self, values: &Values) -> Option<Uuid> {
        let email = values.get("resident").cloned().flatten()?;
        self.people.get(&email.to_lowercase()).copied()
    }

    fn load(conn: &mut DbConnection) -> Result<Self, diesel::result::Error> {
        let directory = placing::directory(conn, &READER)?;
        let clients = ClientDirectory::new(clients::list(conn, &READER, true)?);
        let emails = people_emails(conn)?;
        let mut planner = Self {
            sites: Vec::new(),
            locations: Vec::new(),
            clients,
            people: emails
                .iter()
                .map(|(person, email)| (email.to_lowercase(), *person))
                .collect(),
            by_external_ref: HashMap::new(),
            by_code: HashMap::new(),
            by_name: HashMap::new(),
            archived_names: HashMap::new(),
            children: HashMap::new(),
            named: HashMap::new(),
        };
        let mut site_index: HashMap<i32, usize> = HashMap::new();
        for site in directory.sites() {
            site_index.insert(site.id, planner.sites.len());
            planner.add_site(PlannedSite {
                id: Some(site.id),
                archived: site.archived_at.is_some(),
                existed: true,
                values: values_of(site, &planner.clients, &emails),
                set_by: HashMap::new(),
                client: site.client_id,
            });
        }
        // Parents before children: by depth.
        let mut live: Vec<&SiteLocation> = directory
            .locations()
            .iter()
            .filter(|l| l.archived_at.is_none())
            .collect();
        live.sort_by_key(|l| (l.depth, l.id));
        let mut location_index: HashMap<i32, usize> = HashMap::new();
        for location in live {
            let Some(&site) = site_index.get(&location.site_id) else {
                continue;
            };
            let parent = match location.parent_id {
                None => None,
                Some(p) => match location_index.get(&p) {
                    Some(&i) => Some(i),
                    // Under an archived location: out of the tree.
                    None => continue,
                },
            };
            location_index.insert(location.id, planner.locations.len());
            planner.add_location(PlannedLocation {
                id: Some(location.id),
                site,
                parent,
                name: location.name.clone(),
                kind: location.kind.clone(),
                kind_set_by: None,
            });
        }
        Ok(planner)
    }

    fn add_site(&mut self, site: PlannedSite) -> usize {
        let index = self.sites.len();
        self.index_site(index, &site);
        self.sites.push(site);
        index
    }

    fn index_site(&mut self, index: usize, site: &PlannedSite) {
        if let Some(Some(r)) = site.values.get("external_ref") {
            self.by_external_ref.insert(r.clone(), index);
        }
        if let Some(Some(code)) = site.values.get("code") {
            self.by_code.insert(code.to_lowercase(), index);
        }
        if let Some(Some(name)) = site.values.get("name") {
            let key = (site.client, name.to_lowercase());
            if site.archived {
                self.archived_names.insert(key, index);
            } else {
                self.by_name.insert(key, index);
            }
        }
    }

    fn add_location(&mut self, location: PlannedLocation) -> usize {
        let index = self.locations.len();
        let lower = location.name.to_lowercase();
        self.children
            .insert((location.site, location.parent, lower.clone()), index);
        self.named
            .entry((location.site, lower))
            .or_default()
            .push(index);
        self.locations.push(location);
        index
    }

    fn site_id(&self, site: SiteRef) -> Option<i32> {
        match site {
            SiteRef::Planned(index) => self.sites[index].id,
            SiteRef::New => None,
        }
    }

    /// The site a row names: by external reference, else code, else the
    /// name of a live site of the client its Client cell names (or of the
    /// workspace's own, the cell blank), else of an archived one. `None`
    /// when it names none, so it makes one.
    fn find(&self, row: &HashMap<String, String>) -> Option<(usize, String)> {
        let external_ref = cell(row, "external_ref");
        let code = cell(row, "code");
        let name = cell(row, "name");
        // The clients whose names to look in: those the Client cell names
        // (a live one before an archived one of the same name), or the
        // workspace's own with it blank. A cell that names no client finds
        // no site by name.
        let owners: Vec<Option<i32>> = match cell(row, "client") {
            Some(text) => self.clients.named(&text).into_iter().map(Some).collect(),
            None => vec![None],
        };
        external_ref
            .as_ref()
            .and_then(|r| self.by_external_ref.get(r).map(|&i| (i, r.clone())))
            .or_else(|| {
                code.as_ref()
                    .and_then(|c| self.by_code.get(&c.to_lowercase()).map(|&i| (i, c.clone())))
            })
            .or_else(|| {
                let n = name.as_ref()?;
                let lower = n.to_lowercase();
                let keys = || owners.iter().map(|&owner| (owner, lower.clone()));
                keys()
                    .find_map(|key| self.by_name.get(&key))
                    .or_else(|| keys().find_map(|key| self.archived_names.get(&key)))
                    .map(|&i| (i, n.clone()))
            })
    }

    /// Plan one row against the workspace and the rows before it. Writes
    /// nothing, here or in the planner.
    fn plan(
        &self,
        row: &mut HashMap<String, String>,
        ctx: &ImportContext,
    ) -> Result<RowWork, Errors> {
        let found = self.find(row);
        // A value set for new sites only leaves one the workspace has.
        if let Some((index, _)) = &found {
            if self.sites[*index].existed {
                ctx.options.drop_new_only_constants(row);
            }
        }
        let mut errors: Errors = Vec::new();
        let mut cells = read_cells(row, ctx.options.decimal_mark(), &mut errors);

        let (site, before, set_by, key) = match &found {
            Some((index, key)) => {
                let site = &self.sites[*index];
                (
                    SiteRef::Planned(*index),
                    site.values.clone(),
                    Some(&site.set_by),
                    Some(key.clone()),
                )
            }
            None => {
                if !cells.contains_key("name") {
                    errors.push((
                        Some("name".into()),
                        match (cell(row, "external_ref"), cell(row, "code")) {
                            (Some(r), _) => format!(
                                "no site has the external reference '{r}'; a new site needs a name"
                            ),
                            (None, Some(c)) => {
                                format!("no site has the code '{c}'; a new site needs a name")
                            }
                            (None, None) => "name is required".to_string(),
                        },
                    ));
                }
                let mut fresh = Values::new();
                fresh.insert("status", Some(SiteStatus::Active.as_str().to_string()));
                fresh.insert("residential", Some(NO.to_string()));
                (SiteRef::New, fresh, None, cell(row, "name"))
            }
        };

        // The client the row names, by its name as the workspace has it.
        let client_before = match site {
            SiteRef::Planned(index) => self.sites[index].client,
            SiteRef::New => None,
        };
        let mut client_after = client_before;
        if let Some(Some(text)) = cells.get("client").cloned() {
            // The site's own client by its name first: an archived client
            // can share its name with a live one, and an export names it.
            let own = client_before
                .and_then(|id| self.clients.get(id))
                .filter(|c| c.name.to_lowercase() == text.to_lowercase());
            match own.or_else(|| self.clients.find(&text)) {
                None => {
                    errors.push((
                        Some("client".into()),
                        format!("no client is named '{text}'; add it in Clients first"),
                    ));
                    cells.remove("client");
                }
                Some(found) if found.archived_at.is_some() && client_before != Some(found.id) => {
                    errors.push((
                        Some("client".into()),
                        format!(
                            "the client '{}' is archived; restore it in Clients first",
                            found.name
                        ),
                    ));
                    cells.remove("client");
                }
                Some(found) => {
                    client_after = Some(found.id);
                    cells.insert("client", Some(found.name.clone()));
                }
            }
        }

        // Whose home it is, by email. The cell that names the resident a site
        // has already (an export's) is left as it is.
        if let Some(Some(text)) = cells.get("resident").cloned() {
            let own = before.get("resident").cloned().flatten();
            if !same_value("resident", own.as_deref(), Some(&text)) {
                let home = cells
                    .get("residential")
                    .or_else(|| before.get("residential"))
                    .cloned()
                    .flatten();
                if !self.people.contains_key(&text.to_lowercase()) {
                    errors.push((
                        Some("resident".into()),
                        format!("no one here has the email '{text}'; add them in People first"),
                    ));
                    cells.remove("resident");
                } else if home.as_deref() != Some(YES) {
                    errors.push((
                        Some("resident".into()),
                        "only a home has a resident; set residential to yes".into(),
                    ));
                }
            }
        }

        // A site found by one key keeps the external reference it has.
        if let (SiteRef::Planned(_), Some(Some(now)), Some(Some(given))) =
            (site, before.get("external_ref"), cells.get("external_ref"))
        {
            if now != given {
                errors.push((
                    Some("external_ref".into()),
                    format!(
                        "this row finds '{}', whose external reference is '{now}'",
                        before.get("name").cloned().flatten().unwrap_or_default()
                    ),
                ));
            }
        }

        // The site's values after the row: each cell that differs, unless an
        // earlier row of the file set the field to something else.
        let mut after = before.clone();
        let mut set = Vec::new();
        let mut changes = BTreeMap::new();
        for field in SITE_FIELDS {
            let Some(value) = cells.get(field) else {
                continue;
            };
            let current = before.get(field).cloned().flatten();
            let same = same_value(field, current.as_deref(), value.as_deref());
            if let Some(&earlier) = set_by.and_then(|s| s.get(field)) {
                if !same {
                    errors.push((
                        Some(field.to_string()),
                        format!(
                            "row {earlier} gives this site's {} as '{}'",
                            field.replace('_', " "),
                            current.unwrap_or_default()
                        ),
                    ));
                }
                continue;
            }
            set.push(field);
            if same {
                continue;
            }
            after.insert(field, value.clone());
            if site != SiteRef::New {
                changes.insert(
                    field.to_string(),
                    FieldChange {
                        before: current,
                        after: value.clone(),
                    },
                );
            }
        }

        // A pin the row gives is set by hand once the site is written: on a
        // new site, when it moves, or when the row's new address drops the
        // pin the site had, as the site page does. A new address and no
        // pin leaves the site without one.
        let given = match (cells.get("latitude"), cells.get("longitude")) {
            (Some(Some(lat)), Some(Some(lon))) => lat.parse().ok().zip(lon.parse().ok()),
            _ => None,
        };
        let moved_address = address_hash(&before) != address_hash(&after);
        if moved_address && given.is_none() {
            after.insert("latitude", None);
            after.insert("longitude", None);
        }
        let pin = given.filter(|_| {
            site == SiteRef::New
                || moved_address
                || changes.contains_key("latitude")
                || changes.contains_key("longitude")
        });

        // A cell that names the client the site has already changes nothing.
        if client_after == client_before {
            changes.remove("client");
        }
        self.check_names(site, client_after, &after, &changes, &mut errors);
        check_fields(site, &after, &changes, &mut errors);

        // The location the row names, if any.
        let name_now = after.get("name").cloned().flatten().unwrap_or_default();
        let (path, location_kind, kind_change) = self
            .plan_location(site, row, &mut errors)
            .unwrap_or_default();

        // An archived site is matched, so a file that names it as it is (an
        // export) reads as unchanged; it takes nothing until it's restored.
        if let SiteRef::Planned(index) = site {
            let archived = &self.sites[index];
            if archived.archived && (!changes.is_empty() || pin.is_some() || !path.is_empty()) {
                errors.push((
                    Some("name".into()),
                    format!(
                        "the site '{}' is archived; restore it in Places first",
                        site_name(archived)
                    ),
                ));
            }
        }

        if !errors.is_empty() {
            return Err(errors);
        }
        let label = if path.is_empty() {
            name_now
        } else {
            std::iter::once(name_now)
                .chain(path.iter().map(|step| self.step_name(step)))
                .collect::<Vec<_>>()
                .join(PATH_SEPARATOR)
        };
        Ok(RowWork {
            site,
            after,
            set,
            changes,
            pin,
            path,
            location_kind,
            kind_change,
            client: client_after,
            label,
            key,
        })
    }

    /// Refuse a name another site of the same client already has, or a
    /// code another site has. `client` is the site's client after the row.
    fn check_names(
        &self,
        site: SiteRef,
        client: Option<i32>,
        after: &Values,
        changes: &BTreeMap<String, FieldChange>,
        errors: &mut Errors,
    ) {
        let this = match site {
            SiteRef::Planned(index) => Some(index),
            SiteRef::New => None,
        };
        // A new name, or the old one under a new client.
        let renamed = changes.contains_key("name") || changes.contains_key("client");
        if let (true, Some(Some(name))) = (renamed, after.get("name")) {
            let key = (client, name.to_lowercase());
            if self.by_name.get(&key).is_some_and(|&i| Some(i) != this) {
                let message = match client.and_then(|id| self.clients.name_of(id)) {
                    Some(owner) => format!("another site of {owner} is named '{name}'"),
                    None => format!("another site is named '{name}'"),
                };
                errors.push((Some("name".into()), message));
            }
        }
        if let Some(Some(code)) = changes.get("code").map(|c| &c.after) {
            if self
                .by_code
                .get(&code.to_lowercase())
                .is_some_and(|&i| Some(i) != this)
            {
                errors.push((
                    Some("code".into()),
                    format!("another site has the code '{code}'"),
                ));
            }
        }
    }

    /// The location a row names, as the steps from the top of its site,
    /// with the kind of the last; `None` when the row names none.
    #[allow(clippy::type_complexity)]
    fn plan_location(
        &self,
        site: SiteRef,
        row: &HashMap<String, String>,
        errors: &mut Errors,
    ) -> Option<(Vec<Step>, Option<String>, Option<FieldChange>)> {
        let parent = cell(row, "parent");
        let location = cell(row, "location");
        let kind = cell(row, "location_kind");
        let Some(location) = location else {
            if let Some(p) = parent {
                errors.push((
                    Some("parent".into()),
                    format!("'{p}' needs a location to hold"),
                ));
            }
            if let Some(k) = kind {
                errors.push((
                    Some("location_kind".into()),
                    format!("'{k}' needs a location"),
                ));
            }
            return None;
        };
        let site_index = match site {
            SiteRef::Planned(index) => Some(index),
            SiteRef::New => None,
        };

        let mut names: Vec<String> = Vec::new();
        if let Some(parent) = &parent {
            match self.parent_path(site_index, parent) {
                Ok(path) => names.extend(path),
                Err(message) => {
                    errors.push((Some("parent".into()), message));
                    return None;
                }
            }
        }
        let own = placing::path_names(&location);
        if own.is_empty() {
            errors.push((
                Some("location".into()),
                format!("'{location}' names no location"),
            ));
            return None;
        }
        names.extend(own);
        if names.len() > LOCATION_DEPTH_MAX {
            errors.push((
                Some("location".into()),
                format!(
                    "'{}' is {} levels deep; locations nest at most {LOCATION_DEPTH_MAX} levels",
                    names.join(" > "),
                    names.len()
                ),
            ));
            return None;
        }
        for name in &names {
            if let Err(e) = locations::check_input(name, None) {
                let (_, message) = place_message(e);
                errors.push((Some("location".into()), format!("'{name}': {message}")));
                return None;
            }
        }
        if let Some(kind) = &kind {
            if let Err(e) = locations::check_input("kind", Some(kind)) {
                let (_, message) = place_message(e);
                errors.push((Some("location_kind".into()), message));
                return None;
            }
        }

        // Find each level under the one above it, or make it.
        let mut steps = Vec::with_capacity(names.len());
        let mut at: Option<usize> = None;
        let mut found_so_far = site_index.is_some();
        for name in &names {
            let existing = if found_so_far {
                site_index.and_then(|s| self.children.get(&(s, at, name.to_lowercase())).copied())
            } else {
                None
            };
            match existing {
                Some(index) => {
                    steps.push(Step::Existing(index));
                    at = Some(index);
                }
                None => {
                    found_so_far = false;
                    steps.push(Step::New(name.clone()));
                }
            }
        }

        let kind_change = match (steps.last(), &kind) {
            (Some(Step::Existing(index)), Some(kind)) => {
                let location = &self.locations[*index];
                let same = location.kind.as_deref() == Some(kind.as_str());
                match location.kind_set_by {
                    Some(earlier) if !same => {
                        errors.push((
                            Some("location_kind".into()),
                            format!(
                                "row {earlier} gives {}'s kind as '{}'",
                                location.name,
                                location.kind.clone().unwrap_or_default()
                            ),
                        ));
                        None
                    }
                    _ if same => None,
                    _ => Some(FieldChange {
                        before: location.kind.clone(),
                        after: Some(kind.clone()),
                    }),
                }
            }
            _ => None,
        };
        Some((steps, kind, kind_change))
    }

    /// The names from the top of the site to the location a Parent cell
    /// names: a path from the top, or the name of the one location of the
    /// site that has it. A path the site doesn't have yet is made.
    fn parent_path(&self, site: Option<usize>, text: &str) -> Result<Vec<String>, String> {
        let names = placing::path_names(text);
        if names.is_empty() {
            return Err(format!("'{text}' names no location"));
        }
        let Some(site) = site else {
            return Ok(names);
        };
        // The path from the top.
        let mut at: Option<usize> = None;
        let mut whole = true;
        for name in &names {
            match self.children.get(&(site, at, name.to_lowercase())) {
                Some(&index) => at = Some(index),
                None => {
                    whole = false;
                    break;
                }
            }
        }
        if whole {
            return Ok(self.names_to(at));
        }
        // One name alone: the one location anywhere in the site that has it.
        if let [only] = names.as_slice() {
            match self
                .named
                .get(&(site, only.to_lowercase()))
                .map(Vec::as_slice)
            {
                Some([one]) => return Ok(self.names_to(Some(*one))),
                Some(many) if many.len() > 1 => {
                    let mut paths: Vec<String> = many
                        .iter()
                        .map(|&i| self.names_to(Some(i)).join(PATH_SEPARATOR))
                        .collect();
                    paths.sort();
                    return Err(format!(
                        "'{only}' names more than one location: {}; give its path",
                        paths.join(", ")
                    ));
                }
                _ => {}
            }
        }
        Ok(names)
    }

    /// The names from the top of the site down to `location`.
    fn names_to(&self, location: Option<usize>) -> Vec<String> {
        let mut names = Vec::new();
        let mut at = location;
        while let Some(index) = at.filter(|_| names.len() < LOCATION_DEPTH_MAX) {
            let l = &self.locations[index];
            names.push(l.name.clone());
            at = l.parent;
        }
        names.reverse();
        names
    }

    fn step_name(&self, step: &Step) -> String {
        match step {
            Step::Existing(index) => self.locations[*index].name.clone(),
            Step::New(name) => name.clone(),
        }
    }

    /// Take a planned row in: the site it makes or changes and the
    /// locations it makes, with their ids once the commit has written them
    /// (`made`, in path order).
    fn apply(&mut self, work: &RowWork, row: usize, site_id: Option<i32>, made: &[i32]) {
        let index = match work.site {
            SiteRef::New => self.add_site(PlannedSite {
                id: site_id,
                archived: false,
                existed: false,
                values: work.after.clone(),
                set_by: work.set.iter().map(|f| (*f, row)).collect(),
                client: work.client,
            }),
            SiteRef::Planned(index) => {
                let mut site = self.sites[index].clone();
                for field in &work.set {
                    site.set_by.entry(*field).or_insert(row);
                }
                site.values = work.after.clone();
                if site.id.is_none() {
                    site.id = site_id;
                }
                site.client = work.client;
                // Names and codes it no longer has stop finding it.
                if let Some(Some(old)) = self.sites[index].values.get("name") {
                    if work.changes.contains_key("name") || work.changes.contains_key("client") {
                        self.by_name
                            .remove(&(self.sites[index].client, old.to_lowercase()));
                    }
                }
                if let Some(Some(old)) = self.sites[index].values.get("code") {
                    if work.changes.contains_key("code") {
                        self.by_code.remove(&old.to_lowercase());
                    }
                }
                self.index_site(index, &site);
                self.sites[index] = site;
                index
            }
        };
        let mut parent: Option<usize> = None;
        let mut made = made.iter();
        let last = work.path.len().saturating_sub(1);
        for (depth, step) in work.path.iter().enumerate() {
            let at = match step {
                Step::Existing(i) => *i,
                Step::New(name) => self.add_location(PlannedLocation {
                    id: made.next().copied(),
                    site: index,
                    parent,
                    name: name.clone(),
                    kind: if depth == last {
                        work.location_kind.clone()
                    } else {
                        None
                    },
                    kind_set_by: (depth == last && work.location_kind.is_some()).then_some(row),
                }),
            };
            parent = Some(at);
        }
        if let (Some(change), Some(at)) = (&work.kind_change, parent) {
            let location = &mut self.locations[at];
            location.kind = change.after.clone();
            location.kind_set_by = Some(row);
        } else if let (Some(Step::Existing(at)), Some(_)) = (work.path.last(), &work.location_kind)
        {
            self.locations[*at].kind_set_by.get_or_insert(row);
        }
    }
}

type Errors = Vec<(Option<String>, String)>;

/// The workspace's clients, live and archived, as a Client cell names them.
struct ClientDirectory {
    clients: Vec<Client>,
    /// Live clients by lowercased name and by lowercased code.
    live: HashMap<String, usize>,
    /// Archived clients by lowercased name and code, the last archived of
    /// each: a site keeps its archived client's name in an export.
    archived: HashMap<String, usize>,
}

impl ClientDirectory {
    fn new(clients: Vec<Client>) -> Self {
        let mut live = HashMap::new();
        let mut archived = HashMap::new();
        for (index, client) in clients.iter().enumerate() {
            let into = if client.archived_at.is_some() {
                &mut archived
            } else {
                &mut live
            };
            into.insert(client.name.to_lowercase(), index);
            if let Some(code) = &client.code {
                into.entry(code.to_lowercase()).or_insert(index);
            }
        }
        Self {
            clients,
            live,
            archived,
        }
    }

    /// The client `text` names, by name or code ignoring case: a live one
    /// before an archived one.
    fn find(&self, text: &str) -> Option<&Client> {
        let lower = text.trim().to_lowercase();
        self.live
            .get(&lower)
            .or_else(|| self.archived.get(&lower))
            .map(|&i| &self.clients[i])
    }

    /// Every client `text` names by name or code, ignoring case: the live
    /// one first, then the archived ones.
    fn named(&self, text: &str) -> Vec<i32> {
        let lower = text.trim().to_lowercase();
        let mut ids: Vec<i32> = self
            .live
            .get(&lower)
            .map(|&i| self.clients[i].id)
            .into_iter()
            .collect();
        ids.extend(
            self.clients
                .iter()
                .filter(|c| c.archived_at.is_some())
                .filter(|c| {
                    c.name.to_lowercase() == lower
                        || c.code
                            .as_deref()
                            .is_some_and(|code| code.to_lowercase() == lower)
                })
                .map(|c| c.id),
        );
        ids
    }

    fn get(&self, id: i32) -> Option<&Client> {
        self.clients.iter().find(|c| c.id == id)
    }

    fn name_of(&self, id: i32) -> Option<&str> {
        self.get(id).map(|c| c.name.as_str())
    }
}

/// The mail address of each of the workspace's people who has one,
/// contacts included: most homes are a contact's.
fn people_emails(conn: &mut DbConnection) -> Result<HashMap<Uuid, String>, diesel::result::Error> {
    let Some(workspace) = crate::sync::session::current_workspace_id(conn)? else {
        return Ok(HashMap::new());
    };
    let people: Vec<Uuid> = crate::repository::directory::people(conn, workspace)?
        .into_iter()
        .collect();
    crate::repository::addresses::mail_addresses(conn, workspace, &people)
}

/// A site's values as rows compare them; its client by name and its
/// resident by email.
fn values_of(site: &Site, clients: &ClientDirectory, emails: &HashMap<Uuid, String>) -> Values {
    let mut v = Values::new();
    v.insert("name", Some(site.name.clone()));
    v.insert("code", site.code.clone());
    v.insert(
        "client",
        site.client_id
            .and_then(|id| clients.name_of(id))
            .map(str::to_string),
    );
    v.insert("external_ref", site.external_ref.clone());
    v.insert("kind", site.kind.clone());
    v.insert("status", Some(site.status.clone()));
    v.insert("street", site.street.clone());
    v.insert("city", site.city.clone());
    v.insert("region", site.region.clone());
    v.insert("postal_code", site.postal_code.clone());
    v.insert("country", site.country.clone());
    v.insert("latitude", site.latitude.map(|n| n.to_string()));
    v.insert("longitude", site.longitude.map(|n| n.to_string()));
    v.insert("time_zone", site.time_zone.clone());
    v.insert(
        "residential",
        Some(if site.residential { YES } else { NO }.to_string()),
    );
    v.insert(
        "resident",
        site.origin_person_uuid.map(|person| {
            emails
                .get(&person)
                .cloned()
                .unwrap_or_else(|| person.to_string())
        }),
    );
    v.insert("notes", site.notes.clone());
    v
}

fn site_name(site: &PlannedSite) -> String {
    site.values
        .get("name")
        .cloned()
        .flatten()
        .unwrap_or_default()
}

/// The address's hash, as the site would store it.
fn address_hash(values: &Values) -> Option<String> {
    let text = |f: &str| values.get(f).cloned().flatten().unwrap_or_default();
    AddressFields {
        street: text("street"),
        locality: text("city"),
        region: text("region"),
        postcode: text("postal_code"),
        country: values.get("country").cloned().flatten(),
    }
    .address_hash()
}

/// Whether two values of `field` are the same: names and codes ignore case.
fn same_value(field: &str, a: Option<&str>, b: Option<&str>) -> bool {
    if FOLDED.contains(&field) {
        a.map(str::to_lowercase) == b.map(str::to_lowercase)
    } else {
        a == b
    }
}

/// The row's site cells that hold something, read: a status by its key,
/// residential as yes or no, a pin as two numbers. A cell that doesn't read
/// is an error and is left out.
fn read_cells(
    row: &HashMap<String, String>,
    decimal: DecimalMark,
    errors: &mut Errors,
) -> BTreeMap<&'static str, Option<String>> {
    let mut out = BTreeMap::new();
    for field in SITE_FIELDS {
        let Some(raw) = cell(row, field) else {
            continue;
        };
        let value = match field {
            "status" => match SiteStatus::parse(&raw.to_lowercase()) {
                Some(s) => s.as_str().to_string(),
                None => {
                    errors.push((
                        Some(field.into()),
                        format!("'{raw}' is not a status; use planned, active or closed"),
                    ));
                    continue;
                }
            },
            "residential" => match values::read_boolean(&raw) {
                Some(true) => YES.to_string(),
                Some(false) => NO.to_string(),
                None => {
                    errors.push((Some(field.into()), format!("'{raw}' is not yes or no")));
                    continue;
                }
            },
            "latitude" | "longitude" => match read_coordinate(&raw, decimal) {
                Some(n) => n.to_string(),
                None => {
                    errors.push((Some(field.into()), format!("'{raw}' is not a number")));
                    continue;
                }
            },
            _ => raw,
        };
        out.insert(field, Some(value));
    }
    match (out.get("latitude"), out.get("longitude")) {
        (Some(Some(lat)), Some(Some(lon))) => {
            let (lat, lon): (f64, f64) = (
                lat.parse().unwrap_or(f64::NAN),
                lon.parse().unwrap_or(f64::NAN),
            );
            if let Err(e) = check_coordinates(lat, lon) {
                let (column, message) = place_message(e);
                errors.push((column, message));
            }
        }
        (Some(_), None) => errors.push((
            Some("longitude".into()),
            "a pin needs a longitude as well as a latitude".into(),
        )),
        (None, Some(_)) => errors.push((
            Some("latitude".into()),
            "a pin needs a latitude as well as a longitude".into(),
        )),
        _ => {}
    }
    // A cell in a pin column that didn't read leaves the pin as it is.
    if errors
        .iter()
        .any(|(c, _)| matches!(c.as_deref(), Some("latitude" | "longitude")))
    {
        out.remove("latitude");
        out.remove("longitude");
    }
    out
}

/// A coordinate typed with the file's decimal mark.
fn read_coordinate(raw: &str, mark: DecimalMark) -> Option<f64> {
    let number = money::read_number(raw, mark).ok()?;
    number.plain().parse::<f64>().ok().filter(|n| n.is_finite())
}

/// Check the site's fields as the site writers do: a new site whole, a
/// change by what it changes.
fn check_fields(
    site: SiteRef,
    after: &Values,
    changes: &BTreeMap<String, FieldChange>,
    errors: &mut Errors,
) {
    let refused = match site {
        SiteRef::New => {
            if after.get("name").cloned().flatten().is_none() {
                return;
            }
            sites::check_input(SiteInput {
                name: after.get("name").cloned().flatten().unwrap_or_default(),
                code: after.get("code").cloned().flatten(),
                kind: after.get("kind").cloned().flatten(),
                status: after.get("status").cloned().flatten(),
                street: after.get("street").cloned().flatten(),
                city: after.get("city").cloned().flatten(),
                region: after.get("region").cloned().flatten(),
                postal_code: after.get("postal_code").cloned().flatten(),
                country: after.get("country").cloned().flatten(),
                time_zone: after.get("time_zone").cloned().flatten(),
                notes: after.get("notes").cloned().flatten(),
                external_ref: after.get("external_ref").cloned().flatten(),
                ..Default::default()
            })
        }
        SiteRef::Planned(_) => sites::check_edit(site_edit(changes, None, None)),
    };
    if let Err(e) = refused {
        let (column, message) = place_message(e);
        if !errors
            .iter()
            .any(|(c, m)| c.as_deref() == column.as_deref() && *m == message)
        {
            errors.push((column, message));
        }
    }
}

/// A refusal from the place writers in a row's words, with the column it is
/// about.
fn place_message(e: PlaceError) -> (Option<String>, String) {
    match e {
        PlaceError::Required(field) => (Some(field.into()), format!("{field} is required")),
        PlaceError::TooLong { field, max } => (
            Some(field.into()),
            format!(
                "{} is longer than {max} characters",
                field.replace('_', " ")
            ),
        ),
        PlaceError::Invalid { field, message } => (Some(field.into()), message),
        PlaceError::NameTaken => (Some("name".into()), "another site has this name".into()),
        PlaceError::CodeTaken => (Some("code".into()), "another site has this code".into()),
        PlaceError::ExternalRefTaken => (
            Some("external_ref".into()),
            "another site has this external reference".into(),
        ),
        PlaceError::TooDeep => (
            Some("location".into()),
            format!("locations nest at most {LOCATION_DEPTH_MAX} levels"),
        ),
        PlaceError::ParentElsewhere | PlaceError::Cycle => (
            Some("parent".into()),
            "the parent location isn't in this site".into(),
        ),
        PlaceError::NotFound => (None, "the site or location is no longer there".into()),
        other => (None, format!("{other:?}")),
    }
}

/// A row skipped for `errors`, named by what it holds.
fn skipped(row: usize, values: &HashMap<String, String>, errors: Errors) -> RowResult {
    let key = cell(values, "external_ref")
        .or_else(|| cell(values, "code"))
        .or_else(|| cell(values, "name"));
    let mut label = cell(values, "name").unwrap_or_default();
    if let Some(location) = cell(values, "location") {
        let parts: Vec<String> = [cell(values, "parent"), Some(location)]
            .into_iter()
            .flatten()
            .flat_map(|p| placing::path_names(&p))
            .collect();
        label = std::iter::once(label)
            .chain(parts)
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join(PATH_SEPARATOR);
    }
    RowResult::skipped(row, errors)
        .with_key(key)
        .with_label(label)
}

/// Columns a file made before them may lack: a template from before
/// clients has no Client column, and one from before residents no Resident
/// column; each reads as naming none.
const OPTIONAL_HEADERS: &[&str] = &["client", "resident"];

fn check_headers(headers: &[String]) -> Option<String> {
    let provided: HashSet<&str> = headers.iter().map(String::as_str).collect();
    let missing: Vec<&str> = HEADERS
        .iter()
        .copied()
        .filter(|h| !provided.contains(h) && !OPTIONAL_HEADERS.contains(h))
        .collect();
    (!missing.is_empty()).then(|| format!("missing required columns: {}", missing.join(", ")))
}

/// A cell, trimmed; `None` when blank.
fn cell(row: &HashMap<String, String>, key: &str) -> Option<String> {
    row.get(key)
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_read_their_types() {
        let row: HashMap<String, String> = [
            ("status", " Closed "),
            ("residential", "Y"),
            ("latitude", "-37.8136"),
            ("longitude", "144.9631"),
            ("kind", ""),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
        let mut errors = Vec::new();
        let cells = read_cells(&row, DecimalMark::Dot, &mut errors);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(cells["status"].as_deref(), Some("closed"));
        assert_eq!(cells["residential"].as_deref(), Some("yes"));
        assert_eq!(cells["latitude"].as_deref(), Some("-37.8136"));
        assert!(!cells.contains_key("kind"), "a blank cell sets nothing");
    }

    #[test]
    fn a_pin_needs_both_halves_in_range() {
        let read = |lat: &str, lon: &str| {
            let row: HashMap<String, String> = [("latitude", lat), ("longitude", lon)]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();
            let mut errors = Vec::new();
            let cells = read_cells(&row, DecimalMark::Comma, &mut errors);
            (cells.contains_key("latitude"), errors)
        };
        assert!(read("-33,8688", "151,2093").1.is_empty());
        let (kept, errors) = read("-33,8688", "");
        assert!(!kept);
        assert_eq!(errors[0].0.as_deref(), Some("longitude"));
        let (_, errors) = read("95", "10");
        assert_eq!(errors[0].0.as_deref(), Some("latitude"), "{errors:?}");
        let (_, errors) = read("north", "10");
        assert!(
            errors[0].1.contains("'north' is not a number"),
            "{errors:?}"
        );
    }

    #[test]
    fn names_and_codes_compare_without_case() {
        assert!(same_value("name", Some("Head office"), Some("head OFFICE")));
        assert!(same_value("code", Some("SYD-HQ"), Some("syd-hq")));
        assert!(!same_value("street", Some("1 Main St"), Some("1 main st")));
    }
}
