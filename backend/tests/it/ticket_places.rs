//! A ticket's place (location 1.2, P7): link plus copy, the pin correction
//! that follows to open tickets, the address change that asks, the closed
//! ticket that never changes, the list filters, the history line, the
//! erasure rule purge runs, what the card suggests for a ticket with no
//! place, and the home marker set by hand.
//!
//! The workspace has Head office (14 Church St, Richmond VIC 3121, pinned)
//! with Level 2 and Studio B inside it, an agent, and the seeded member as
//! the requester.

use actix_web::dev::Service;
use actix_web::http::{Method, StatusCode};
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use diesel::prelude::*;
use serde_json::{json, Value};
use uuid::Uuid;

use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::{
    Claims, NewTicket, Site, SiteLocation, Ticket, TicketPlace, TicketUpdate, WorkflowStateCategory,
};
use backend::repository::places::locations::{self, LocationInput};
use backend::repository::places::sites::{self, SiteEdit, SiteInput};
use backend::repository::places::ticket_places::{self, PlaceInput, PlaceSource};
use backend::repository::places::{PlaceError, PlaceReader};
use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
use backend::sync::actor::ActorContext;
use backend::sync::session::{pin_workspace, run_in_workspace, with_actor_bypass_context};

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:ticket_places";

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    agent: Uuid,
    requester: Uuid,
    site: Site,
    level: SiteLocation,
    studio: SiteLocation,
}

/// Run `f` in the fixture's workspace, a place refusal as an error.
fn places<T>(
    pool: &TestPool,
    ws: i32,
    f: impl FnOnce(&mut backend::db::DbConnection) -> Result<T, PlaceError>,
) -> T {
    let mut out = None;
    run_in_workspace(pool, REF, ws, |c| {
        out = Some(f(c));
        Ok(())
    })
    .expect("run in the workspace");
    out.expect("ran").expect("the places write")
}

fn seed(db: &common::TestDb) -> Fixture {
    common::ensure_test_keyring();
    let pool = db.pool_with_size(6);
    let ws = common::seed_two_workspaces(&mut pool.get().expect("conn")).a;
    let agent = common::insert_plain_user(&mut pool.get().expect("conn"), "Place Agent");
    run_in_workspace(&pool, REF, ws.workspace_id, |c| {
        add_membership(
            c,
            ws.workspace_id,
            agent,
            "agent",
            SeatWriteAuthority::ControlPlane,
        )
    })
    .expect("seat the agent");
    let (site, level, studio) = places(&pool, ws.workspace_id, |c| {
        let staff = PlaceReader::Staff;
        let site = sites::create(
            c,
            &staff,
            SiteInput {
                name: "Head office".into(),
                street: Some("14 Church St".into()),
                city: Some("Richmond".into()),
                region: Some("VIC".into()),
                postal_code: Some("3121".into()),
                country: Some("Australia".into()),
                ..Default::default()
            },
        )?;
        let site = sites::set_pin(c, &staff, site.id, -37.8136, 144.9631)?;
        let level = locations::create(
            c,
            &staff,
            site.id,
            LocationInput {
                name: "Level 2".into(),
                ..Default::default()
            },
        )?;
        let studio = locations::create(
            c,
            &staff,
            site.id,
            LocationInput {
                name: "Studio B".into(),
                parent_id: Some(level.id),
                ..Default::default()
            },
        )?;
        Ok((site, level, studio))
    });
    Fixture {
        requester: ws.member_uuid,
        pool,
        ws,
        agent,
        site,
        level,
        studio,
    }
}

/// A ticket, open or closed, requested by `requester`.
fn ticket(f: &Fixture, requester: Option<Uuid>, closed: bool) -> i32 {
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let state = if closed {
            backend::repository::workflow_states::first_in_category(c, WorkflowStateCategory::Done)?
        } else {
            backend::repository::workflow_states::default_state(c)?
        };
        let t: Ticket = diesel::insert_into(backend::schema::tickets::table)
            .values(&NewTicket {
                title: "Leaking tap".to_string(),
                workflow_state_id: state.id,
                requester_uuid: requester,
                ..Default::default()
            })
            .get_result(c)?;
        Ok(t.id)
    })
    .expect("a ticket")
}

fn close(f: &Fixture, ticket_id: i32) {
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let done = backend::repository::workflow_states::first_in_category(
            c,
            WorkflowStateCategory::Done,
        )?;
        backend::repository::tickets::update_ticket_partial(
            c,
            ticket_id,
            TicketUpdate {
                workflow_state_id: Some(done.id),
                ..Default::default()
            },
            None,
        )
        .map(|_| ())
        .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))
    })
    .expect("close the ticket");
}

fn set(f: &Fixture, ticket_id: i32, source: PlaceSource) -> TicketPlace {
    places(&f.pool, f.ws.workspace_id, |c| {
        ticket_places::set_place(
            c,
            &PlaceReader::Staff,
            ticket_id,
            &PlaceInput {
                source,
                residential: None,
            },
            None,
            None,
        )
    })
}

fn at_site(f: &Fixture, location_id: Option<i32>) -> PlaceSource {
    PlaceSource::Site {
        site_id: Some(f.site.id),
        location_id,
    }
}

fn stored(f: &Fixture, ticket_id: i32) -> Option<TicketPlace> {
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::schema::ticket_places::table
            .find(ticket_id)
            .select(TicketPlace::as_select())
            .first(c)
            .optional()
    })
    .expect("read the place")
}

/// `(event_type, ticket_id, data)` of every ticket place record, oldest
/// first.
fn place_events(f: &Fixture) -> Vec<(String, i32, Value)> {
    use backend::schema::sync_actions;
    let rows: Vec<(String, String, Value)> =
        run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
            sync_actions::table
                .filter(diesel::dsl::sql::<diesel::sql_types::Bool>(
                    "aggregate::text = 'ticket_place'",
                ))
                .order(sync_actions::sync_id.asc())
                .select((
                    sync_actions::event_type,
                    sync_actions::aggregate_id,
                    sync_actions::data,
                ))
                .load(c)
        })
        .expect("the place records");
    rows.into_iter()
        .map(|(e, id, data)| (e, id.parse().expect("a ticket id"), data))
        .collect()
}

fn events_named(f: &Fixture, event: &str) -> Vec<i32> {
    place_events(f)
        .into_iter()
        .filter(|(e, _, _)| e == event)
        .map(|(_, id, _)| id)
        .collect()
}

/// `method uri` as `viewer` through the ticket, ticket place and places
/// routes: status and JSON body (null when empty).
async fn call(
    f: &Fixture,
    viewer: Uuid,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let (status, raw) = call_raw(f, viewer, method, uri, body).await;
    (status, serde_json::from_str(&raw).unwrap_or(Value::Null))
}

async fn call_raw(
    f: &Fixture,
    viewer: Uuid,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, String) {
    let claims = Claims {
        sub: viewer.to_string(),
        name: "Viewer".to_string(),
        email: format!("{viewer}@example.com"),
        platform_role: "user".to_string(),
        scope: "full".to_string(),
        sid: None,
        workspace_uuid: None,
        exp: (chrono::Utc::now().timestamp() + 3600) as usize,
        iat: chrono::Utc::now().timestamp() as usize,
        file_path: None,
    };
    let workspace = WorkspaceContext {
        workspace_id: f.ws.workspace_id,
        workspace_uuid: f.ws.workspace_uuid,
        slug: f.ws.slug.clone(),
        name: f.ws.slug.clone(),
        organisation_id: None,
        custom_domain: None,
    };
    let corr = Uuid::now_v7();
    let actor = ActorContext::user(viewer, Some(corr)).with_workspace(f.ws.workspace_id);
    let app = http_test::init_service(
        App::new()
            .app_data(web::Data::new(f.pool.clone()))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                req.extensions_mut().insert(claims.clone());
                req.extensions_mut()
                    .insert(RequestContext::new(corr, actor.clone()));
                srv.call(req)
            })
            .service(
                web::scope("/api")
                    .configure(backend::handlers::ticket_places::config)
                    .configure(backend::handlers::tickets::config)
                    .configure(backend::handlers::places::config),
            ),
    )
    .await;
    let mut req = http_test::TestRequest::default().method(method).uri(uri);
    if let Some(body) = body {
        req = req.set_json(body);
    }
    let resp = http_test::call_service(&app, req.to_request()).await;
    let status = resp.status();
    let raw = String::from_utf8(http_test::read_body(resp).await.to_vec()).expect("utf8");
    (status, raw)
}

/// A person's address, written as the directory or a person would.
fn address(f: &Fixture, person: Uuid, kind: &str, street: &str) -> i32 {
    use diesel::sql_types::{Text, Uuid as SqlUuid};
    #[derive(QueryableByName)]
    struct Id {
        #[diesel(sql_type = diesel::sql_types::Integer)]
        id: i32,
    }
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        diesel::sql_query(
            "INSERT INTO user_addresses (user_uuid, address_type, is_primary, street, city, \
             region, postal_code, country) \
             VALUES ($1, $2, false, $3, 'Windsor', 'VIC', '3181', 'Australia') RETURNING id",
        )
        .bind::<SqlUuid, _>(person)
        .bind::<Text, _>(kind)
        .bind::<Text, _>(street)
        .get_result::<Id>(c)
        .map(|r| r.id)
    })
    .expect("an address")
}

#[actix_web::test]
async fn a_site_is_linked_and_its_address_pin_and_path_copied() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let t = ticket(&f, Some(f.requester), false);

    let (status, got) = call(
        &f,
        f.agent,
        Method::PUT,
        &format!("/api/tickets/{t}/place"),
        Some(json!({ "site_id": f.site.id, "location_id": f.studio.id })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["label"], "Head office › Level 2 › Studio B");
    assert_eq!(got["site_id"], f.site.id);
    assert_eq!(got["location_id"], f.studio.id);
    assert_eq!(got["address"], "14 Church St, Richmond VIC 3121, Australia");
    assert_eq!(
        got["latitude"], -37.8136,
        "the site's pin, Studio B has none"
    );
    assert_eq!(got["precision"], "manual");
    assert_eq!(got["origin"], "site");
    assert_eq!(got["residential"], false);
    assert_eq!(got["site_moved"], Value::Null);
    assert_eq!(
        got["address_hash"].as_str(),
        f.site.address_hash.as_deref(),
        "a copy hashes as its site does"
    );

    // A location alone names its site.
    let (status, got) = call(
        &f,
        f.agent,
        Method::PUT,
        &format!("/api/tickets/{t}/place"),
        Some(json!({ "location_id": f.level.id })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["label"], "Head office › Level 2");
    assert_eq!(got["site_id"], f.site.id);
    assert_eq!(
        events_named(&f, ticket_places::ADDED)
            .into_iter()
            .chain(events_named(&f, ticket_places::CHANGED))
            .collect::<Vec<_>>(),
        vec![t, t]
    );

    let (status, read) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/tickets/{t}/place"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(read["label"], "Head office › Level 2");

    let (status, _) = call(
        &f,
        f.agent,
        Method::DELETE,
        &format!("/api/tickets/{t}/place"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(stored(&f, t).is_none());
    let (status, _) = call(
        &f,
        f.agent,
        Method::DELETE,
        &format!("/api/tickets/{t}/place"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "nothing left to take off");
    assert_eq!(events_named(&f, ticket_places::REMOVED), vec![t]);
}

#[actix_web::test]
async fn an_address_a_pin_or_a_search_candidate_is_a_copy_alone() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let t = ticket(&f, Some(f.requester), false);
    let uri = format!("/api/tickets/{t}/place");

    let (status, got) = call(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({
            "address": { "street": " 12 High St ", "city": "Windsor", "postal_code": "3181" },
            "pin": { "latitude": -37.856, "longitude": 144.992 }
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["origin"], "typed");
    assert_eq!(got["street"], "12 High St");
    assert_eq!(got["site_id"], Value::Null);
    assert_eq!(got["label"], Value::Null);
    assert_eq!(got["residential"], true, "an unnamed address is a home");
    assert_eq!(got["precision"], "manual");

    let (status, got) = call(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({
            "address": { "street": "100 St Georges Terrace" },
            "candidate": {
                "label": "100 St Georges Terrace, Perth WA 6000",
                "precision": "house",
                "position": { "lat": -31.95448, "lon": 115.85782 },
                "place_confirmed": true,
                "approximate": false,
                "source": "Test G-NAF",
                "locality": "Perth",
                "postcode": "6000",
                "region": "WA",
                "country": "AU"
            },
            "residential": false
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["address"], "100 St Georges Terrace, Perth WA 6000, AU");
    assert_eq!(got["precision"], "house");
    assert_eq!(got["geocode_source"], "Test G-NAF");
    assert_eq!(got["residential"], false, "staff said it's a business");

    let (status, got) = call(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({ "pin": { "latitude": -33.87, "longitude": 151.21 } })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["origin"], "pin");
    assert_eq!(got["address"], Value::Null);
    assert_eq!(got["has_point"], true);

    for (body, code) in [
        (json!({}), "REQUIRED"),
        (json!({ "address": { "street": "  " } }), "EMPTY"),
        (
            json!({ "site_id": f.site.id, "pin": { "latitude": 1.0, "longitude": 1.0 } }),
            "ONE_PLACE",
        ),
        (
            json!({ "pin": { "latitude": 95.0, "longitude": 1.0 } }),
            "INVALID",
        ),
        (
            json!({ "address": { "street": "x".repeat(300) } }),
            "TOO_LONG",
        ),
    ] {
        let (status, got) = call(&f, f.agent, Method::PUT, &uri, Some(body.clone())).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}: {got}");
        assert_eq!(got["code"], code, "{body}: {got}");
    }
    let (status, _) = call(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({ "site_id": 999_999 })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "a site that doesn't exist");
}

#[actix_web::test]
async fn a_persons_address_is_copied_only_where_the_caller_may_read_it() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let t = ticket(&f, Some(f.requester), false);
    let uri = format!("/api/tickets/{t}/place");
    let home = address(&f, f.requester, "home", "12 High St");
    let work = address(&f, f.requester, "work", "1 Office Rd");
    let colleague = common::insert_plain_user(&mut f.pool.get().expect("conn"), "Colleague");
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        add_membership(
            c,
            f.ws.workspace_id,
            colleague,
            "agent",
            SeatWriteAuthority::ControlPlane,
        )
    })
    .expect("seat the colleague");
    let theirs = address(&f, colleague, "home", "9 Quiet Lane");

    let (status, got) = call(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({ "address_id": home })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["origin"], "person_address");
    assert_eq!(got["origin_type"], "home");
    assert_eq!(got["origin_person_uuid"], f.requester.to_string());
    assert_eq!(got["residential"], true);
    assert_eq!(got["street"], "12 High St");

    let (status, got) = call(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({ "address_id": work })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["residential"], false, "a work address is a business");

    // A colleague's home answers as an address that doesn't exist.
    let (status, refused) = call_raw(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({ "address_id": theirs })),
    )
    .await;
    let (_, missing) = call_raw(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({ "address_id": 999_999 })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(refused, missing);
    assert!(!refused.contains("Quiet Lane"));
    assert_eq!(
        stored(&f, t).expect("kept").street.as_deref(),
        Some("1 Office Rd")
    );
}

#[actix_web::test]
async fn a_closed_ticket_keeps_its_place() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let t = ticket(&f, Some(f.requester), false);
    set(&f, t, at_site(&f, None));
    close(&f, t);
    let before = stored(&f, t).expect("a place");
    let uri = format!("/api/tickets/{t}/place");

    for (method, uri, body) in [
        (
            Method::PUT,
            uri.clone(),
            Some(json!({ "pin": { "latitude": 1.0, "longitude": 1.0 } })),
        ),
        (Method::DELETE, uri.clone(), None),
        (Method::POST, format!("{uri}/refresh"), None),
    ] {
        let (status, got) = call(&f, f.agent, method.clone(), &uri, body).await;
        assert_eq!(status, StatusCode::CONFLICT, "{method} {uri}: {got}");
        assert_eq!(got["code"], "TICKET_CLOSED");
    }
    // Nor does a pin correction reach it.
    places(&f.pool, f.ws.workspace_id, |c| {
        sites::set_pin(c, &PlaceReader::Staff, f.site.id, -37.9, 145.1)
    });
    let after = stored(&f, t).expect("a place");
    assert_eq!(
        (after.latitude, after.longitude, after.updated_at),
        (before.latitude, before.longitude, before.updated_at)
    );
    // A new place on a closed ticket is refused too.
    let other = ticket(&f, None, true);
    let (status, _) = call(
        &f,
        f.agent,
        Method::PUT,
        &format!("/api/tickets/{other}/place"),
        Some(json!({ "site_id": f.site.id })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(stored(&f, other).is_none());
}

#[actix_web::test]
async fn a_pin_correction_follows_to_open_tickets_at_the_same_address_only() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let open = ticket(&f, None, false);
    let in_studio = ticket(&f, None, false);
    let closed = ticket(&f, None, false);
    let elsewhere = ticket(&f, None, false);
    set(&f, open, at_site(&f, None));
    set(&f, in_studio, at_site(&f, Some(f.studio.id)));
    set(&f, closed, at_site(&f, None));
    close(&f, closed);
    set(
        &f,
        elsewhere,
        PlaceSource::Typed {
            address: backend::models::AddressParts {
                street: Some("14 Church St".into()),
                city: Some("Richmond".into()),
                ..Default::default()
            },
            pin: None,
        },
    );

    places(&f.pool, f.ws.workspace_id, |c| {
        sites::set_pin(c, &PlaceReader::Staff, f.site.id, -37.8200, 144.9800)
    });
    for t in [open, in_studio] {
        let p = stored(&f, t).expect("a place");
        assert_eq!(
            (p.latitude, p.longitude),
            (Some(-37.82), Some(144.98)),
            "{t}"
        );
    }
    assert_eq!(stored(&f, closed).expect("closed").latitude, Some(-37.8136));
    assert_eq!(stored(&f, elsewhere).expect("typed").latitude, None);
    let mut followed = events_named(&f, ticket_places::PIN_FOLLOWED);
    followed.sort();
    assert_eq!(followed, vec![open, in_studio]);

    // Studio B gets its own pin: the ticket there takes it, and keeps it
    // when the site's moves again.
    places(&f.pool, f.ws.workspace_id, |c| {
        locations::set_pin(
            c,
            &PlaceReader::Staff,
            f.studio.id,
            Some((-37.8211, 144.9811)),
        )
    });
    places(&f.pool, f.ws.workspace_id, |c| {
        sites::set_pin(c, &PlaceReader::Staff, f.site.id, -37.8300, 144.9900)
    });
    assert_eq!(
        stored(&f, in_studio).expect("studio").latitude,
        Some(-37.8211)
    );
    assert_eq!(stored(&f, open).expect("open").latitude, Some(-37.83));
    // Cleared as wrong: the open copy loses it too.
    places(&f.pool, f.ws.workspace_id, |c| {
        sites::clear_pin(c, &PlaceReader::Staff, f.site.id)
    });
    assert_eq!(stored(&f, open).expect("open").latitude, None);
    assert_eq!(
        stored(&f, in_studio).expect("studio").latitude,
        Some(-37.8211)
    );

    // A site with no fixed address: its copies hash to nothing, as it does,
    // and still follow.
    let van = places(&f.pool, f.ws.workspace_id, |c| {
        let van = sites::create(
            c,
            &PlaceReader::Staff,
            SiteInput {
                name: "Van 2".into(),
                kind: Some("vehicle".into()),
                ..Default::default()
            },
        )?;
        sites::set_pin(c, &PlaceReader::Staff, van.id, -37.70, 145.00)
    });
    let job = ticket(&f, None, false);
    set(
        &f,
        job,
        PlaceSource::Site {
            site_id: Some(van.id),
            location_id: None,
        },
    );
    assert_eq!(stored(&f, job).expect("van").address_hash, None);
    places(&f.pool, f.ws.workspace_id, |c| {
        sites::set_pin(c, &PlaceReader::Staff, van.id, -37.71, 145.01)
    });
    assert_eq!(stored(&f, job).expect("van").latitude, Some(-37.71));

    // A site with no pin yet, whose copy was placed on its own (geocoded in
    // the write): a pin set on another location there leaves the copy's
    // alone, and the site's own pin, once set, replaces it.
    let (depot, dock) = places(&f.pool, f.ws.workspace_id, |c| {
        let depot = sites::create(
            c,
            &PlaceReader::Staff,
            SiteInput {
                name: "Depot".into(),
                street: Some("77 Quarry Rd".into()),
                city: Some("Laverton North".into()),
                ..Default::default()
            },
        )?;
        let dock = locations::create(
            c,
            &PlaceReader::Staff,
            depot.id,
            LocationInput {
                name: "Dock".into(),
                ..Default::default()
            },
        )?;
        Ok((depot, dock))
    });
    let placed = ticket(&f, None, false);
    places(&f.pool, f.ws.workspace_id, |c| {
        ticket_places::set_place(
            c,
            &PlaceReader::Staff,
            placed,
            &PlaceInput {
                source: PlaceSource::Site {
                    site_id: Some(depot.id),
                    location_id: None,
                },
                residential: None,
            },
            Some(&ticket_places::Geocoded {
                hash: depot.address_hash.clone().expect("hashed"),
                answer: sites::GeocodeAnswer::Pin {
                    latitude: -37.80,
                    longitude: 144.75,
                    precision: "street",
                    source: "Test G-NAF".into(),
                    place_confirmed: true,
                },
            }),
            None,
        )
    });
    assert_eq!(stored(&f, placed).expect("placed").latitude, Some(-37.80));
    places(&f.pool, f.ws.workspace_id, |c| {
        locations::set_pin(c, &PlaceReader::Staff, dock.id, Some((-37.801, 144.751)))
    });
    assert_eq!(
        stored(&f, placed).expect("placed").latitude,
        Some(-37.80),
        "another location's pin leaves it"
    );
    places(&f.pool, f.ws.workspace_id, |c| {
        sites::set_pin(c, &PlaceReader::Staff, depot.id, -37.805, 144.755)
    });
    assert_eq!(stored(&f, placed).expect("placed").latitude, Some(-37.805));
}

#[actix_web::test]
async fn the_correction_reaches_every_open_ticket_of_a_large_site_a_page_at_a_time() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let count = ticket_places::FANOUT_BATCH as usize * 2 + 37;
    let ids: Vec<i32> = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let state = backend::repository::workflow_states::default_state(c)?;
        let rows: Vec<NewTicket> = (0..count)
            .map(|i| NewTicket {
                title: format!("Job {i}"),
                workflow_state_id: state.id,
                ..Default::default()
            })
            .collect();
        diesel::insert_into(backend::schema::tickets::table)
            .values(&rows)
            .returning(backend::schema::tickets::id)
            .get_results(c)
    })
    .expect("tickets");
    places(&f.pool, f.ws.workspace_id, |c| {
        for id in &ids {
            ticket_places::set_place(
                c,
                &PlaceReader::Staff,
                *id,
                &PlaceInput {
                    source: at_site(&f, None),
                    residential: None,
                },
                None,
                None,
            )?;
        }
        Ok(())
    });

    let moved = places(&f.pool, f.ws.workspace_id, |c| {
        let site = sites::set_pin(c, &PlaceReader::Staff, f.site.id, -37.8400, 144.9500)?;
        // Again: nothing left to move.
        ticket_places::follow_site_pin(
            c,
            &PlaceReader::Staff,
            &site,
            ticket_places::Follow::SitePinned,
        )
    });
    assert_eq!(moved, 0, "every place already follows");
    let followed = events_named(&f, ticket_places::PIN_FOLLOWED);
    assert_eq!(followed.len(), count);
    let pinned: i64 = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::schema::ticket_places::table
            .filter(backend::schema::ticket_places::latitude.eq(-37.84))
            .count()
            .get_result(c)
    })
    .expect("count");
    assert_eq!(pinned as usize, count);
}

#[actix_web::test]
async fn an_address_change_asks_and_update_copies_the_site_again() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let open = ticket(&f, None, false);
    let closed = ticket(&f, None, false);
    let typed = ticket(&f, None, false);
    set(&f, open, at_site(&f, Some(f.level.id)));
    set(&f, closed, at_site(&f, None));
    close(&f, closed);
    set(
        &f,
        typed,
        PlaceSource::Pin {
            latitude: -37.0,
            longitude: 145.0,
        },
    );
    let before = stored(&f, open).expect("open");

    let moved = places(&f.pool, f.ws.workspace_id, |c| {
        sites::update(
            c,
            &PlaceReader::Staff,
            f.site.id,
            SiteEdit {
                street: Some(Some("200 Swan St".into())),
                ..Default::default()
            },
        )
    });
    // Respelling the same address is no move.
    places(&f.pool, f.ws.workspace_id, |c| {
        sites::update(
            c,
            &PlaceReader::Staff,
            f.site.id,
            SiteEdit {
                street: Some(Some("200  SWAN st".into())),
                ..Default::default()
            },
        )
    });
    let after = stored(&f, open).expect("open");
    assert_eq!(
        (after.street.clone(), after.latitude, after.updated_at),
        (before.street.clone(), before.latitude, before.updated_at),
        "nothing on the ticket changes until someone answers"
    );
    assert_eq!(events_named(&f, ticket_places::SITE_MOVED), vec![open]);

    let (status, got) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/tickets/{open}/place"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let at: chrono::DateTime<chrono::Utc> =
        serde_json::from_value(got["site_moved"]["at"].clone()).expect("site_moved.at");
    assert_eq!(Some(at), moved.address_changed_at);
    assert_eq!(got["street"], "14 Church St");
    let (_, got) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/tickets/{closed}/place"),
        None,
    )
    .await;
    assert_eq!(
        got["site_moved"],
        Value::Null,
        "a closed ticket doesn't ask"
    );

    // A pin correction for the new address doesn't reach a copy of the old.
    places(&f.pool, f.ws.workspace_id, |c| {
        sites::set_pin(c, &PlaceReader::Staff, f.site.id, -37.82, 145.0)
    });
    assert_eq!(stored(&f, open).expect("open").latitude, before.latitude);

    let (status, got) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/tickets/{open}/place/refresh"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["street"], "200  SWAN st");
    assert_eq!(got["latitude"], -37.82);
    assert_eq!(got["label"], "Head office › Level 2");
    assert_eq!(got["site_moved"], Value::Null);
    let (_, got) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/tickets/{open}/place"),
        None,
    )
    .await;
    assert_eq!(got["site_moved"], Value::Null);

    let (status, got) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/tickets/{typed}/place/refresh"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(got["code"], "NOT_LINKED");
}

/// Keep is the ticket's answer, not one browser's: once anyone answers it,
/// the place stops asking every agent, nothing of the copy changes, and the
/// cards hear a quiet event. A later move asks again, and Update after a
/// Keep copies the site and clears the answer.
#[actix_web::test]
async fn keep_answers_a_sites_move_for_everyone_until_it_moves_again() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let open = ticket(&f, Some(f.requester), false);
    let typed = ticket(&f, Some(f.requester), false);
    let closed = ticket(&f, Some(f.requester), false);
    set(&f, open, at_site(&f, Some(f.level.id)));
    set(&f, closed, at_site(&f, None));
    close(&f, closed);
    set(
        &f,
        typed,
        PlaceSource::Pin {
            latitude: -37.0,
            longitude: 145.0,
        },
    );
    let keep = format!("/api/tickets/{open}/place/keep");
    let read = format!("/api/tickets/{open}/place");

    // Nothing to answer yet: the place reads as it is and nothing is written.
    let before = stored(&f, open).expect("open");
    let (status, got) = call(&f, f.agent, Method::POST, &keep, None).await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["site_moved"], Value::Null);
    let untouched = stored(&f, open).expect("open");
    assert_eq!(untouched.site_move_kept_at, None);
    assert_eq!(untouched.updated_at, before.updated_at);
    assert!(events_named(&f, ticket_places::SITE_MOVE_KEPT).is_empty());

    let move_to = |street: &'static str| {
        places(&f.pool, f.ws.workspace_id, |c| {
            sites::update(
                c,
                &PlaceReader::Staff,
                f.site.id,
                SiteEdit {
                    street: Some(Some(street.into())),
                    ..Default::default()
                },
            )
        })
    };
    let first = move_to("200 Swan St");
    let (_, got) = call(&f, f.agent, Method::GET, &read, None).await;
    assert!(got["site_moved"]["at"].is_string(), "{got}");

    let (status, got) = call(&f, f.agent, Method::POST, &keep, None).await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(
        got["site_moved"],
        Value::Null,
        "the answer stops the question"
    );
    assert_eq!(got["street"], "14 Church St", "and the copy stays");
    let kept = stored(&f, open).expect("open");
    assert_eq!(kept.site_move_kept_at, first.address_changed_at);
    assert_eq!(kept.address_hash, before.address_hash);
    assert_eq!(events_named(&f, ticket_places::SITE_MOVE_KEPT), vec![open]);

    // Another agent reading the ticket isn't asked either.
    let other = common::insert_plain_user(&mut f.pool.get().expect("conn"), "Second Agent");
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        add_membership(
            c,
            f.ws.workspace_id,
            other,
            "agent",
            SeatWriteAuthority::ControlPlane,
        )
    })
    .expect("a second agent");
    let (status, got) = call(&f, other, Method::GET, &read, None).await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["site_moved"], Value::Null, "{got}");

    // Keep twice writes once.
    call(&f, other, Method::POST, &keep, None).await;
    assert_eq!(events_named(&f, ticket_places::SITE_MOVE_KEPT), vec![open]);

    // The site moves again: a later move, so the question comes back.
    let second = move_to("9 Bridge Rd");
    assert!(second.address_changed_at > first.address_changed_at);
    let (_, got) = call(&f, other, Method::GET, &read, None).await;
    let at: chrono::DateTime<chrono::Utc> =
        serde_json::from_value(got["site_moved"]["at"].clone()).expect("site_moved.at");
    assert_eq!(Some(at), second.address_changed_at);

    // Keep, then Update: the copy is the site's again and the answer is gone.
    call(&f, f.agent, Method::POST, &keep, None).await;
    let (status, got) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/tickets/{open}/place/refresh"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["street"], "9 Bridge Rd");
    assert_eq!(stored(&f, open).expect("open").site_move_kept_at, None);

    // No site to follow, and a closed ticket's place never changes.
    let (status, got) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/tickets/{typed}/place/keep"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{got}");
    assert_eq!(got["code"], "NOT_LINKED");
    let (status, got) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/tickets/{closed}/place/keep"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{got}");
    assert_eq!(got["code"], "TICKET_CLOSED");
}

/// The map's jobs layer reads a job where the ticket says it is: at its site
/// while the copy matches it, and at the copy once the site has moved, both
/// while nobody has answered and after Keep, until Update copies the site
/// again (A7). My day's street and Open in Maps read this layer.
#[actix_web::test]
async fn a_job_whose_site_moved_stands_at_its_copy_on_the_map_until_update() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let kept = ticket(&f, Some(f.requester), false);
    let updated = ticket(&f, Some(f.requester), false);
    set(&f, kept, at_site(&f, None));
    set(&f, updated, at_site(&f, None));
    let copy = stored(&f, kept).expect("kept");

    // The group holding `id` in the jobs layer.
    let group_of = |got: &Value, id: i32| -> Value {
        got["jobs"]
            .as_array()
            .expect("jobs")
            .iter()
            .find(|g| {
                g["jobs"]
                    .as_array()
                    .is_some_and(|jobs| jobs.iter().any(|j| j["ticket_id"] == id))
            })
            .cloned()
            .unwrap_or(Value::Null)
    };
    let pins = "/api/places/pins?layers=jobs";
    let site_key = format!("site:{}", f.site.id);

    let (status, got) = call(&f, f.agent, Method::GET, pins, None).await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(group_of(&got, kept)["key"], site_key.as_str(), "{got}");

    places(&f.pool, f.ws.workspace_id, |c| {
        sites::update(
            c,
            &PlaceReader::Staff,
            f.site.id,
            SiteEdit {
                street: Some(Some("200 Swan St".into())),
                ..Default::default()
            },
        )
    });

    // Unanswered: both jobs stand at the address they copied, together.
    let (_, got) = call(&f, f.agent, Method::GET, pins, None).await;
    let group = group_of(&got, kept);
    assert_eq!(
        group["key"],
        format!("address:{}", copy.address_hash.clone().expect("a hash")).as_str(),
        "{got}"
    );
    assert_eq!(group["street"], "14 Church St");
    assert_eq!(group["latitude"], copy.latitude.expect("a pin"));
    assert_eq!(group_of(&got, updated)["key"], group["key"]);

    // Keep is the same answer on the map.
    let (status, got) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/tickets/{kept}/place/keep"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    // Update copies the site again, and that job is at the site once more.
    let (status, got) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/tickets/{updated}/place/refresh"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");

    let (_, got) = call(&f, f.agent, Method::GET, pins, None).await;
    assert_eq!(group_of(&got, kept)["street"], "14 Church St", "{got}");
    let at_site = group_of(&got, updated);
    assert_eq!(at_site["key"], site_key.as_str(), "{got}");
    assert_eq!(at_site["street"], "200 Swan St");
}

#[actix_web::test]
async fn a_deleted_location_leaves_the_copy_and_its_path() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let t = ticket(&f, None, false);
    set(&f, t, at_site(&f, Some(f.studio.id)));
    places(&f.pool, f.ws.workspace_id, |c| {
        locations::delete(c, &PlaceReader::Staff, f.level.id)
    });
    let p = stored(&f, t).expect("kept");
    assert_eq!(p.location_id, None);
    assert_eq!(p.site_id, Some(f.site.id));
    assert_eq!(p.label.as_deref(), Some("Head office › Level 2 › Studio B"));
    assert_eq!(events_named(&f, ticket_places::LOCATION_DELETED), vec![t]);
    let data = place_events(&f)
        .into_iter()
        .rfind(|(e, _, _)| e == ticket_places::LOCATION_DELETED)
        .map(|(_, _, d)| d)
        .expect("the record");
    assert_eq!(data["location_id"], Value::Null);
}

#[actix_web::test]
async fn the_list_finds_jobs_at_a_site_a_location_or_an_address_for_staff_only() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let at_level = ticket(&f, Some(f.requester), false);
    let at_studio = ticket(&f, Some(f.requester), false);
    let at_site_only = ticket(&f, Some(f.requester), false);
    let home_a = ticket(&f, Some(f.requester), false);
    let home_b = ticket(&f, Some(f.requester), false);
    let _nowhere = ticket(&f, Some(f.requester), false);
    set(&f, at_level, at_site(&f, Some(f.level.id)));
    set(&f, at_studio, at_site(&f, Some(f.studio.id)));
    set(&f, at_site_only, at_site(&f, None));
    let home = |street: &str| PlaceSource::Typed {
        address: backend::models::AddressParts {
            street: Some(street.into()),
            city: Some("Windsor".into()),
            postal_code: Some("3181".into()),
            ..Default::default()
        },
        pin: None,
    };
    let a = set(&f, home_a, home("12 High St"));
    let b = set(&f, home_b, home("12  high st"));
    assert_eq!(a.address_hash, b.address_hash, "one address, written twice");
    // Closed after the place was set: still a job there.
    close(&f, home_b);

    let ids = |body: &Value| -> Vec<i64> {
        let mut out: Vec<i64> = body["data"]
            .as_array()
            .expect("data")
            .iter()
            .map(|t| t["id"].as_i64().expect("id"))
            .collect();
        out.sort();
        out
    };
    let list = |query: String| format!("/api/tickets/paginated?pageSize=100&{query}");
    let hash = a.address_hash.clone().expect("hashed");
    let hash_param: String = url_encode(&hash);

    let (status, got) = call(
        &f,
        f.agent,
        Method::GET,
        &list(format!("siteId={}", f.site.id)),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(
        ids(&got),
        vec![at_level as i64, at_studio as i64, at_site_only as i64]
    );
    assert_eq!(got["total"], 3);
    let (_, got) = call(
        &f,
        f.agent,
        Method::GET,
        &list(format!("locationId={}", f.level.id)),
        None,
    )
    .await;
    assert_eq!(
        ids(&got),
        vec![at_level as i64, at_studio as i64],
        "Level 2 and inside it"
    );
    let (_, got) = call(
        &f,
        f.agent,
        Method::GET,
        &list(format!("location_id={}", f.studio.id)),
        None,
    )
    .await;
    assert_eq!(ids(&got), vec![at_studio as i64]);
    let (_, got) = call(
        &f,
        f.agent,
        Method::GET,
        &list(format!("addressHash={hash_param}")),
        None,
    )
    .await;
    assert_eq!(ids(&got), vec![home_a as i64, home_b as i64]);

    // The requester asked for every one of these tickets, and sees each in
    // the list; filtered by place they see none, whatever the value.
    let (_, all) = call(&f, f.requester, Method::GET, &list(String::new()), None).await;
    assert_eq!(all["total"], 6);
    for query in [
        format!("siteId={}", f.site.id),
        "siteId=999999".to_string(),
        format!("locationId={}", f.level.id),
        format!("addressHash={hash_param}"),
        "addressHash=v1%3Anothing".to_string(),
    ] {
        let (status, got) = call(&f, f.requester, Method::GET, &list(query.clone()), None).await;
        assert_eq!(status, StatusCode::OK, "{query}: {got}");
        assert_eq!(got["total"], 0, "{query}");
        assert_eq!(got["data"], json!([]), "{query}");
    }
}

fn url_encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[actix_web::test]
async fn history_says_the_place_changed_and_never_what_it_is() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let t = ticket(&f, Some(f.requester), false);
    let uri = format!("/api/tickets/{t}/place");
    let home = address(&f, f.requester, "home", "12 High St");
    for body in [
        json!({ "address_id": home }),
        json!({ "site_id": f.site.id, "location_id": f.studio.id }),
    ] {
        let (status, got) = call(&f, f.agent, Method::PUT, &uri, Some(body)).await;
        assert_eq!(status, StatusCode::OK, "{got}");
    }
    places(&f.pool, f.ws.workspace_id, |c| {
        sites::set_pin(c, &PlaceReader::Staff, f.site.id, -37.82, 144.98)
    });
    places(&f.pool, f.ws.workspace_id, |c| {
        sites::update(
            c,
            &PlaceReader::Staff,
            f.site.id,
            SiteEdit {
                street: Some(Some("200 Swan St".into())),
                ..Default::default()
            },
        )
    });
    let (status, _) = call(&f, f.agent, Method::DELETE, &uri, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, got) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/tickets/{t}/activity"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    let mut seen: Vec<String> = got["events"]
        .as_array()
        .expect("events")
        .iter()
        .filter(|e| e["aggregate"] == "ticket_place")
        .map(|e| e["event_type"].as_str().expect("type").to_string())
        .collect();
    seen.reverse();
    assert_eq!(
        seen,
        vec![
            ticket_places::ADDED,
            ticket_places::CHANGED,
            ticket_places::REMOVED
        ],
        "the follow and the move are someone else's change"
    );
    let text = got.to_string();
    for secret in [
        "High St",
        "Windsor",
        "3181",
        "Church St",
        "Studio B",
        "-37.8",
    ] {
        assert!(!text.contains(secret), "history names {secret}: {text}");
    }

    // The audit log records which columns changed, never their values.
    let audit: Vec<Value> = {
        let mut conn = f.pool.get().expect("conn");
        with_actor_bypass_context(&mut conn, &ActorContext::system(REF), |c| {
            use backend::schema::audit_log;
            audit_log::table
                .filter(audit_log::table_name.eq("ticket_places"))
                .select(diesel::dsl::sql::<diesel::sql_types::Jsonb>(
                    "jsonb_build_array(before_jsonb, after_jsonb)",
                ))
                .load::<Value>(c)
        })
        .expect("the audit rows")
    };
    assert!(!audit.is_empty(), "the place's writes are audited");
    let text = serde_json::to_string(&audit).expect("json");
    for secret in [
        "High St",
        "Windsor",
        "3181",
        "Church St",
        "Studio B",
        "-37.8",
        "v1:",
    ] {
        assert!(!text.contains(secret), "the audit log names {secret}");
    }
}

/// Purge `person` as the retention worker does.
fn purge(f: &Fixture, person: Uuid) {
    let mut conn = f.pool.get().expect("conn");
    with_actor_bypass_context(&mut conn, &ActorContext::system(REF), |c| {
        pin_workspace(c, f.ws.workspace_id)?;
        backend::repository::users::purge_user(&person, c, None)
    })
    .expect("purge");
}

fn site_row(f: &Fixture, id: i32) -> Site {
    places(&f.pool, f.ws.workspace_id, |c| {
        Ok(sites::get(c, &PlaceReader::System, id)?.expect("the site"))
    })
}

#[actix_web::test]
async fn purge_coarsens_the_persons_homes_to_suburb_and_postcode() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let person = f.requester;
    let staff = PlaceReader::Staff;
    let home_addr = address(&f, person, "home", "12 High St");
    let work_addr = address(&f, person, "work", "1 Office Rd");

    // Their home as a site, with a room pinned.
    let (home_site, room) = places(&f.pool, f.ws.workspace_id, |c| {
        let site = sites::create(
            c,
            &staff,
            SiteInput {
                name: "Jane's place".into(),
                street: Some("12 High St".into()),
                city: Some("Windsor".into()),
                region: Some("VIC".into()),
                postal_code: Some("3181".into()),
                residential: true,
                origin_person_uuid: Some(person),
                ..Default::default()
            },
        )?;
        let site = sites::set_pin(c, &staff, site.id, -37.856, 144.992)?;
        let room = locations::create(
            c,
            &staff,
            site.id,
            LocationInput {
                name: "Study".into(),
                latitude: Some(-37.8561),
                longitude: Some(144.9921),
                ..Default::default()
            },
        )?;
        Ok((site, room))
    });

    let by_address = |kind: i32| PlaceSource::PersonAddress {
        person,
        pin: None,
        address_type: if kind == home_addr { "home" } else { "work" }.into(),
        address: backend::models::AddressParts {
            street: Some(
                if kind == home_addr {
                    "12 High St"
                } else {
                    "1 Office Rd"
                }
                .into(),
            ),
            city: Some("Windsor".into()),
            region: Some("VIC".into()),
            postal_code: Some("3181".into()),
            country: Some("Australia".into()),
        },
    };
    let typed = |street: &str| PlaceSource::Typed {
        address: backend::models::AddressParts {
            street: Some(street.into()),
            city: Some("Windsor".into()),
            postal_code: Some("3181".into()),
            ..Default::default()
        },
        pin: Some(ticket_places::GivenPin::Manual {
            latitude: -37.856,
            longitude: 144.992,
        }),
    };

    // Their studio, chosen as a business place before anyone marked it
    // their home.
    let studio_site = places(&f.pool, f.ws.workspace_id, |c| {
        sites::create(
            c,
            &staff,
            SiteInput {
                name: "Jane's studio".into(),
                street: Some("3 Loft Lane".into()),
                city: Some("Windsor".into()),
                postal_code: Some("3181".into()),
                origin_person_uuid: Some(person),
                ..Default::default()
            },
        )
    });
    let at_studio_then_home = ticket(&f, None, false);
    set(
        &f,
        at_studio_then_home,
        PlaceSource::Site {
            site_id: Some(studio_site.id),
            location_id: None,
        },
    );
    assert!(!stored(&f, at_studio_then_home).expect("placed").residential);
    places(&f.pool, f.ws.workspace_id, |c| {
        sites::update(
            c,
            &staff,
            studio_site.id,
            SiteEdit {
                residential: Some(true),
                ..Default::default()
            },
        )
    });

    let home_open = ticket(&f, Some(person), false);
    let home_closed = ticket(&f, Some(person), false);
    let work_copy = ticket(&f, Some(person), false);
    let at_office = ticket(&f, Some(person), false);
    let at_their_site = ticket(&f, None, false);
    let typed_on_theirs = ticket(&f, Some(person), false);
    let pin_on_theirs = ticket(&f, Some(person), false);
    let typed_on_others = ticket(&f, None, false);
    set(&f, home_open, by_address(home_addr));
    set(&f, home_closed, by_address(home_addr));
    close(&f, home_closed);
    set(&f, work_copy, by_address(work_addr));
    set(&f, at_office, at_site(&f, None));
    set(
        &f,
        at_their_site,
        PlaceSource::Site {
            site_id: Some(home_site.id),
            location_id: Some(room.id),
        },
    );
    set(&f, typed_on_theirs, typed("12 High St"));
    set(
        &f,
        pin_on_theirs,
        PlaceSource::Pin {
            latitude: -37.856,
            longitude: 144.992,
        },
    );
    set(&f, typed_on_others, typed("40 Other St"));
    let office_before = stored(&f, at_office).expect("office");
    let work_before = stored(&f, work_copy).expect("work");
    let others_before = stored(&f, typed_on_others).expect("others");
    let full_hash = stored(&f, home_open).expect("home").address_hash;

    purge(&f, person);

    for t in [home_open, home_closed, typed_on_theirs] {
        let p = stored(&f, t).expect("coarsened, not removed");
        assert_eq!(p.street, None, "{t}");
        assert_eq!(p.city.as_deref(), Some("Windsor"), "{t}");
        assert_eq!(p.postal_code.as_deref(), Some("3181"), "{t}");
        assert_eq!((p.latitude, p.longitude), (None, None), "{t}");
        assert_eq!(p.geocode_source, None, "{t}");
        assert_eq!(p.origin_person_uuid, None, "{t}");
        assert_ne!(
            p.address_hash, full_hash,
            "{t}: the old hash no longer joins"
        );
        assert!(p.residential, "{t}");
    }
    let linked = stored(&f, at_their_site).expect("their site's job");
    assert_eq!(linked.street, None);
    assert_eq!(linked.latitude, None);
    assert_eq!(linked.site_id, Some(home_site.id));
    let renamed = format!("Home #{}, Windsor", home_site.id);
    assert_eq!(linked.label.as_deref(), Some(renamed.as_str()));
    assert!(
        stored(&f, pin_on_theirs).is_none(),
        "nothing was left to keep"
    );
    let late = stored(&f, at_studio_then_home).expect("their studio's job");
    assert_eq!(
        late.street, None,
        "linked to their home, whatever its own flag"
    );
    assert_eq!(late.city.as_deref(), Some("Windsor"));
    assert_eq!(site_row(&f, studio_site.id).street, None);

    // Business places, and a home that isn't theirs, are kept whole.
    for (t, before) in [
        (at_office, office_before),
        (work_copy, work_before),
        (typed_on_others, others_before),
    ] {
        let after = stored(&f, t).expect("kept");
        assert_eq!(
            (after.street, after.latitude, after.address_hash),
            (before.street, before.latitude, before.address_hash),
            "{t}"
        );
    }

    let site = site_row(&f, home_site.id);
    assert_eq!(site.street, None);
    assert_eq!(site.city.as_deref(), Some("Windsor"));
    assert_eq!(site.postal_code.as_deref(), Some("3181"));
    assert_eq!(site.latitude, None);
    assert_eq!(site.origin_person_uuid, None);
    assert_eq!(site.name, renamed, "a home's name can say whose it was");
    assert_eq!(site.geocoded_hash, site.address_hash, "never placed again");
    let room_after = places(&f.pool, f.ws.workspace_id, |c| {
        Ok(locations::get(c, &PlaceReader::System, room.id)?.expect("the room"))
    });
    assert_eq!((room_after.latitude, room_after.longitude), (None, None));
    assert_eq!(room_after.name, format!("Room #{}", room.id));
    let unchanged = site_row(&f, f.site.id);
    assert_eq!(unchanged.street.as_deref(), Some("14 Church St"));

    // The records of the erasure name no address, and history leaves them
    // out.
    let erased: Vec<(i32, Value)> = place_events(&f)
        .into_iter()
        .filter(|(e, _, _)| e == ticket_places::ERASED)
        .map(|(_, t, d)| (t, d))
        .collect();
    let mut erased_ids: Vec<i32> = erased.iter().map(|(t, _)| *t).collect();
    erased_ids.sort();
    let mut expected = vec![
        home_open,
        home_closed,
        at_their_site,
        typed_on_theirs,
        pin_on_theirs,
        at_studio_then_home,
    ];
    expected.sort();
    assert_eq!(erased_ids, expected);
    let text = serde_json::to_string(&erased).expect("json");
    for secret in ["High St", "Windsor", "3181", "-37.85"] {
        assert!(!text.contains(secret), "an erasure record names {secret}");
    }
    let (_, got) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/tickets/{home_open}/activity"),
        None,
    )
    .await;
    assert!(
        !got.to_string().contains(ticket_places::ERASED),
        "history leaves the erasure out"
    );
}

#[actix_web::test]
async fn purge_before_any_place_exists_changes_nothing_and_succeeds() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let t = ticket(&f, Some(f.requester), false);
    address(&f, f.requester, "home", "12 High St");
    let every_workspace: i64 = {
        let mut conn = f.pool.get().expect("conn");
        with_actor_bypass_context(&mut conn, &ActorContext::system(REF), |c| {
            backend::schema::ticket_places::table.count().get_result(c)
        })
        .expect("count")
    };
    assert_eq!(every_workspace, 0, "no place anywhere yet");

    purge(&f, f.requester);

    assert!(place_events(&f).is_empty());
    assert!(stored(&f, t).is_none());
    // The place written after the purge is an ordinary one.
    let p = set(&f, t, at_site(&f, None));
    assert_eq!(p.street.as_deref(), Some("14 Church St"));
    let erased = places(&f.pool, f.ws.workspace_id, |c| {
        backend::repository::places::erasure::purge_person(c, &PlaceReader::System, Uuid::now_v7())
    });
    assert_eq!(erased, Default::default(), "no one tied to any place");
}

#[actix_web::test]
async fn a_requester_reads_and_writes_no_tickets_place() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let placed = ticket(&f, Some(f.requester), false);
    let bare = ticket(&f, Some(f.requester), false);
    set(&f, placed, at_site(&f, Some(f.studio.id)));
    let before = stored(&f, placed).expect("a place");

    let (_, none) = call_raw(
        &f,
        f.requester,
        Method::GET,
        &format!("/api/tickets/{bare}/place"),
        None,
    )
    .await;
    for (method, uri, body) in [
        (Method::GET, format!("/api/tickets/{placed}/place"), None),
        (
            Method::PUT,
            format!("/api/tickets/{placed}/place"),
            Some(json!({ "pin": { "latitude": 1.0, "longitude": 1.0 } })),
        ),
        (
            Method::PUT,
            format!("/api/tickets/{bare}/place"),
            Some(json!({ "site_id": f.site.id })),
        ),
        (Method::DELETE, format!("/api/tickets/{placed}/place"), None),
        (
            Method::POST,
            format!("/api/tickets/{placed}/place/refresh"),
            None,
        ),
        (
            Method::POST,
            format!("/api/tickets/{placed}/place/keep"),
            None,
        ),
        (
            Method::PATCH,
            format!("/api/tickets/{placed}/place"),
            Some(json!({ "residential": true })),
        ),
        (
            Method::GET,
            format!("/api/tickets/{bare}/place/suggestion"),
            None,
        ),
    ] {
        let (status, body) = call_raw(&f, f.requester, method.clone(), &uri, body).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{method} {uri}: {body}");
        assert_eq!(body, none, "{method} {uri} reads as a ticket with no place");
    }
    let after = stored(&f, placed).expect("kept");
    assert_eq!(after.updated_at, before.updated_at);
    assert!(stored(&f, bare).is_none());
}

// ---- What the card suggests, and the home marker ----------------------------

/// Where `person` works, written as a profile holds it. Nothing in the app
/// writes the columns yet (`03-decisions.md`, Places core), so the test
/// writes the row itself.
fn works_at(f: &Fixture, person: Uuid, site_id: Option<i32>, location_id: Option<i32>) {
    use diesel::sql_types::{Integer, Nullable, Uuid as SqlUuid};
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        diesel::sql_query(
            "INSERT INTO user_profiles (user_uuid, custom_fields, directory_synced, site_id, \
             location_id) VALUES ($1, '{}'::jsonb, false, $2, $3) \
             ON CONFLICT (workspace_id, user_uuid) \
             DO UPDATE SET site_id = EXCLUDED.site_id, location_id = EXCLUDED.location_id",
        )
        .bind::<SqlUuid, _>(person)
        .bind::<Nullable<Integer>, _>(site_id)
        .bind::<Nullable<Integer>, _>(location_id)
        .execute(c)
        .map(|_| ())
    })
    .expect("where they work");
}

/// A site of `client_id` in Laverton North, `status` as given.
fn client_site(f: &Fixture, client_id: i32, name: &str, status: &str) -> Site {
    places(&f.pool, f.ws.workspace_id, |c| {
        let site = sites::create(
            c,
            &PlaceReader::Staff,
            SiteInput {
                name: name.into(),
                street: Some("2 Boundary Rd".into()),
                city: Some("Laverton North".into()),
                region: Some("VIC".into()),
                postal_code: Some("3026".into()),
                country: Some("Australia".into()),
                status: Some(status.into()),
                client_id: Some(client_id),
                ..Default::default()
            },
        )?;
        sites::set_pin(c, &PlaceReader::Staff, site.id, -37.8536, 144.7642)
    })
}

async fn suggestion(f: &Fixture, ticket_id: i32) -> Value {
    let (status, got) = call(
        f,
        f.agent,
        Method::GET,
        &format!("/api/tickets/{ticket_id}/place/suggestion"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    got
}

/// The suggested layer places the open jobs with no place where their card
/// would, writes nothing, and gives a person's own address only to the
/// technician the job is assigned to.
#[actix_web::test]
async fn the_map_suggests_a_site_to_all_staff_and_a_home_only_to_the_assignee() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let t = ticket(&f, Some(f.requester), false);
    let closed = ticket(&f, Some(f.requester), true);
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::user_contact::create_address(
            c,
            f.requester,
            &backend::models::UserAddressInput {
                address_type: "home".into(),
                is_primary: true,
                street: Some("27 Earl St".into()),
                city: Some("Windsor".into()),
                region: None,
                postal_code: None,
                country: None,
                label: None,
            },
            None,
            None,
            false,
        )
        .map(|_| ())
    })
    .expect("their address");
    let assign = |to: Option<Uuid>| {
        run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
            use backend::schema::tickets;
            diesel::update(tickets::table.filter(tickets::id.eq_any([t, closed])))
                .set(tickets::assignee_uuid.eq(to))
                .execute(c)
                .map(|_| ())
        })
        .expect("assign the job")
    };
    let suggested = async |who: Uuid| -> Value {
        let uri = "/api/places/pins?layers=jobs,suggested";
        let (status, got) = call(&f, who, Method::GET, uri, None).await;
        assert_eq!(status, StatusCode::OK, "{got}");
        assert_eq!(got["jobs"], json!([]), "a suggestion is no job's place");
        got["suggested"].clone()
    };
    let admin = f.ws.admin_uuid;

    // Nobody's job yet: no browser of the map is shown a home.
    assert_eq!(suggested(f.agent).await, json!([]));
    assert_eq!(suggested(admin).await, json!([]));

    assign(Some(f.agent));
    let got = suggested(f.agent).await;
    assert_eq!(got[0]["street"], "27 Earl St", "{got}");
    assert_eq!(got[0]["residential"], true);
    assert_eq!(
        got[0]["jobs"],
        json!([{ "ticket_id": t, "location_id": null }]),
        "the closed job suggests nothing"
    );
    assert_eq!(suggested(admin).await, json!([]), "not their job");
    assert_eq!(suggested(f.requester).await, json!([]), "staff only");

    // A colleague's job names no home to an agent, who can't read a
    // colleague's contact details; an administrator can.
    let colleague = |role: &str| {
        run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
            use backend::schema::workspace_members as m;
            diesel::update(m::table.filter(m::user_uuid.eq(f.requester)))
                .set(m::role.eq(role))
                .execute(c)
                .map(|_| ())
        })
        .expect("their role")
    };
    colleague("agent");
    assert_eq!(suggested(f.agent).await, json!([]), "a colleague's home");
    assign(Some(admin));
    assert_eq!(suggested(admin).await[0]["street"], "27 Earl St");
    colleague("member");
    assign(Some(f.agent));

    // Where they work is the workspace's own place, for every technician.
    works_at(&f, f.requester, Some(f.site.id), Some(f.studio.id));
    for who in [f.agent, admin] {
        let got = suggested(who).await;
        assert_eq!(got[0]["key"], format!("site:{}", f.site.id), "{got}");
        assert_eq!(got[0]["jobs"][0]["location_id"], f.studio.id);
    }
    assert!(place_events(&f).is_empty(), "a suggestion writes nothing");
    assert!(stored(&f, t).is_none());

    // Chosen, it is the job's place and no longer a suggestion.
    set(&f, t, at_site(&f, None));
    let uri = "/api/places/pins?layers=jobs,suggested";
    let (_, got) = call(&f, f.agent, Method::GET, uri, None).await;
    assert_eq!(got["suggested"], json!([]), "{got}");
    assert_eq!(got["jobs"][0]["jobs"][0]["ticket_id"], t);
}

#[actix_web::test]
async fn the_card_suggests_where_they_work_then_their_clients_only_site_then_their_address() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let t = ticket(&f, Some(f.requester), false);
    let staff = PlaceReader::Staff;

    // 3. No client and no work site: their own address, which the card
    // reads under the contact rule.
    let got = suggestion(&f, t).await;
    assert_eq!(got["kind"], "own_address", "{got}");
    assert_eq!(got["person_uuid"], f.requester.to_string());

    // 1. Where they work: the copy choosing it would make, path and pin.
    works_at(&f, f.requester, Some(f.site.id), Some(f.studio.id));
    let got = suggestion(&f, t).await;
    assert_eq!(got["kind"], "work_site", "{got}");
    assert_eq!(got["site_id"], f.site.id);
    assert_eq!(got["location_id"], f.studio.id);
    assert_eq!(got["label"], "Head office › Level 2 › Studio B");
    assert_eq!(got["address"], "14 Church St, Richmond VIC 3121, Australia");
    assert_eq!(got["has_point"], true);
    assert_eq!(got["residential"], false);
    assert_eq!(got["client"], Value::Null);
    assert!(place_events(&f).is_empty(), "a suggestion writes nothing");
    assert!(stored(&f, t).is_none());

    // A work site that isn't active falls through: here, to their address.
    places(&f.pool, f.ws.workspace_id, |c| {
        sites::update(
            c,
            &staff,
            f.site.id,
            SiteEdit {
                status: Some("closed".into()),
                ..Default::default()
            },
        )
    });
    assert_eq!(suggestion(&f, t).await["kind"], "own_address");
    places(&f.pool, f.ws.workspace_id, |c| {
        sites::update(
            c,
            &staff,
            f.site.id,
            SiteEdit {
                status: Some("active".into()),
                ..Default::default()
            },
        )
    });

    // 2. A client with one active site: that site, named with its client.
    // A planned site doesn't count.
    let acme = places(&f.pool, f.ws.workspace_id, |c| {
        backend::repository::places::clients::create(
            c,
            &staff,
            backend::repository::places::clients::ClientInput {
                name: "Acme Plumbing".into(),
                ..Default::default()
            },
        )
    });
    places(&f.pool, f.ws.workspace_id, |c| {
        backend::repository::places::clients::set_person_client(
            c,
            &staff,
            f.requester,
            Some(acme.id),
            backend::models::ClientSource::Manual,
        )
    });
    works_at(&f, f.requester, None, None);
    let depot = client_site(&f, acme.id, "Acme Depot", "active");
    client_site(&f, acme.id, "Acme Yard", "planned");
    let got = suggestion(&f, t).await;
    assert_eq!(got["kind"], "client_site", "{got}");
    assert_eq!(got["site_id"], depot.id);
    assert_eq!(got["location_id"], Value::Null);
    assert_eq!(got["label"], "Acme Depot");
    assert_eq!(got["client"]["name"], "Acme Plumbing");

    // Two active sites and no work site: nothing, and never their home.
    let warehouse = client_site(&f, acme.id, "Acme Warehouse", "active");
    assert_eq!(suggestion(&f, t).await["kind"], "none");

    // Where they work comes first, whatever their client has.
    works_at(&f, f.requester, Some(warehouse.id), None);
    let got = suggestion(&f, t).await;
    assert_eq!(got["kind"], "work_site", "{got}");
    assert_eq!(got["site_id"], warehouse.id);
    assert_eq!(got["client"]["name"], "Acme Plumbing");

    // An archived work site falls through to the client's only active site.
    places(&f.pool, f.ws.workspace_id, |c| {
        sites::archive(c, &staff, warehouse.id)
    });
    let got = suggestion(&f, t).await;
    assert_eq!(got["kind"], "client_site", "{got}");
    assert_eq!(got["site_id"], depot.id);

    // A client with no active site: nothing, since they have a client.
    places(&f.pool, f.ws.workspace_id, |c| {
        sites::archive(c, &staff, depot.id)
    });
    assert_eq!(suggestion(&f, t).await["kind"], "none");

    // Use for this job is the picker's write: the place is the preview.
    works_at(&f, f.requester, Some(f.site.id), Some(f.level.id));
    let preview = suggestion(&f, t).await;
    let uri = format!("/api/tickets/{t}/place");
    let (status, placed) = call(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({ "site_id": preview["site_id"], "location_id": preview["location_id"] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{placed}");
    for key in [
        "site_id",
        "location_id",
        "label",
        "address",
        "latitude",
        "longitude",
    ] {
        assert_eq!(placed[key], preview[key], "{key}");
    }

    // A ticket with a place, a closed one and one with no requester are
    // suggested nothing.
    assert_eq!(suggestion(&f, t).await["kind"], "none");
    let closed = ticket(&f, Some(f.requester), true);
    assert_eq!(suggestion(&f, closed).await["kind"], "none");
    let nobodys = ticket(&f, None, false);
    assert_eq!(suggestion(&f, nobodys).await["kind"], "none");
}

#[actix_web::test]
async fn the_home_marker_is_set_by_hand_on_an_address_or_a_pin_only() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let t = ticket(&f, Some(f.requester), false);
    let uri = format!("/api/tickets/{t}/place");
    let mark = |residential: bool| Some(json!({ "residential": residential }));

    // A typed address is a home until staff say otherwise.
    let (status, got) = call(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({ "address": { "street": "100 St Georges Terrace", "city": "Perth" } })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["residential"], true);
    let before = stored(&f, t).expect("placed");

    // A requester is refused as for a ticket with no place, and nothing
    // changes.
    let (_, none) = call_raw(
        &f,
        f.requester,
        Method::GET,
        &format!(
            "/api/tickets/{}/place",
            ticket(&f, Some(f.requester), false)
        ),
        None,
    )
    .await;
    let (status, refused) = call_raw(&f, f.requester, Method::PATCH, &uri, mark(false)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(refused, none);
    assert!(stored(&f, t).expect("kept").residential);

    // "This is a business": the marker alone changes; the copy stays.
    let (status, got) = call(&f, f.agent, Method::PATCH, &uri, mark(false)).await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["residential"], false);
    let after = stored(&f, t).expect("kept");
    assert!(!after.residential);
    assert_eq!(after.street, before.street);
    assert_eq!(after.address_hash, before.address_hash);
    assert_eq!(after.origin, before.origin);
    assert_eq!(
        events_named(&f, ticket_places::CHANGED),
        vec![t],
        "one change, as Place changed"
    );
    let (_, _, data) = place_events(&f).pop().expect("the change");
    assert_eq!(data["residential"], false);
    assert!(!data.to_string().contains("Georges"), "ids and flags only");

    // Marked as it is: nothing is written.
    let (status, _) = call(&f, f.agent, Method::PATCH, &uri, mark(false)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(events_named(&f, ticket_places::CHANGED).len(), 1);

    // History says the place changed, never what it is.
    let (status, got) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/tickets/{t}/activity"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    let seen: Vec<&str> = got["events"]
        .as_array()
        .expect("events")
        .iter()
        .filter(|e| e["aggregate"] == "ticket_place")
        .map(|e| e["event_type"].as_str().expect("type"))
        .collect();
    assert_eq!(seen, vec![ticket_places::CHANGED, ticket_places::ADDED]);
    assert!(!got.to_string().contains("Georges"));

    // And back: "This is someone's home".
    let (status, got) = call(&f, f.agent, Method::PATCH, &uri, mark(true)).await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["residential"], true);

    // A pin alone takes the marker too.
    let (status, _) = call(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({ "pin": { "latitude": -31.95, "longitude": 115.86 } })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, got) = call(&f, f.agent, Method::PATCH, &uri, mark(false)).await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["residential"], false);

    // A site's place takes the site's answer.
    set(&f, t, at_site(&f, None));
    let (status, got) = call(&f, f.agent, Method::PATCH, &uri, mark(true)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{got}");
    assert_eq!(got["field"], "residential");

    // A copy of someone's home address stays a home, by either route; a
    // copy of their work address can be marked one.
    let home = address(&f, f.requester, "home", "12 High St");
    let work = address(&f, f.requester, "work", "1 Office Rd");
    let (status, _) = call(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({ "address_id": home })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, got) = call(&f, f.agent, Method::PATCH, &uri, mark(false)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{got}");
    let (status, got) = call(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({ "address_id": home, "residential": false })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{got}");
    assert!(stored(&f, t).expect("kept").residential);
    let (status, _) = call(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({ "address_id": work })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, got) = call(&f, f.agent, Method::PATCH, &uri, mark(true)).await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["residential"], true);

    // A closed ticket keeps its place, marker and all.
    close(&f, t);
    let (status, got) = call(&f, f.agent, Method::PATCH, &uri, mark(false)).await;
    assert_eq!(status, StatusCode::CONFLICT, "{got}");
}

#[actix_web::test]
async fn an_address_marked_a_business_is_kept_through_the_requesters_erasure() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let business = ticket(&f, Some(f.requester), false);
    let home = ticket(&f, Some(f.requester), false);
    for t in [business, home] {
        let (status, got) = call(
            &f,
            f.agent,
            Method::PUT,
            &format!("/api/tickets/{t}/place"),
            Some(json!({
                "address": { "street": "27 Earl St", "city": "Windsor", "postal_code": "3181" },
                "pin": { "latitude": -37.8561, "longitude": 144.9921 }
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{got}");
    }
    let (status, got) = call(
        &f,
        f.agent,
        Method::PATCH,
        &format!("/api/tickets/{business}/place"),
        Some(json!({ "residential": false })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");

    purge(&f, f.requester);

    let kept = stored(&f, business).expect("kept");
    assert_eq!(kept.street.as_deref(), Some("27 Earl St"));
    assert_eq!(kept.latitude, Some(-37.8561));
    let cut = stored(&f, home).expect("coarsened");
    assert_eq!(cut.street, None);
    assert_eq!(cut.city.as_deref(), Some("Windsor"));
    assert_eq!(cut.latitude, None);
}
