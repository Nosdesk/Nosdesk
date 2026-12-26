//! Clients (location 1.2, P14): the organisations a workspace serves.
//!
//! Staff keep clients over REST and a requester reads only their own, by
//! name. A client's domain brings people in only once the workspace trusts
//! their address at `vouched` or better (decision A5), and never replaces a
//! client someone has. A new ticket takes its requester's client, or the
//! client whose domain the requester's address is at, which tags staff's
//! metadata and opens nothing. Rules read a ticket's and a requester's
//! client. Staff set a person's client and an asset's by hand.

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
use backend::models::{
    Claims, ClientSource, ConditionField, NewAsset, NewTicket, RuleTriggerKind, TicketUpdate,
    UpdateSiteSettings,
};
use backend::repository::addresses::{self, Recorded, Trust};
use backend::repository::places::clients::{self, ClientInput};
use backend::repository::places::sites::{self, SiteFilter, SiteInput};
use backend::repository::places::{PlaceError, PlaceReader};
use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
use backend::sync::actor::ActorContext;
use backend::sync::session::run_in_workspace;

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:clients";

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    agent: Uuid,
    /// A requester (the seeded member).
    requester: Uuid,
}

fn seed(db: &common::TestDb) -> Fixture {
    let pool = db.pool_with_size(4);
    let seeded = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    let agent = common::insert_plain_user(&mut pool.get().expect("conn"), "Quinn Agent");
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
    Fixture {
        pool,
        requester: seeded.a.member_uuid,
        ws: seeded.a,
        agent,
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

/// A contact of the workspace whose mail address there is `email`, which the
/// workspace trusts at `trust`.
fn contact(f: &Fixture, name: &str, email: &str, trust: Trust) -> Uuid {
    let person = common::insert_contact(
        &mut f.pool.get().expect("conn"),
        f.ws.workspace_id,
        name,
        Some(email),
    );
    if trust > Trust::None {
        ok(f, |c| {
            addresses::raise_trust(c, f.ws.workspace_id, email, trust)
        });
    }
    person
}

/// The client `person` belongs to here, and how.
fn client_of(f: &Fixture, person: Uuid) -> Option<(i32, ClientSource)> {
    ok(f, |c| clients::client_of(c, &PlaceReader::System, person))
}

/// How many `user.access_changed` records name `person`.
fn access_changes(f: &Fixture, person: Uuid) -> i64 {
    use backend::schema::sync_actions;
    ok(f, |c| {
        sync_actions::table
            .filter(sync_actions::aggregate_id.eq(person.to_string()))
            .filter(sync_actions::event_type.eq("user.access_changed"))
            .count()
            .get_result::<i64>(c)
    })
}

async fn call(
    f: &Fixture,
    viewer: Uuid,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value, String) {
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
    let mut req = http_test::TestRequest::default().method(method).uri(uri);
    if let Some(body) = body {
        req = req.set_json(body);
    }
    let resp = http_test::call_service(&app, req.to_request()).await;
    let status = resp.status();
    let raw = String::from_utf8(http_test::read_body(resp).await.to_vec()).expect("utf8");
    (
        status,
        serde_json::from_str(&raw).unwrap_or(Value::Null),
        raw,
    )
}

/// Every client of the workspace, archived ones too, as the system reads
/// them: (name, code, notes, archived).
fn every_client(f: &Fixture) -> Vec<(String, Option<String>, Option<String>, bool)> {
    ok(f, |c| clients::list(c, &PlaceReader::System, true))
        .into_iter()
        .map(|c| (c.name, c.code, c.notes, c.archived_at.is_some()))
        .collect()
}

/// Staff make, read, rename, archive and restore clients; a name or code
/// another live client has is refused. A requester is given their own client
/// by name and code alone, reads another as a client that doesn't exist, and
/// every write they try is that same answer and changes nothing.
#[actix_web::test]
async fn staff_keep_clients_and_a_requester_reads_only_their_own_by_name() {
    let db = common::TestDb::new();
    let f = seed(&db);

    let (status, kestrel, raw) = call(
        &f,
        f.agent,
        Method::POST,
        "/api/clients",
        Some(json!({ "name": "Kestrel Freight", "code": "KEST", "notes": "Invoices to Morgan" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{raw}");
    assert_eq!(kestrel["source"], "manual");
    let k = kestrel["id"].as_i64().expect("id");

    let (status, _, raw) = call(
        &f,
        f.agent,
        Method::POST,
        "/api/clients",
        Some(json!({ "name": "kestrel freight" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{raw}");
    assert!(raw.contains("NAME_TAKEN"), "{raw}");
    let (status, _, raw) = call(
        &f,
        f.agent,
        Method::POST,
        "/api/clients",
        Some(json!({ "name": "Kestrel Logistics", "code": "kest" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{raw}");
    assert!(raw.contains("CODE_TAKEN"), "{raw}");

    let (status, plover, raw) = call(
        &f,
        f.agent,
        Method::POST,
        "/api/clients",
        Some(json!({ "name": "Plover Labs", "notes": "Gate code 2210" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{raw}");
    let p = plover["id"].as_i64().expect("id");

    let (status, got, _) = call(&f, f.agent, Method::GET, &format!("/api/clients/{k}"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(got["notes"], "Invoices to Morgan");

    let (status, renamed, raw) = call(
        &f,
        f.agent,
        Method::PATCH,
        &format!("/api/clients/{k}"),
        Some(json!({ "name": "Kestrel Freight Co", "code": null })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    assert_eq!(renamed["name"], "Kestrel Freight Co");
    assert_eq!(renamed["code"], Value::Null);

    let (status, archived, _) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/clients/{p}/archive"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(archived["archived_at"].is_string());
    let (_, live, _) = call(&f, f.agent, Method::GET, "/api/clients", None).await;
    let names: Vec<&str> = live["clients"]
        .as_array()
        .expect("clients")
        .iter()
        .filter_map(|c| c["name"].as_str())
        .collect();
    assert_eq!(names, vec!["Kestrel Freight Co"]);
    let (_, all, _) = call(
        &f,
        f.agent,
        Method::GET,
        "/api/clients?include_archived=true",
        None,
    )
    .await;
    assert_eq!(all["clients"].as_array().expect("clients").len(), 2);
    let (status, restored, _) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/clients/{p}/restore"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(restored["archived_at"], Value::Null);

    // The requester belongs to Kestrel.
    ok(&f, |c| {
        clients::set_person_client(
            c,
            &PlaceReader::Staff,
            f.requester,
            Some(k as i32),
            ClientSource::Manual,
        )
    });
    let (status, theirs, _) = call(&f, f.requester, Method::GET, "/api/clients", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        theirs,
        json!({ "clients": [{ "id": k, "name": "Kestrel Freight Co", "code": null }] })
    );
    let (status, own, _) = call(
        &f,
        f.requester,
        Method::GET,
        &format!("/api/clients/{k}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        own,
        json!({ "id": k, "name": "Kestrel Freight Co", "code": null })
    );

    let (status, _, missing_raw) =
        call(&f, f.requester, Method::GET, "/api/clients/999999", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let before = every_client(&f);
    for (method, uri, body) in [
        (Method::GET, format!("/api/clients/{p}"), None),
        (
            Method::POST,
            "/api/clients".to_string(),
            Some(json!({ "name": "Made by a requester" })),
        ),
        (
            Method::PATCH,
            format!("/api/clients/{k}"),
            Some(json!({ "notes": "changed" })),
        ),
        (Method::POST, format!("/api/clients/{k}/archive"), None),
        (Method::POST, format!("/api/clients/{p}/archive"), None),
        (Method::GET, format!("/api/clients/{k}/domains"), None),
        (
            Method::PUT,
            format!("/api/clients/{k}/domains"),
            Some(json!({ "domains": ["kestrel.test"] })),
        ),
        (Method::GET, format!("/api/clients/{k}/brief"), None),
    ] {
        let (status, _, raw) = call(&f, f.requester, method.clone(), &uri, body).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{method} {uri}: {raw}");
        assert_eq!(raw, missing_raw, "{method} {uri} reads as a missing client");
        assert!(!raw.contains("Morgan") && !raw.contains("2210"), "{raw}");
    }
    assert_eq!(
        every_client(&f),
        before,
        "a requester's writes changed nothing"
    );
}

/// A client's domains: free mail, the workspace's own domains and another
/// client's are refused. A preview says who would join, who waits for trust
/// and who has a client already, and writes nothing. Saved, the domain
/// brings in the people whose address there the workspace trusts at
/// `vouched` or better (at the domain itself: a subdomain is a domain of its
/// own, as share-by-domain reads them), leaves the untrusted waiting until
/// trust is earned, and never replaces a client set by hand. Taken off, it
/// takes back only the people it brought in.
#[actix_web::test]
async fn a_domain_brings_in_only_trusted_people_and_never_replaces_a_client() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let k = make_client(&f, "Kestrel Freight");
    let p = make_client(&f, "Plover Labs");
    ok(&f, |c| {
        backend::repository::site_settings::update_site_settings(
            c,
            UpdateSiteSettings {
                organisation_domains: Some(vec![Some("ourdesk.test".into())]),
                ..Default::default()
            },
        )
    });
    let domains = |id: i32| format!("/api/clients/{id}/domains");
    for refused in ["gmail.com", "ourdesk.test", "not a domain"] {
        let (status, _, raw) = call(
            &f,
            f.agent,
            Method::PUT,
            &domains(k),
            Some(json!({ "domains": [refused] })),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{refused}: {raw}");
    }
    let (status, _, raw) = call(
        &f,
        f.agent,
        Method::PUT,
        &domains(p),
        Some(json!({ "domains": ["plover.test"] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    let (status, _, raw) = call(
        &f,
        f.agent,
        Method::PUT,
        &domains(k),
        Some(json!({ "domains": ["Plover.test"] })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{raw}");
    assert!(raw.contains("another client"), "{raw}");

    let tara = contact(&f, "Tara Vance", "tara@kestrel.test", Trust::Vouched);
    let sam = contact(
        &f,
        "Sam Oduya",
        "sam@sydney.kestrel.test",
        Trust::ProvenHere,
    );
    let wes = contact(&f, "Wes Hale", "wes@kestrel.test", Trust::None);
    let mia = contact(&f, "Mia Rook", "mia@kestrel.test", Trust::Vouched);
    let nia = contact(&f, "Nia Board", "nia@kestrel.test", Trust::Vouched);
    ok(&f, |c| {
        clients::set_person_client(c, &PlaceReader::Staff, mia, Some(p), ClientSource::Manual)?;
        clients::set_person_client(c, &PlaceReader::Staff, nia, Some(k), ClientSource::Manual)
    });

    // A preview writes nothing. Nia is in Kestrel already: no change.
    let (status, preview, raw) = call(
        &f,
        f.agent,
        Method::PUT,
        &domains(k),
        Some(json!({ "domains": ["@Kestrel.test"], "preview": true })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    assert_eq!(preview["preview"], true);
    assert_eq!(
        preview["domains"],
        json!([{
            "domain": "kestrel.test",
            "added": true,
            "joining": 1,
            "waiting": 1,
            "elsewhere": 1,
        }])
    );
    let (_, listed, _) = call(&f, f.agent, Method::GET, &domains(k), None).await;
    assert_eq!(listed["domains"], json!([]));
    assert_eq!(client_of(&f, tara), None);

    // Saved: the trusted join, by domain.
    let (status, saved, raw) = call(
        &f,
        f.agent,
        Method::PUT,
        &domains(k),
        Some(json!({ "domains": ["kestrel.test"] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    assert_eq!(saved["preview"], false);
    assert_eq!(client_of(&f, tara), Some((k, ClientSource::Domain)));
    assert!(access_changes(&f, tara) >= 1, "their sessions are told");
    assert_eq!(client_of(&f, sam), None, "a subdomain is another domain");
    assert_eq!(client_of(&f, wes), None, "an untrusted address waits");
    assert_eq!(client_of(&f, mia), Some((p, ClientSource::Manual)));
    assert_eq!(client_of(&f, nia), Some((k, ClientSource::Manual)));
    let (_, listed, _) = call(&f, f.agent, Method::GET, &domains(k), None).await;
    assert_eq!(listed["domains"][0]["domain"], "kestrel.test");

    // Trust earned later brings the waiting one in.
    ok(&f, |c| {
        addresses::raise_trust(c, f.ws.workspace_id, "wes@kestrel.test", Trust::Vouched)
    });
    assert_eq!(client_of(&f, wes), Some((k, ClientSource::Domain)));

    // Taken off: the two it brought in leave; the hand-set stay.
    let (status, removed, raw) = call(
        &f,
        f.agent,
        Method::PUT,
        &domains(k),
        Some(json!({ "domains": [] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    assert_eq!(removed["removed"], json!(["kestrel.test"]));
    assert_eq!(removed["leaving"], 2);
    for person in [tara, sam, wes] {
        assert_eq!(client_of(&f, person), None);
    }
    assert_eq!(client_of(&f, nia), Some((k, ClientSource::Manual)));
    assert_eq!(client_of(&f, mia), Some((p, ClientSource::Manual)));
}

/// Trust earned is what brings someone into their domain's client: a
/// contact inbound mail made (trust none) joins nothing; proving the address
/// here puts them in, with `user.access_changed` for their sessions; a
/// contact the directory vouches for joins as it is made. Someone with a
/// client keeps it.
#[actix_web::test]
async fn trust_earned_brings_a_contact_into_their_domains_client_and_mail_alone_never_does() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let k = make_client(&f, "Kestrel Freight");
    let p = make_client(&f, "Plover Labs");
    ok(&f, |c| {
        clients::replace_domains(
            c,
            &PlaceReader::Staff,
            k,
            &["kestrel.test".to_string()],
            None,
            false,
        )
    });

    // Inbound mail from an address at the domain: a contact, no client.
    let mailed = ok(&f, |c| {
        addresses::ensure_contact(
            c,
            f.ws.workspace_id,
            "spoof@kestrel.test",
            "Spoofed Sender",
            Recorded::Typed,
            None,
        )
    })
    .person()
    .expect("a contact")
    .uuid;
    assert_eq!(client_of(&f, mailed), None);
    assert_eq!(access_changes(&f, mailed), 0);

    // Proven here: they join, and are told.
    ok(&f, |c| {
        addresses::raise_trust(
            c,
            f.ws.workspace_id,
            "spoof@kestrel.test",
            Trust::ProvenHere,
        )
    });
    assert_eq!(client_of(&f, mailed), Some((k, ClientSource::Domain)));
    assert_eq!(access_changes(&f, mailed), 1);

    // The directory vouches for a new contact: they join as it's made.
    let vouched = ok(&f, |c| {
        addresses::create_contact(
            c,
            f.ws.workspace_id,
            "Dana Fell",
            Some("dana@kestrel.test"),
            Recorded::Directory,
            Trust::Vouched,
            None,
            true,
        )
    })
    .uuid;
    assert_eq!(client_of(&f, vouched), Some((k, ClientSource::Domain)));

    // Someone with a client keeps it when their address is proven.
    let kept = contact(&f, "Rory Vale", "rory@kestrel.test", Trust::None);
    ok(&f, |c| {
        clients::set_person_client(c, &PlaceReader::Staff, kept, Some(p), ClientSource::Manual)
    });
    ok(&f, |c| {
        addresses::raise_trust(c, f.ws.workspace_id, "rory@kestrel.test", Trust::ProvenHere)
    });
    assert_eq!(client_of(&f, kept), Some((p, ClientSource::Manual)));
}

fn new_ticket(f: &Fixture, title: &str, requester: Uuid) -> backend::models::Ticket {
    ok(f, |c| {
        let state = backend::repository::workflow_states::default_state(c)?;
        backend::repository::tickets::create_ticket(
            c,
            NewTicket {
                title: title.into(),
                workflow_state_id: state.id,
                requester_uuid: Some(requester),
                ..Default::default()
            },
        )
    })
}

fn update(
    f: &Fixture,
    ticket: i32,
    change: TicketUpdate,
) -> Result<backend::models::Ticket, backend::repository::tickets::TicketWriteError> {
    pinned(f, |c| {
        backend::repository::tickets::update_ticket_partial(c, ticket, change, None)
    })
}

/// A new ticket takes its requester's client; failing that, the client whose
/// domain the requester's address is at, at any trust: that tags staff's
/// metadata and grants nothing, so the untrusted requester still has no
/// client and sees none of its sites. A new requester fills a ticket's empty
/// client and never replaces one. Staff set and clear it; a client that
/// isn't a live one of the workspace's is refused.
#[actix_web::test]
async fn a_new_ticket_takes_its_requesters_client_and_a_domain_tags_it_without_opening_anything() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let k = make_client(&f, "Kestrel Freight");
    let p = make_client(&f, "Plover Labs");
    ok(&f, |c| {
        clients::replace_domains(
            c,
            &PlaceReader::Staff,
            k,
            &["kestrel.test".to_string()],
            None,
            false,
        )?;
        sites::create(
            c,
            &PlaceReader::Staff,
            SiteInput {
                name: "Kestrel depot".into(),
                client_id: Some(k),
                ..Default::default()
            },
        )
    });

    let amy = contact(&f, "Amy Lark", "amy@kestrel.test", Trust::None);
    let bo = contact(&f, "Bo Reyes", "bo@elsewhere.test", Trust::None);
    let cy = contact(&f, "Cy Moss", "cy@nowhere.test", Trust::None);
    ok(&f, |c| {
        clients::set_person_client(c, &PlaceReader::Staff, bo, Some(k), ClientSource::Manual)
    });

    let tagged = new_ticket(&f, "Pallet scanner offline", amy);
    assert_eq!(tagged.client_id, Some(k), "tagged by the domain");
    assert_eq!(client_of(&f, amy), None, "and the requester joins nothing");
    let seen = ok(&f, |c| {
        sites::list(
            c,
            &PlaceReader::Requester { user: amy },
            &SiteFilter::default(),
        )
    });
    assert!(seen.sites.is_empty(), "no site of Kestrel's opens to them");

    assert_eq!(new_ticket(&f, "Dock door", bo).client_id, Some(k));
    let bare = new_ticket(&f, "Printer", cy);
    assert_eq!(bare.client_id, None);

    // A new requester fills an empty client.
    let moved = update(
        &f,
        bare.id,
        TicketUpdate {
            requester_uuid: Some(Some(bo)),
            ..Default::default()
        },
    )
    .expect("new requester");
    assert_eq!(moved.client_id, Some(k));
    // And never replaces one.
    ok(&f, |c| {
        clients::set_person_client(c, &PlaceReader::Staff, cy, Some(p), ClientSource::Manual)
    });
    let again = update(
        &f,
        bare.id,
        TicketUpdate {
            requester_uuid: Some(Some(cy)),
            ..Default::default()
        },
    )
    .expect("another requester");
    assert_eq!(again.client_id, Some(k));

    // Staff set and clear it.
    let set = update(
        &f,
        bare.id,
        TicketUpdate {
            client_id: Some(Some(p)),
            ..Default::default()
        },
    )
    .expect("set");
    assert_eq!(set.client_id, Some(p));
    let cleared = update(
        &f,
        bare.id,
        TicketUpdate {
            client_id: Some(None),
            ..Default::default()
        },
    )
    .expect("clear");
    assert_eq!(cleared.client_id, None);
    assert!(
        update(
            &f,
            bare.id,
            TicketUpdate {
                client_id: Some(Some(999_999)),
                ..Default::default()
            },
        )
        .is_err(),
        "an unknown client"
    );
    ok(&f, |c| clients::archive(c, &PlaceReader::Staff, p));
    assert!(
        update(
            &f,
            bare.id,
            TicketUpdate {
                client_id: Some(Some(p)),
                ..Default::default()
            },
        )
        .is_err(),
        "an archived client"
    );
}

/// Staff set a person's client by hand (`manual`) and clear it. A requester
/// can't set their own, and a client that doesn't exist is refused.
#[actix_web::test]
async fn staff_set_a_persons_client_by_hand_and_nobody_sets_their_own() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let k = make_client(&f, "Kestrel Freight");
    let ivy = contact(&f, "Ivy Stone", "ivy@kestrel.test", Trust::None);
    let uri = format!("/api/users/{ivy}/client");

    let (status, body, raw) = call(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({ "client_id": k })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    assert_eq!(body["client_id"], k);
    assert_eq!(body["client_source"], "manual");
    assert!(access_changes(&f, ivy) >= 1);

    let (status, body, raw) = call(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({ "client_id": null })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    assert_eq!(body["client_id"], Value::Null);
    assert_eq!(client_of(&f, ivy), None);

    let (status, _, raw) = call(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({ "client_id": 999_999 })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{raw}");

    let (status, _, raw) = call(
        &f,
        f.requester,
        Method::PUT,
        &format!("/api/users/{}/client", f.requester),
        Some(json!({ "client_id": k })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{raw}");
    assert_eq!(client_of(&f, f.requester), None);
}

fn make_asset(f: &Fixture, name: &str) -> i32 {
    ok(f, |c| {
        backend::repository::assets::create_device(
            c,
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
                attributes: json!({}),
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
    .id
}

/// Whose equipment an asset is: staff set it by hand, and the asset's sync
/// record carries it. A requester can't set it.
#[actix_web::test]
async fn whose_equipment_an_asset_is_is_set_by_staff_and_rides_its_sync_record() {
    use backend::schema::sync_actions;
    let db = common::TestDb::new();
    let f = seed(&db);
    let k = make_client(&f, "Kestrel Freight");
    let asset = make_asset(&f, "Loaner laptop 7");
    let uri = format!("/api/assets/{asset}/client");

    let (status, body, raw) = call(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({ "client_id": k })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    assert_eq!(body, json!({ "id": asset, "client_id": k }));
    let data: Value = ok(&f, |c| {
        sync_actions::table
            .filter(sync_actions::aggregate_id.eq(asset.to_string()))
            .filter(sync_actions::event_type.eq("asset.updated"))
            .order(sync_actions::sync_id.desc())
            .select(sync_actions::data)
            .first(c)
    });
    assert_eq!(data["client_id"], k);

    let (status, _, raw) = call(
        &f,
        f.requester,
        Method::PUT,
        &uri,
        Some(json!({ "client_id": null })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{raw}");
    let (status, _, raw) = call(
        &f,
        f.agent,
        Method::PUT,
        "/api/assets/999999/client",
        Some(json!({ "client_id": k })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{raw}");
    assert!(raw.contains("Asset not found"), "{raw}");
}

/// A client's brief counts its live sites, its people by how they came to
/// it, its assets and its open tickets, with its domains.
#[actix_web::test]
async fn a_clients_brief_counts_what_carries_its_label() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let k = make_client(&f, "Kestrel Freight");
    ok(&f, |c| {
        clients::replace_domains(
            c,
            &PlaceReader::Staff,
            k,
            &["kestrel.test".to_string()],
            None,
            false,
        )?;
        for name in ["Kestrel depot", "Kestrel yard"] {
            sites::create(
                c,
                &PlaceReader::Staff,
                SiteInput {
                    name: name.into(),
                    client_id: Some(k),
                    ..Default::default()
                },
            )?;
        }
        let old = sites::create(
            c,
            &PlaceReader::Staff,
            SiteInput {
                name: "Kestrel old shed".into(),
                client_id: Some(k),
                ..Default::default()
            },
        )?;
        sites::archive(c, &PlaceReader::Staff, old.id)
    });
    let joined = contact(&f, "Tara Vance", "tara@kestrel.test", Trust::Vouched);
    let by_hand = contact(&f, "Bo Reyes", "bo@elsewhere.test", Trust::None);
    ok(&f, |c| {
        clients::set_person_client(
            c,
            &PlaceReader::Staff,
            by_hand,
            Some(k),
            ClientSource::Manual,
        )
    });
    assert_eq!(client_of(&f, joined), Some((k, ClientSource::Domain)));
    let asset = make_asset(&f, "Kestrel scanner");
    ok(&f, |c| {
        clients::set_asset_client(c, &PlaceReader::Staff, asset, Some(k))
    });
    new_ticket(&f, "Scanner fault", by_hand);

    let (status, brief, raw) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/clients/{k}/brief"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    assert_eq!(brief["client"]["name"], "Kestrel Freight");
    assert_eq!(brief["domains"], json!(["kestrel.test"]));
    assert_eq!(
        brief["counts"],
        json!({
            "sites": 2,
            "people": 2,
            "people_by_source": { "domain": 1, "manual": 1 },
            "assets": 1,
            "open_tickets": 1,
        })
    );
}

/// Rules read a ticket's client (`ticket.client`) and its requester's
/// (`ticket.requester.client`) by id, with the system's reader. The two
/// reserved organization fields they replace no longer parse, and a
/// condition naming a client the workspace doesn't have is reported.
#[actix_web::test]
async fn rule_conditions_read_a_tickets_and_its_requesters_client() {
    use backend::services::rules::conditions::compile;
    let db = common::TestDb::new();
    let f = seed(&db);
    let k = make_client(&f, "Kestrel Freight");
    let p = make_client(&f, "Plover Labs");
    let bo = contact(&f, "Bo Reyes", "bo@elsewhere.test", Trust::None);
    let cy = contact(&f, "Cy Moss", "cy@nowhere.test", Trust::None);
    ok(&f, |c| {
        clients::set_person_client(c, &PlaceReader::Staff, bo, Some(k), ClientSource::Manual)
    });
    let theirs = new_ticket(&f, "Dock door", bo);
    let other = new_ticket(&f, "Printer", cy);
    update(
        &f,
        other.id,
        TicketUpdate {
            client_id: Some(Some(p)),
            ..Default::default()
        },
    )
    .expect("tag Plover");

    let leaf = |field: &str, value: Value| json!({ "kind": "leaf", "field": field, "op": "eq", "value": value });
    let facts = ok(&f, |c| {
        backend::repository::rules::load_ticket_facts(c, &[theirs.id, other.id])
    });
    assert_eq!(facts[0].client_id, Some(k));
    assert_eq!(facts[0].requester_client_id, Some(k));
    assert_eq!(facts[1].client_id, Some(p));
    assert_eq!(facts[1].requester_client_id, None);

    let on_ticket = compile(
        &leaf("ticket.client", json!(k)),
        RuleTriggerKind::TicketCreated,
    )
    .expect("ticket.client compiles");
    assert!(on_ticket.matches(&facts[0], None));
    assert!(!on_ticket.matches(&facts[1], None));
    let on_requester = compile(
        &leaf("ticket.requester.client", json!(k)),
        RuleTriggerKind::TicketUpdated,
    )
    .expect("ticket.requester.client compiles");
    assert!(on_requester.matches(&facts[0], None));
    assert!(!on_requester.matches(&facts[1], None));
    let none = compile(
        &json!({ "kind": "leaf", "field": "ticket.requester.client", "op": "is_null" }),
        RuleTriggerKind::TicketCreated,
    )
    .expect("is_null compiles");
    assert!(none.matches(&facts[1], None));
    assert!(!none.matches(&facts[0], None));
    assert_eq!(ConditionField::Client.reads(), &["ticket.client_id"]);

    for gone in ["ticket.organization_id", "ticket.requester.organization_id"] {
        assert_eq!(ConditionField::parse(gone), None, "{gone}");
        assert!(
            compile(&leaf(gone, json!(1)), RuleTriggerKind::TicketCreated).is_err(),
            "{gone}"
        );
    }

    let known = compile(
        &leaf("ticket.client", json!(k)),
        RuleTriggerKind::TicketCreated,
    )
    .expect("compiles")
    .references();
    assert_eq!(
        ok(&f, |c| {
            backend::repository::rules::unknown_condition_reference(c, &known)
        }),
        None
    );
    let unknown = compile(
        &json!({
            "kind": "leaf",
            "field": "ticket.requester.client",
            "op": "in",
            "value": [k, 999_999],
        }),
        RuleTriggerKind::TicketCreated,
    )
    .expect("compiles")
    .references();
    assert_eq!(
        ok(&f, |c| {
            backend::repository::rules::unknown_condition_reference(c, &unknown)
        }),
        Some((ConditionField::Client, 999_999))
    );
}

/// A requester writes no client: the repository refuses them as "not
/// found", whatever the client.
#[actix_web::test]
async fn a_requester_reader_writes_no_client() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let k = make_client(&f, "Kestrel Freight");
    let reader = PlaceReader::Requester { user: f.requester };
    let refused = pinned(&f, |c| {
        clients::create(
            c,
            &reader,
            ClientInput {
                name: "Theirs".into(),
                ..Default::default()
            },
        )
    });
    assert!(matches!(refused, Err(PlaceError::NotFound)));
    let refused = pinned(&f, |c| {
        clients::set_person_client(c, &reader, f.requester, Some(k), ClientSource::Manual)
    });
    assert!(matches!(refused, Err(PlaceError::NotFound)));
    let refused = pinned(&f, |c| {
        clients::replace_domains(c, &reader, k, &["kestrel.test".to_string()], None, true)
    });
    assert!(matches!(refused, Err(PlaceError::NotFound)));
}
