//! Validate that the JSON manifests in `backend/sync-models/` agree
//! with the Rust source of truth (`models::SyncAggregate`,
//! `sync::registry::schema_version_for` and `sync::audience::audience`).
//!
//! This is the SOT-drift guardrail until the full build.rs / Vite
//! plugin codegen lands. Adding a SyncAggregate enum variant without
//! a matching manifest fails this test; bumping a schema_version in
//! the registry without bumping it in the manifest also fails. So does
//! emitting an event type a manifest doesn't list, listing one nothing
//! emits, or an asset payload whose fields differ from `asset.json`. Every
//! payload field carries a data class, and identity sits on the `user`
//! aggregate only, but for the exceptions listed with their audit findings.

use diesel::prelude::*;
use regex::Regex;
use serde::Deserialize;
use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

use backend::models::{NewAsset, SyncAggregate};
use backend::repository::assets::{asset_sync_payload, create_device};
use backend::schema::sync_actions;
use backend::sync::actor::ActorContext;
use backend::sync::audience::audience;
use backend::sync::registry::schema_version_for;
use backend::sync::session::{run_in_workspace, with_actor_bypass_context};

use crate::common;

#[derive(Debug, Deserialize)]
struct Manifest {
    name: String,
    schema_version: i16,
    audience: String,
    #[serde(default)]
    fields: serde_json::Map<String, serde_json::Value>,
    #[serde(default)]
    event_fields: serde_json::Map<String, serde_json::Value>,
    #[serde(default)]
    events: Vec<EventEntry>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct EventEntry {
    #[serde(rename = "type")]
    type_: String,
    op: String,
}

fn manifests_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("sync-models")
}

fn load_manifest(name: &str) -> Manifest {
    let path = manifests_dir().join(format!("{name}.json"));
    let raw = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("manifest {name}.json missing or unreadable: {e}"));
    serde_json::from_str::<Manifest>(&raw)
        .unwrap_or_else(|e| panic!("manifest {name}.json malformed: {e}"))
}

fn all_aggregates() -> Vec<SyncAggregate> {
    use SyncAggregate::*;
    vec![
        Ticket,
        Project,
        ProjectTicket,
        WorkflowState,
        Comment,
        Attachment,
        Assignment,
        GroupMembership,
        Plugin,
        Cycle,
        CycleTicket,
        User,
        Asset,
        AssetMedia,
        AssetLifecycleEvent,
        Webhook,
        Channel,
        KnowledgeGap,
        DocumentationPage,
        DocumentationCollection,
        Data,
        Notification,
        TicketAsset,
        LinkedTicket,
        TicketReference,
        AssetUsage,
        AssetAudit,
        AssetLoan,
        AssetRecord,
        AssetMove,
        AssetStandin,
        Site,
        SiteLocation,
        SiteContact,
        TicketPlace,
        Client,
    ]
}

#[test]
fn every_sync_aggregate_has_a_manifest_with_matching_name() {
    for agg in all_aggregates() {
        let m = load_manifest(agg.as_str());
        assert_eq!(
            m.name,
            agg.as_str(),
            "manifest name does not match SyncAggregate variant",
        );
    }
}

#[test]
fn manifest_schema_version_matches_registry() {
    for agg in all_aggregates() {
        let m = load_manifest(agg.as_str());
        let registry_version = schema_version_for(agg);
        assert_eq!(
            m.schema_version,
            registry_version,
            "schema_version mismatch for `{}`: manifest={}, registry={}",
            agg.as_str(),
            m.schema_version,
            registry_version
        );
    }
}

/// Who receives each kind of record is stated once, in `sync::audience`; a
/// manifest says the same.
#[test]
fn manifest_audience_matches_the_code() {
    for agg in all_aggregates() {
        let m = load_manifest(agg.as_str());
        assert_eq!(
            m.audience,
            audience(agg).as_str(),
            "audience mismatch for `{}`",
            agg.as_str()
        );
    }
}

#[test]
fn no_orphan_manifests() {
    let known: HashSet<&'static str> = all_aggregates().iter().map(|a| a.as_str()).collect();
    let dir = manifests_dir();
    for entry in fs::read_dir(&dir).expect("read sync-models dir") {
        let entry = entry.expect("dir entry");
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("manifest filename");
        assert!(
            known.contains(stem),
            "manifest {stem}.json has no matching SyncAggregate variant",
        );
    }
}

#[test]
fn every_event_type_uses_a_known_op() {
    let allowed = ["I", "U", "D", "A"];
    for agg in all_aggregates() {
        let m = load_manifest(agg.as_str());
        for ev in &m.events {
            assert!(
                allowed.contains(&ev.op.as_str()),
                "manifest {}.json event {} has invalid op {:?}",
                agg.as_str(),
                ev.type_,
                ev.op
            );
        }
    }
}

#[test]
fn every_event_type_is_namespaced_to_its_aggregate() {
    // Every event_type should start with either the aggregate's name
    // or a sibling aggregate name (group_membership manifest holds
    // both `group.*` and `group_membership.*` events; that's the only
    // exception).
    for agg in all_aggregates() {
        let m = load_manifest(agg.as_str());
        for ev in &m.events {
            let prefix = ev.type_.split('.').next().unwrap_or("");
            let valid = prefix == agg.as_str()
                || (agg == SyncAggregate::GroupMembership && prefix == "group");
            assert!(
                valid,
                "manifest {}.json event {} is not namespaced to its aggregate",
                agg.as_str(),
                ev.type_
            );
        }
    }
}

/// The non-test source under `src/`, by path. Leaves out test modules and
/// `sync/tests.rs`, so a name used only in a test doesn't count as emitted,
/// and the webhook module, whose event names are a separate public contract.
fn emitting_source() -> Vec<(String, String)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let test_mod = Regex::new(r"(?m)^#\[cfg\(test\)\]\s*\n\s*(pub(\(crate\))?\s+)?mod \w+")
        .expect("test module pattern");
    let mut out = Vec::new();
    for entry in WalkDir::new(&root).into_iter().filter_map(Result::ok) {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }
        let rel = path
            .strip_prefix(&root)
            .expect("under src")
            .to_string_lossy()
            .replace('\\', "/");
        if rel.starts_with("services/webhooks/") || rel == "sync/tests.rs" {
            continue;
        }
        let mut src = fs::read_to_string(path).expect("read source");
        if let Some(m) = test_mod.find(&src) {
            src.truncate(m.start());
        }
        out.push((rel, src));
    }
    out
}

/// The manifest that owns an event type, by its prefix: `group.*` sits in
/// `group_membership.json`. None for a prefix that names no aggregate.
fn owning_aggregate(event_type: &str) -> Option<SyncAggregate> {
    let prefix = event_type.split('.').next().unwrap_or("");
    let prefix = if prefix == "group" {
        "group_membership"
    } else {
        prefix
    };
    all_aggregates().into_iter().find(|a| a.as_str() == prefix)
}

/// Every event type a manifest lists appears in the code that emits it. A
/// listed type the code no longer writes (as `asset.linked` was once links
/// moved to `ticket_asset`) fails here.
#[test]
fn every_listed_event_type_is_emitted() {
    let literal = Regex::new(r#""([a-z_]+\.[a-z_.]+)""#).expect("literal pattern");
    let mut in_code: HashSet<String> = HashSet::new();
    for (_, src) in emitting_source() {
        in_code.extend(literal.captures_iter(&src).map(|c| c[1].to_string()));
    }
    let mut missing = Vec::new();
    for agg in all_aggregates() {
        for ev in load_manifest(agg.as_str()).events {
            if !in_code.contains(&ev.type_) {
                missing.push(format!("{}.json: {}", agg.as_str(), ev.type_));
            }
        }
    }
    assert!(missing.is_empty(), "listed but never emitted: {missing:#?}");
}

/// Every event type written through `SyncEmit { event_type: "..." }` or an
/// emit helper's `SyncOp::X, "..."` argument is listed in its aggregate's
/// manifest. Types chosen at runtime (an `if` or `match` feeding
/// `event_type`) aren't seen here; the check above still covers them.
#[test]
fn every_emitted_event_type_is_listed() {
    let emits = [
        Regex::new(r#"event_type:\s*"([a-z_]+\.[a-z_.]+)""#).expect("field pattern"),
        Regex::new(r#"SyncOp::\w+\s*,\s*"([a-z_]+\.[a-z_.]+)""#).expect("helper pattern"),
    ];
    let mut unlisted = Vec::new();
    for (rel, src) in emitting_source() {
        for re in &emits {
            for c in re.captures_iter(&src) {
                let event_type = &c[1];
                let Some(agg) = owning_aggregate(event_type) else {
                    continue;
                };
                let listed = load_manifest(agg.as_str())
                    .events
                    .iter()
                    .any(|e| e.type_ == event_type);
                if !listed {
                    unlisted.push(format!("{event_type} ({rel})"));
                }
            }
        }
    }
    assert!(unlisted.is_empty(), "emitted but not listed: {unlisted:#?}");
}

fn asset_manifest_fields() -> BTreeSet<String> {
    load_manifest("asset").fields.keys().cloned().collect()
}

fn keys(value: &serde_json::Value) -> BTreeSet<String> {
    value
        .as_object()
        .expect("a JSON object")
        .keys()
        .cloned()
        .collect()
}

/// The asset payload, as built and as it lands in `sync_actions`, has
/// exactly the manifest's fields. Bootstrap sends the same payload.
#[test]
fn asset_payload_fields_match_the_manifest() {
    let db = common::TestDb::new();
    let pool = db.pool_with_size(2);
    let seeded = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    let reference = "test:sync_model_registry";

    let asset = run_in_workspace(&pool, reference, seeded.a.workspace_id, |c| {
        create_device(
            c,
            NewAsset {
                name: "Manifest check".to_string(),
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
            },
        )
    })
    .expect("create an asset");

    let expected = asset_manifest_fields();
    assert_eq!(
        keys(&asset_sync_payload(&asset)),
        expected,
        "asset_sync_payload"
    );

    let mut conn = pool.get().expect("conn");
    let emitted: serde_json::Value =
        with_actor_bypass_context(&mut conn, &ActorContext::system(reference), |c| {
            sync_actions::table
                .filter(sync_actions::aggregate_id.eq(asset.id.to_string()))
                .filter(sync_actions::event_type.eq("asset.created"))
                .select(sync_actions::data)
                .first(c)
        })
        .expect("the asset.created row");
    assert_eq!(keys(&emitted), expected, "the asset.created row's data");
}

/// A lifecycle event as it lands in `sync_actions` has exactly the
/// manifest's fields, the named statuses on each side included.
#[test]
fn lifecycle_event_payload_fields_match_the_manifest() {
    let db = common::TestDb::new();
    let pool = db.pool_with_size(2);
    let seeded = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    let reference = "test:sync_model_registry";

    let event = run_in_workspace(&pool, reference, seeded.a.workspace_id, |c| {
        backend::repository::asset_lifecycle::create(
            c,
            NewAsset {
                name: "Event manifest check".to_string(),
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
            },
            None,
            backend::models::AssetStatus::InStock,
            Some(backend::repository::asset_lifecycle::FirstEvent {
                reason: None,
                metadata: serde_json::json!({}),
                actor_uuid: None,
            }),
        )
        .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))
    })
    .expect("create an asset with its first event")
    .1
    .expect("the first event");

    let mut conn = pool.get().expect("conn");
    let emitted: serde_json::Value =
        with_actor_bypass_context(&mut conn, &ActorContext::system(reference), |c| {
            sync_actions::table
                .filter(sync_actions::aggregate_id.eq(event.id.to_string()))
                .filter(sync_actions::event_type.eq("asset_lifecycle_event.created"))
                .select(sync_actions::data)
                .first(c)
        })
        .expect("the asset_lifecycle_event.created row");
    let expected: BTreeSet<String> = load_manifest("asset_lifecycle_event")
        .fields
        .keys()
        .cloned()
        .collect();
    assert_eq!(keys(&emitted), expected);
}

/// The app's lazy fetch builds pool rows with the manifest's fields, the
/// same as bootstrap and the live stream.
#[test]
fn lazy_asset_rows_match_the_manifest() {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../frontend/src/sync/referenceFetchers.ts");
    let ts = fs::read_to_string(&path).expect("read referenceFetchers.ts");
    let start = ts
        .find("function toAssetCacheRow(")
        .expect("toAssetCacheRow");
    let body_start = start + ts[start..].find("return {").expect("returned row");
    let body = &ts[body_start..body_start + ts[body_start..].find("\n  }").expect("end of row")];
    let fields: BTreeSet<String> = Regex::new(r"(?m)^\s+(\w+):")
        .expect("key pattern")
        .captures_iter(body)
        .map(|c| c[1].to_string())
        .collect();
    assert_eq!(fields, asset_manifest_fields(), "toAssetCacheRow");
}

/// The place payloads, as they land in `sync_actions` and as the bootstrap
/// sends them, have exactly their manifests' fields; a delete names only the
/// row.
#[test]
fn place_payload_fields_match_the_manifests() {
    use backend::repository::places::{contacts, locations, sites, PlaceReader};
    let db = common::TestDb::new();
    let pool = db.pool_with_size(2);
    let seeded = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    let reference = "test:sync_model_registry";
    let ws = seeded.a.workspace_id;
    let staff = PlaceReader::Staff;

    let snapshot = run_in_workspace(&pool, reference, ws, |c| {
        let made = (|| {
            let site = sites::create(
                c,
                &staff,
                sites::SiteInput {
                    name: "Manifest check".into(),
                    street: Some("1 Main St".into()),
                    notes: Some("Never sent".into()),
                    ..Default::default()
                },
            )?;
            let room = locations::create(
                c,
                &staff,
                site.id,
                locations::LocationInput {
                    name: "Room".into(),
                    ..Default::default()
                },
            )?;
            contacts::replace(
                c,
                &staff,
                site.id,
                vec![contacts::ContactInput {
                    user_uuid: seeded.a.member_uuid,
                    role: None,
                    priority: None,
                }],
                None,
            )?;
            locations::delete(c, &staff, room.id)?;
            Ok::<_, backend::repository::places::PlaceError>(())
        })();
        made.map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))?;
        Ok((
            sites::snapshot_rows(c, &staff)?,
            contacts::snapshot_rows(c, &staff)?,
        ))
    })
    .expect("places");

    let mut conn = pool.get().expect("conn");
    let emitted: Vec<(String, serde_json::Value)> =
        with_actor_bypass_context(&mut conn, &ActorContext::system(reference), |c| {
            sync_actions::table
                .filter(diesel::dsl::sql::<diesel::sql_types::Bool>(
                    "aggregate::text IN ('site', 'site_location', 'site_contact')",
                ))
                .order(sync_actions::sync_id.asc())
                .select((sync_actions::event_type, sync_actions::data))
                .load(c)
        })
        .expect("the place rows");
    let fields =
        |name: &str| -> BTreeSet<String> { load_manifest(name).fields.keys().cloned().collect() };
    for (event, data) in &emitted {
        let aggregate = event.split('.').next().expect("a prefix");
        if event.ends_with(".deleted") || event.ends_with(".removed") {
            assert_eq!(keys(data), BTreeSet::from(["id".to_string()]), "{event}");
        } else {
            assert_eq!(keys(data), fields(aggregate), "{event}");
        }
    }
    let seen: BTreeSet<&str> = emitted.iter().map(|(e, _)| e.as_str()).collect();
    assert!(seen.contains("site.created") && seen.contains("site_location.created"));
    assert!(seen.contains("site_contact.added") && seen.contains("site_location.deleted"));
    let (site_rows, contact_rows) = snapshot;
    assert_eq!(
        keys(&site_rows[0]),
        fields("site"),
        "the site bootstrap row"
    );
    assert_eq!(
        keys(&contact_rows[0]),
        fields("site_contact"),
        "the contact bootstrap row"
    );
}

/// A ticket's place record, live and in the bootstrap, has exactly the
/// manifest's fields (ids and flags, no address); a removal names only the
/// ticket.
#[test]
fn ticket_place_payload_fields_match_the_manifest() {
    use backend::models::{AddressParts, NewTicket, Ticket};
    use backend::repository::places::ticket_places::{self, GivenPin, PlaceInput, PlaceSource};
    use backend::repository::places::PlaceReader;
    let db = common::TestDb::new();
    let pool = db.pool_with_size(2);
    let seeded = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    let reference = "test:sync_model_registry";
    let ws = seeded.a.workspace_id;
    let staff = PlaceReader::Staff;

    let snapshot = run_in_workspace(&pool, reference, ws, |c| {
        let state = backend::repository::workflow_states::default_state(c)?;
        let ticket: Ticket = diesel::insert_into(backend::schema::tickets::table)
            .values(&NewTicket {
                title: "Manifest check".to_string(),
                workflow_state_id: state.id,
                ..Default::default()
            })
            .get_result(c)?;
        let made = (|| {
            let input = PlaceInput {
                source: PlaceSource::Typed {
                    address: AddressParts {
                        street: Some("1 Main St".into()),
                        ..Default::default()
                    },
                    pin: Some(GivenPin::Manual {
                        latitude: 1.0,
                        longitude: 2.0,
                    }),
                },
                residential: None,
            };
            ticket_places::set_place(c, &staff, ticket.id, &input, None, None)?;
            ticket_places::set_place(c, &staff, ticket.id, &input, None, None)?;
            let rows = ticket_places::snapshot_rows(c, &staff)?;
            ticket_places::clear_place(c, &staff, ticket.id)?;
            Ok::<_, backend::repository::places::PlaceError>(rows)
        })();
        made.map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))
    })
    .expect("a ticket place");

    let mut conn = pool.get().expect("conn");
    let emitted: Vec<(String, serde_json::Value)> =
        with_actor_bypass_context(&mut conn, &ActorContext::system(reference), |c| {
            sync_actions::table
                .filter(diesel::dsl::sql::<diesel::sql_types::Bool>(
                    "aggregate::text = 'ticket_place'",
                ))
                .order(sync_actions::sync_id.asc())
                .select((sync_actions::event_type, sync_actions::data))
                .load(c)
        })
        .expect("the ticket place rows");
    let fields: BTreeSet<String> = load_manifest("ticket_place")
        .fields
        .keys()
        .cloned()
        .collect();
    let seen: Vec<&str> = emitted.iter().map(|(e, _)| e.as_str()).collect();
    assert_eq!(
        seen,
        [
            ticket_places::ADDED,
            ticket_places::CHANGED,
            ticket_places::REMOVED
        ]
    );
    for (event, data) in &emitted {
        if event == ticket_places::REMOVED {
            assert_eq!(
                keys(data),
                BTreeSet::from(["ticket_id".to_string()]),
                "{event}"
            );
        } else {
            assert_eq!(keys(data), fields, "{event}");
        }
    }
    assert_eq!(keys(&snapshot[0]), fields, "the bootstrap row");
}

/// The data classes a payload field may carry.
const FIELD_CLASSES: [&str; 3] = ["key", "identity", "content"];

/// Identity outside the `user` aggregate, each with the audit finding that
/// covers it. History keeps these values for ever; the slice that strips one
/// from the payload deletes its line. None today.
const IDENTITY_OUTSIDE_USER: &[(&str, &str)] = &[];

/// Every row and event field of every manifest, with its entry, as
/// `aggregate.field`.
fn all_fields(m: &Manifest) -> Vec<(String, &serde_json::Value)> {
    m.fields
        .iter()
        .chain(m.event_fields.iter())
        .map(|(k, v)| (format!("{}.{k}", m.name), v))
        .collect()
}

#[test]
fn every_payload_field_has_a_data_class() {
    let mut bad = Vec::new();
    for agg in all_aggregates() {
        let m = load_manifest(agg.as_str());
        for key in m.fields.keys() {
            if m.event_fields.contains_key(key) {
                bad.push(format!("{}.{key}: in both fields and event_fields", m.name));
            }
        }
        for (name, entry) in all_fields(&m) {
            let mut entries = vec![(name.clone(), entry)];
            if let Some(nested) = entry.get("fields").and_then(|f| f.as_object()) {
                entries.extend(nested.iter().map(|(k, v)| (format!("{name}.{k}"), v)));
            }
            for (name, entry) in entries {
                let class = entry.get("class").and_then(|c| c.as_str());
                if !class.is_some_and(|c| FIELD_CLASSES.contains(&c)) {
                    bad.push(format!("{name}: class {class:?}"));
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "payload fields without a data class (key, identity or content): {bad:#?}"
    );
}

/// Identity lives in the person store and reaches clients through the `user`
/// aggregate. Anywhere else it is a copy history keeps.
#[test]
fn identity_is_on_the_user_aggregate_only() {
    let mut found = BTreeSet::new();
    for agg in all_aggregates() {
        if agg == SyncAggregate::User {
            continue;
        }
        let m = load_manifest(agg.as_str());
        for (name, entry) in all_fields(&m) {
            if entry.get("class").and_then(|c| c.as_str()) == Some("identity") {
                found.insert(name);
            }
        }
    }
    let listed: BTreeSet<String> = IDENTITY_OUTSIDE_USER
        .iter()
        .map(|(f, _)| f.to_string())
        .collect();
    let unlisted: Vec<&String> = found.difference(&listed).collect();
    assert!(
        unlisted.is_empty(),
        "identity fields outside the user aggregate (send the person's key instead): \
         {unlisted:?}"
    );
    let stale: Vec<&String> = listed.difference(&found).collect();
    assert!(
        stale.is_empty(),
        "IDENTITY_OUTSIDE_USER entries no payload carries any more; delete them: {stale:?}"
    );
}

/// The top-level `"key":` entries of the JSON object literal that opens at
/// `src[open]`.
fn literal_keys(src: &str, open: usize) -> Vec<String> {
    let bytes = src.as_bytes();
    let key = Regex::new(r#"^"([A-Za-z_0-9]+)"\s*:"#).expect("key pattern");
    let (mut depth, mut in_str, mut keys) = (0usize, false, Vec::new());
    let mut i = open;
    while i < bytes.len() {
        let ch = bytes[i];
        if in_str {
            if ch == b'\\' {
                i += 2;
                continue;
            }
            if ch == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        match ch {
            b'"' => {
                if depth == 1 {
                    if let Some(c) = key.captures(&src[i..]) {
                        keys.push(c[1].to_string());
                    }
                }
                in_str = true;
            }
            b'{' | b'[' | b'(' => depth += 1,
            b'}' | b']' | b')' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
        i += 1;
    }
    keys
}

/// Every key of a `json!({...})` literal written as a `SyncEmit`'s `data` is
/// declared in its aggregate's manifest. Payloads built elsewhere are checked
/// at runtime by `emit::record` in the paths the tests run; this reaches the
/// literal ones no test runs.
#[test]
fn every_literal_payload_key_is_declared() {
    let block = Regex::new(r"SyncEmit\s*\{").expect("block pattern");
    let aggregate = Regex::new(r"SyncAggregate::(\w+)").expect("aggregate pattern");
    let data_field = Regex::new(r"\bdata\s*[:,}]").expect("data field pattern");
    let literal =
        Regex::new(r"^data\s*:\s*(?:serde_json::)?json!\s*\(\s*\{").expect("literal pattern");
    let by_variant: Vec<(String, SyncAggregate)> = all_aggregates()
        .into_iter()
        .map(|a| (format!("{a:?}"), a))
        .collect();
    let mut undeclared = Vec::new();
    for (rel, src) in emitting_source() {
        for m in block.find_iter(&src) {
            let rest = &src[m.end()..(m.end() + 4000).min(src.len())];
            let Some(variant) = aggregate.captures(&rest[..600.min(rest.len())]) else {
                continue;
            };
            let Some(agg) = by_variant
                .iter()
                .find(|(v, _)| v == &variant[1])
                .map(|(_, a)| *a)
            else {
                continue;
            };
            // The block's own `data` field; a shorthand `data,` or a call
            // is checked at runtime instead.
            let Some(field) = data_field.find(rest) else {
                continue;
            };
            let Some(d) = literal.find(&rest[field.start()..]) else {
                continue;
            };
            let manifest = load_manifest(agg.as_str());
            for key in literal_keys(rest, field.start() + d.end() - 1) {
                if !manifest.fields.contains_key(&key) && !manifest.event_fields.contains_key(&key)
                {
                    undeclared.push(format!("{}.{key} ({rel})", agg.as_str()));
                }
            }
        }
    }
    assert!(
        undeclared.is_empty(),
        "payload keys no manifest declares: {undeclared:#?}"
    );
}
