//! Where someone works (location 1.2): a site on a person's profile, and
//! optionally a location inside it, which a ticket's card suggests first.
//!
//! Staff set it over REST for someone whose contact details they may edit,
//! as they set the person's client: an agent a requester's, an admin
//! anyone's. A requester sets nothing, their own included. A home is never
//! a workplace, a person with a client works only at that client's sites or
//! sites with no client, and the location must be inside the site. When a
//! person's client changes, by hand or by a domain, a work site that no
//! longer fits goes in the same write; archiving the site keeps it. When the
//! site moves to another client or becomes a home, the people who no longer
//! fit it go in that write too.

use actix_web::dev::Service;
use actix_web::http::{Method, StatusCode};
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use diesel::prelude::*;
use serde_json::{json, Value};
use uuid::Uuid;

use backend::db::DbConnection;
use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::{Claims, ClientSource};
use backend::repository::addresses::{self, Trust};
use backend::repository::places::clients::{self, ClientInput};
use backend::repository::places::locations::{self, LocationInput};
use backend::repository::places::sites::{self, SiteEdit, SiteInput};
use backend::repository::places::work_sites::{self, WorkSite};
use backend::repository::places::PlaceReader;
use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
use backend::sync::actor::ActorContext;
use backend::sync::session::run_in_workspace;

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:work_sites";

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    agent: Uuid,
    /// A second agent: one agent doesn't edit another's details.
    other_agent: Uuid,
    /// A requester (the seeded member).
    requester: Uuid,
}

fn seed(db: &common::TestDb) -> Fixture {
    let pool = db.pool_with_size(4);
    let seeded = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    let mut agents = Vec::new();
    for name in ["Quinn Agent", "Rae Agent"] {
        let agent = common::insert_plain_user(&mut pool.get().expect("conn"), name);
        run_in_workspace(&pool, REF, seeded.a.workspace_id, |c| {
            add_membership(
                c,
                seeded.a.workspace_id,
                agent,
                "agent",
                SeatWriteAuthority::ControlPlane,
            )
        })
        .expect("seat the agent");
        agents.push(agent);
    }
    Fixture {
        pool,
        requester: seeded.a.member_uuid,
        ws: seeded.a,
        agent: agents[0],
        other_agent: agents[1],
    }
}

/// `op` pinned to the fixture's workspace, its own result as it came.
fn pinned<T, E: std::fmt::Debug>(
    f: &Fixture,
    op: impl FnOnce(&mut DbConnection) -> Result<T, E>,
) -> Result<T, E> {
    let mut out = None;
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        out = Some(op(c));
        Ok(())
    })
    .expect("run in the workspace");
    out.expect("ran")
}

/// [`pinned`], expecting success.
fn ok<T, E: std::fmt::Debug>(f: &Fixture, op: impl FnOnce(&mut DbConnection) -> Result<T, E>) -> T {
    pinned(f, op).unwrap_or_else(|e| panic!("{e:?}"))
}

fn make_client(f: &Fixture, name: &str) -> i32 {
    ok(f, |c| {
        clients::create(
            c,
            &PlaceReader::Staff,
            ClientInput {
                name: name.into(),
                ..Default::default()
            },
        )
    })
    .id
}

fn make_site(f: &Fixture, name: &str, client: Option<i32>, residential: bool) -> i32 {
    ok(f, |c| {
        sites::create(
            c,
            &PlaceReader::Staff,
            SiteInput {
                name: name.into(),
                client_id: client,
                residential,
                ..Default::default()
            },
        )
    })
    .id
}

fn make_location(f: &Fixture, site: i32, name: &str) -> i32 {
    ok(f, |c| {
        locations::create(
            c,
            &PlaceReader::Staff,
            site,
            LocationInput {
                name: name.into(),
                ..Default::default()
            },
        )
    })
    .id
}

fn work_of(f: &Fixture, person: Uuid) -> WorkSite {
    ok(f, |c| work_sites::of(c, &PlaceReader::System, person))
}

fn set_client(f: &Fixture, person: Uuid, client: Option<i32>) {
    ok(f, |c| {
        clients::set_person_client(c, &PlaceReader::Staff, person, client, ClientSource::Manual)
    });
}

/// The person's row as the last `user.updated` recorded for them goes out:
/// the event names them alone, and readers put their current row in its place.
fn last_user_update(f: &Fixture, person: Uuid) -> Value {
    use backend::schema::sync_actions;
    let stored = ok(f, |c| {
        sync_actions::table
            .filter(sync_actions::aggregate_id.eq(person.to_string()))
            .filter(sync_actions::event_type.eq("user.updated"))
            .order(sync_actions::sync_id.desc())
            .select(sync_actions::data)
            .first::<Value>(c)
    });
    assert_eq!(stored, json!({ "uuid": person }), "the event holds the key");
    ok(f, |c| backend::repository::users::sync_rows(c, &[person]))
        .remove(&person)
        .expect("their row")
}

async fn call(f: &Fixture, viewer: Uuid, person: Uuid, body: Value) -> (StatusCode, Value, String) {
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
            .service(web::scope("/api").configure(backend::handlers::clients::config)),
    )
    .await;
    let req = http_test::TestRequest::default()
        .method(Method::PUT)
        .uri(&format!("/api/users/{person}/work-site"))
        .set_json(body)
        .to_request();
    let resp = http_test::call_service(&app, req).await;
    let status = resp.status();
    let raw = String::from_utf8(http_test::read_body(resp).await.to_vec()).expect("utf8");
    (
        status,
        serde_json::from_str(&raw).unwrap_or(Value::Null),
        raw,
    )
}

/// An agent sets and clears a requester's work site and its row goes out
/// with it; an admin sets a staff member's. An agent can't set another
/// agent's, and a requester sets nobody's, their own included: each refusal
/// writes nothing.
#[actix_web::test]
async fn staff_set_where_someone_works_and_a_requester_sets_nothing() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let office = make_site(&f, "Head office", None, false);
    let level = make_location(&f, office, "Level 2");

    let (status, body, raw) = call(
        &f,
        f.agent,
        f.requester,
        json!({ "site_id": office, "location_id": level }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    assert_eq!(body["site_id"], office);
    assert_eq!(body["location_id"], level);
    assert_eq!(work_of(&f, f.requester), WorkSite::at(office, Some(level)));
    let row = last_user_update(&f, f.requester);
    assert_eq!(row["work_site_id"], office, "{row}");
    assert_eq!(row["work_location_id"], level, "{row}");

    let (status, body, raw) = call(&f, f.agent, f.requester, json!({ "site_id": null })).await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    assert_eq!(body["site_id"], Value::Null);
    assert_eq!(work_of(&f, f.requester), WorkSite::default());
    assert_eq!(
        last_user_update(&f, f.requester)["work_site_id"],
        Value::Null
    );

    // An admin sets anyone's of the workspace, staff included.
    let (status, _, raw) = call(&f, f.ws.admin_uuid, f.agent, json!({ "site_id": office })).await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    assert_eq!(work_of(&f, f.agent), WorkSite::at(office, None));

    // An agent doesn't edit another agent's details.
    let (status, _, raw) = call(&f, f.agent, f.other_agent, json!({ "site_id": office })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{raw}");
    assert_eq!(work_of(&f, f.other_agent), WorkSite::default());

    // A requester sets nothing, their own included, and reads it as a place
    // that doesn't exist.
    let (status, _, raw) = call(&f, f.requester, f.requester, json!({ "site_id": office })).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{raw}");
    assert_eq!(work_of(&f, f.requester), WorkSite::default());
    let (status, _, raw) = call(&f, f.requester, f.agent, json!({ "site_id": null })).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{raw}");
    assert_eq!(work_of(&f, f.agent), WorkSite::at(office, None));

    // The repository refuses a requester reader too.
    assert!(pinned(&f, |c| work_sites::set(
        c,
        &PlaceReader::Requester { user: f.requester },
        f.requester,
        Some(office),
        None,
    ))
    .is_err());
    assert_eq!(work_of(&f, f.requester), WorkSite::default());
}

/// A home is refused for anyone. A person with a client works only at that
/// client's sites or a site with no client; someone with no client at any
/// other site. A location must be inside the site, and needs one; an
/// archived site and one that doesn't exist are refused.
#[actix_web::test]
async fn a_home_another_clients_site_and_a_location_elsewhere_are_refused() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let acme = make_client(&f, "Acme Freight");
    let bolt = make_client(&f, "Bolt Electrical");
    let acme_depot = make_site(&f, "Acme depot", Some(acme), false);
    let bolt_yard = make_site(&f, "Bolt yard", Some(bolt), false);
    let ours = make_site(&f, "Our workshop", None, false);
    let home = make_site(&f, "Ivy's home", None, true);
    let elsewhere = make_location(&f, ours, "Bay 1");
    let ivy = common::insert_contact(
        &mut f.pool.get().expect("conn"),
        f.ws.workspace_id,
        "Ivy Stone",
        Some("ivy@acme.test"),
    );
    set_client(&f, ivy, Some(acme));

    let refused = |body: &Value, field: &str| {
        assert_eq!(body["field"], field, "{body}");
    };
    let (status, body, raw) = call(&f, f.agent, ivy, json!({ "site_id": bolt_yard })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{raw}");
    refused(&body, "site_id");
    let (status, body, raw) = call(&f, f.agent, ivy, json!({ "site_id": home })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{raw}");
    refused(&body, "site_id");
    assert_eq!(work_of(&f, ivy), WorkSite::default());

    let (status, _, raw) = call(&f, f.agent, ivy, json!({ "site_id": acme_depot })).await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    let (status, _, raw) = call(&f, f.agent, ivy, json!({ "site_id": ours })).await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    assert_eq!(work_of(&f, ivy), WorkSite::at(ours, None));

    // Someone with no client works at any site but a home.
    let (status, _, raw) = call(&f, f.agent, f.requester, json!({ "site_id": bolt_yard })).await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    let (status, _, raw) = call(&f, f.agent, f.requester, json!({ "site_id": home })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{raw}");
    assert_eq!(work_of(&f, f.requester), WorkSite::at(bolt_yard, None));

    // A location of another site, and a location with no site.
    let (status, body, raw) = call(
        &f,
        f.agent,
        f.requester,
        json!({ "site_id": bolt_yard, "location_id": elsewhere }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{raw}");
    refused(&body, "location_id");
    let (status, _, raw) = call(
        &f,
        f.agent,
        f.requester,
        json!({ "site_id": null, "location_id": elsewhere }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{raw}");
    assert_eq!(work_of(&f, f.requester), WorkSite::at(bolt_yard, None));

    // A site that doesn't exist, and an archived one.
    let (status, body, raw) = call(&f, f.agent, f.requester, json!({ "site_id": 999_999 })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{raw}");
    refused(&body, "site_id");
    ok(&f, |c| sites::archive(c, &PlaceReader::Staff, acme_depot));
    let (status, _, raw) = call(&f, f.agent, ivy, json!({ "site_id": acme_depot })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{raw}");
    assert_eq!(work_of(&f, ivy), WorkSite::at(ours, None));
}

/// A person's client changing takes a work site that no longer fits with it,
/// in the same write and the same `user.updated`: the old client's site goes
/// whether staff change the client by hand, clear it, or a domain brings the
/// person into a client. A site with no client stays, and so does a site
/// that is archived.
#[actix_web::test]
async fn a_client_change_clears_a_work_site_that_no_longer_fits() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let acme = make_client(&f, "Acme Freight");
    let bolt = make_client(&f, "Bolt Electrical");
    let acme_depot = make_site(&f, "Acme depot", Some(acme), false);
    let bolt_yard = make_site(&f, "Bolt yard", Some(bolt), false);
    let ours = make_site(&f, "Our workshop", None, false);
    let dock = make_location(&f, acme_depot, "Dock");
    let ivy = common::insert_contact(
        &mut f.pool.get().expect("conn"),
        f.ws.workspace_id,
        "Ivy Stone",
        Some("ivy@acme.test"),
    );
    let set = |person: Uuid, site: i32, location: Option<i32>| {
        ok(&f, |c| {
            work_sites::set(c, &PlaceReader::Staff, person, Some(site), location)
        });
    };

    // By hand, to another client: the old client's site goes.
    set_client(&f, ivy, Some(acme));
    set(ivy, acme_depot, Some(dock));
    set_client(&f, ivy, Some(bolt));
    assert_eq!(work_of(&f, ivy), WorkSite::default());
    let row = last_user_update(&f, ivy);
    assert_eq!(row["client_id"], bolt, "{row}");
    assert_eq!(row["work_site_id"], Value::Null, "{row}");

    // A site with no client stays through a change of client.
    set(ivy, ours, None);
    set_client(&f, ivy, Some(acme));
    assert_eq!(work_of(&f, ivy), WorkSite::at(ours, None));

    // Taken out of their client: its site goes with it.
    set(ivy, acme_depot, None);
    set_client(&f, ivy, None);
    assert_eq!(work_of(&f, ivy), WorkSite::default());

    // Someone with no client works at Bolt's yard, then a domain brings
    // them into Acme: Bolt's yard no longer fits.
    let tom = common::insert_contact(
        &mut f.pool.get().expect("conn"),
        f.ws.workspace_id,
        "Tom Reed",
        Some("tom@acme.test"),
    );
    ok(&f, |c| {
        addresses::raise_trust(c, f.ws.workspace_id, "tom@acme.test", Trust::Vouched)
    });
    set(tom, bolt_yard, None);
    ok(&f, |c| {
        clients::replace_domains(
            c,
            &PlaceReader::Staff,
            acme,
            &["acme.test".to_string()],
            None,
            false,
        )
    });
    assert_eq!(
        ok(&f, |c| clients::client_of(c, &PlaceReader::System, tom)).map(|(id, _)| id),
        Some(acme)
    );
    assert_eq!(work_of(&f, tom), WorkSite::default());

    // Archiving the site keeps it.
    set(f.requester, ours, None);
    ok(&f, |c| sites::archive(c, &PlaceReader::Staff, ours));
    assert_eq!(work_of(&f, f.requester), WorkSite::at(ours, None));
}

/// How many `user.updated` rows have been recorded for `person`.
fn user_updates(f: &Fixture, person: Uuid) -> i64 {
    use backend::schema::sync_actions;
    ok(f, |c| {
        sync_actions::table
            .filter(sync_actions::aggregate_id.eq(person.to_string()))
            .filter(sync_actions::event_type.eq("user.updated"))
            .count()
            .get_result::<i64>(c)
    })
}

fn edit_site(f: &Fixture, site: i32, edit: SiteEdit) {
    ok(f, |c| sites::update(c, &PlaceReader::Staff, site, edit));
}

/// A site's client or home marker changing keeps the rule for the people
/// who work there, in the same write: moved to another client, its old
/// client's people stop working there and anyone with no client stays;
/// turned into a home, everyone stops, their location with them. Each
/// person cleared is sent again with no work site; a person kept is sent
/// nothing. A site with no client keeps everyone through an edit, and a
/// client's site that loses its client keeps everyone too.
#[actix_web::test]
async fn a_site_changing_client_or_becoming_a_home_clears_who_no_longer_fits() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let acme = make_client(&f, "Acme Freight");
    let bolt = make_client(&f, "Bolt Electrical");
    let ours = make_site(&f, "Our workshop", None, false);
    let depot = make_site(&f, "Acme depot", Some(acme), false);
    let dock = make_location(&f, ours, "Dock");
    let ivy = common::insert_contact(
        &mut f.pool.get().expect("conn"),
        f.ws.workspace_id,
        "Ivy Stone",
        Some("ivy@acme.test"),
    );
    set_client(&f, ivy, Some(acme));
    let tom = f.requester;
    let set = |person: Uuid, site: i32, location: Option<i32>| {
        ok(&f, |c| {
            work_sites::set(c, &PlaceReader::Staff, person, Some(site), location)
        });
    };

    // A site with no client: an edit that touches neither its client nor
    // its marker keeps everyone, and sends no one.
    set(ivy, ours, None);
    set(tom, ours, Some(dock));
    let (ivy_sent, tom_sent) = (user_updates(&f, ivy), user_updates(&f, tom));
    edit_site(
        &f,
        ours,
        SiteEdit {
            notes: Some(Some("Ring the bell".into())),
            ..Default::default()
        },
    );
    assert_eq!(work_of(&f, ivy), WorkSite::at(ours, None));
    assert_eq!(work_of(&f, tom), WorkSite::at(ours, Some(dock)));
    assert_eq!(user_updates(&f, ivy), ivy_sent);
    assert_eq!(user_updates(&f, tom), tom_sent);

    // Given to Bolt: Acme's Ivy no longer fits and goes, in that write and
    // with her row sent again; Tom, with no client, stays and is sent
    // nothing.
    edit_site(
        &f,
        ours,
        SiteEdit {
            client_id: Some(Some(bolt)),
            ..Default::default()
        },
    );
    assert_eq!(work_of(&f, ivy), WorkSite::default());
    assert_eq!(user_updates(&f, ivy), ivy_sent + 1);
    let row = last_user_update(&f, ivy);
    assert_eq!(row["work_site_id"], Value::Null, "{row}");
    assert_eq!(row["work_location_id"], Value::Null, "{row}");
    assert_eq!(work_of(&f, tom), WorkSite::at(ours, Some(dock)));
    assert_eq!(user_updates(&f, tom), tom_sent);

    // Acme's own site moved to Bolt: its Acme people go, the rest stay.
    set(ivy, depot, None);
    let sam = common::insert_contact(
        &mut f.pool.get().expect("conn"),
        f.ws.workspace_id,
        "Sam Hill",
        Some("sam@example.test"),
    );
    set(sam, depot, None);
    let sam_sent = user_updates(&f, sam);
    edit_site(
        &f,
        depot,
        SiteEdit {
            client_id: Some(Some(bolt)),
            ..Default::default()
        },
    );
    assert_eq!(work_of(&f, ivy), WorkSite::default());
    assert_eq!(work_of(&f, sam), WorkSite::at(depot, None));
    assert_eq!(user_updates(&f, sam), sam_sent);

    // A client's site that loses its client fits everyone: Bolt's people
    // and those with no client stay.
    let bea = common::insert_contact(
        &mut f.pool.get().expect("conn"),
        f.ws.workspace_id,
        "Bea Volt",
        Some("bea@bolt.test"),
    );
    set_client(&f, bea, Some(bolt));
    set(bea, depot, None);
    edit_site(
        &f,
        depot,
        SiteEdit {
            client_id: Some(None),
            ..Default::default()
        },
    );
    assert_eq!(work_of(&f, bea), WorkSite::at(depot, None));
    assert_eq!(work_of(&f, sam), WorkSite::at(depot, None));

    // Turned into a home: no one works at a home, whatever their client,
    // and the location goes with the site.
    let (bea_sent, sam_sent) = (user_updates(&f, bea), user_updates(&f, sam));
    edit_site(
        &f,
        ours,
        SiteEdit {
            residential: Some(true),
            ..Default::default()
        },
    );
    assert_eq!(work_of(&f, tom), WorkSite::default());
    assert_eq!(last_user_update(&f, tom)["work_site_id"], Value::Null);
    edit_site(
        &f,
        depot,
        SiteEdit {
            residential: Some(true),
            ..Default::default()
        },
    );
    assert_eq!(work_of(&f, bea), WorkSite::default());
    assert_eq!(work_of(&f, sam), WorkSite::default());
    assert_eq!(user_updates(&f, bea), bea_sent + 1);
    assert_eq!(user_updates(&f, sam), sam_sent + 1);

    // Back from a home, nobody returns: the write cleared them.
    edit_site(
        &f,
        depot,
        SiteEdit {
            residential: Some(false),
            ..Default::default()
        },
    );
    assert_eq!(work_of(&f, sam), WorkSite::default());
}
