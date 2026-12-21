//! A ticket's place over REST (location 1.2, P7).
//!
//! - `GET /api/tickets/{id}/place`: the place, its copied address and pin,
//!   and `site_moved: { at }` while the ticket is open and its site's
//!   address has changed since the copy.
//! - `PUT /api/tickets/{id}/place`: choose one of
//!   - `{ "site_id": 3, "location_id": 9 }` (either alone too): link the site,
//!     or a location inside it, and copy its address, pin and name path;
//!   - `{ "address_id": 12 }`: copy one of a person's addresses, which the
//!     caller may read (`guard_contact_access`), with its pin while the
//!     workspace's map is on and the pin stands for its text: the suggested
//!     requester's address the card offers is copied this way, on a tap;
//!   - `{ "address": { street, city, region, postal_code, country } }`: an
//!     address typed, with `"pin": { latitude, longitude }` when one was
//!     dropped for it, or `"candidate"` (an address search candidate as
//!     `POST /api/location/search` returns it) when it was found: the
//!     candidate's town, postcode, region and country fill what `address`
//!     leaves out;
//!   - `{ "pin": { latitude, longitude } }`: a pin and nothing else;
//!
//!   with `"residential"` to say whether it is someone's home when the
//!   source's answer is wrong ("this is a business"), except that a copy of
//!   someone's home address stays a home (`false` is refused with it).
//! - `PATCH /api/tickets/{id}/place` with `{ "residential": bool }`: mark a
//!   place that isn't a site's as someone's home, or clear the marker ("this
//!   is a business"), keeping the copy as it is
//!   (`ticket_places::set_residential`).
//! - `DELETE /api/tickets/{id}/place`: take it off.
//! - `POST /api/tickets/{id}/place/refresh`: copy the linked site again (the
//!   Update answer to `site_moved`).
//! - `POST /api/tickets/{id}/place/keep`: leave the copy as it is (the Keep
//!   answer): the place stops carrying `site_moved`, for every agent, until
//!   the site moves again.
//! - `GET /api/tickets/{id}/place/brief`: the place's brief, asked through
//!   the job (`handlers::place_brief`).
//! - `GET /api/tickets/{id}/place/suggestion`: what the card suggests while
//!   the ticket has no place: where the requester works, else their client's
//!   only site, else `own_address` when they have no client, else `none`
//!   (`repository::places::ticket_suggestion`). Nothing is stored until
//!   someone chooses it through `PUT`.
//!
//! Staff only in 1.2.0: anyone else gets the answer a ticket with no place
//! gives, whatever the ticket holds. A closed ticket's place never changes
//! (409 `TICKET_CLOSED`). A copy with address text and no pin is placed in
//! the same write while location is on for the server (`LOCATION_ENABLED`)
//! and the workspace's map is on: `geocode_now` searches within its budget
//! and P5's rule decides what to keep (`services::places::geocode`).
//! Otherwise, or past the budget, the place keeps no pin.
//!
//! The routes need the Places token scope (`middleware::token_scope`): a
//! ticket's place can be someone's home.

use actix_web::{web, HttpResponse};
use serde::Deserialize;
use tracing::error;

use crate::errors;
use crate::extractors::{TenantConn, TicketAccess};
use crate::handlers::places::{geocoding_country, not_found, place_error, Location};
use crate::models::{AddressParts, TicketPlaceCopy, TicketPlacePin};
use crate::repository::places::sites;
use crate::repository::places::ticket_places::{
    self, Geocoded, GivenPin, PlaceInput, PlaceSource, PlaceView,
};
use crate::repository::places::{ticket_suggestion, PlaceReader};
use crate::services::location::GeocodeNow;
use crate::services::places::geocode;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/tickets/{id}/place", web::get().to(get_place))
        .route("/tickets/{id}/place", web::put().to(set_place))
        .route("/tickets/{id}/place", web::patch().to(mark_place))
        .route("/tickets/{id}/place", web::delete().to(clear_place))
        .route(
            "/tickets/{id}/place/suggestion",
            web::get().to(suggest_place),
        )
        .route("/tickets/{id}/place/refresh", web::post().to(refresh_place))
        .route("/tickets/{id}/place/keep", web::post().to(keep_site_move))
        .configure(crate::handlers::place_brief::config_ticket);
}

/// The caller's places reader, when it may see a ticket's place at all:
/// staff. Anyone else is answered as for a ticket with no place.
fn staff_reader(access: &TicketAccess) -> Option<PlaceReader> {
    let reader = PlaceReader::from_auth(&access.auth);
    reader.sees_everything().then_some(reader)
}

/// What the geocoder answers for `copy`'s address, when it has text and no
/// pin, location is on for the server and the workspace's map is on.
async fn geocoded_for(
    tc: &mut TenantConn,
    location: &Location,
    copy: &TicketPlaceCopy,
) -> Option<Geocoded> {
    if !ticket_places::needs_geocode(copy) {
        return None;
    }
    let hash = copy.address_hash.clone()?;
    let (location, country) = geocoding_country(tc, location)?;
    let answer = match location
        .geocode_now(sites::address_fields(copy), country)
        .await
    {
        Ok(GeocodeNow::Done(found)) => geocode::answer(&found),
        Ok(GeocodeNow::Pending) => None,
        Err(e) => {
            error!(error = %e, "placing a ticket's address failed");
            None
        }
    }?;
    Some(Geocoded { hash, answer })
}

/// `GET /api/tickets/{id}/place`
pub async fn get_place(mut tc: TenantConn, access: TicketAccess) -> HttpResponse {
    let Some(reader) = staff_reader(&access) else {
        return not_found();
    };
    let ticket_id = access.ticket_id;
    match tc.run(|conn| ticket_places::get(conn, &reader, ticket_id)) {
        Ok(Some(view)) => HttpResponse::Ok().json(ticket_places::rest_json(&view)),
        Ok(None) => not_found(),
        Err(e) => place_error(e.into()),
    }
}

#[derive(Debug, Default, Deserialize)]
pub struct AddressBody {
    #[serde(default)]
    pub street: Option<String>,
    #[serde(default)]
    pub city: Option<String>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub postal_code: Option<String>,
    #[serde(default)]
    pub country: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PinBody {
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Deserialize)]
pub struct PositionBody {
    pub lat: f64,
    pub lon: f64,
}

/// An address search candidate, as `POST /api/location/search` gives it.
#[derive(Debug, Deserialize)]
pub struct CandidateBody {
    pub position: PositionBody,
    pub precision: String,
    pub source: String,
    #[serde(default)]
    pub place_confirmed: bool,
    #[serde(default)]
    pub locality: Option<String>,
    #[serde(default)]
    pub postcode: Option<String>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub country: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct PlaceBody {
    #[serde(default)]
    pub site_id: Option<i32>,
    #[serde(default)]
    pub location_id: Option<i32>,
    #[serde(default)]
    pub address_id: Option<i32>,
    #[serde(default)]
    pub address: Option<AddressBody>,
    #[serde(default)]
    pub candidate: Option<CandidateBody>,
    #[serde(default)]
    pub pin: Option<PinBody>,
    #[serde(default)]
    pub residential: Option<bool>,
}

fn unprocessable(code: &str, message: &str) -> HttpResponse {
    errors::with_fields(
        actix_web::http::StatusCode::UNPROCESSABLE_ENTITY,
        code,
        message,
        serde_json::json!({}),
    )
}

/// The source a body names, or why it names none or several. A person's
/// address is read here, as the caller, under the contact rule: one the
/// caller may not read answers as a place that doesn't exist.
fn source_of(
    tc: &mut TenantConn,
    access: &TicketAccess,
    body: PlaceBody,
) -> Result<PlaceSource, Box<HttpResponse>> {
    let by_site = body.site_id.is_some() || body.location_id.is_some();
    let by_person = body.address_id.is_some();
    let by_address = body.address.is_some() || body.candidate.is_some();
    let by_pin = body.pin.is_some() && !by_address;
    let named = [by_site, by_person, by_address, by_pin]
        .iter()
        .filter(|b| **b)
        .count();
    if named == 0 {
        return Err(Box::new(unprocessable(
            "REQUIRED",
            "Choose a site, a person's address, an address or a pin",
        )));
    }
    if named > 1 || (body.pin.is_some() && body.candidate.is_some()) {
        return Err(Box::new(unprocessable(
            "ONE_PLACE",
            "A place is one of a site, a person's address, an address or a pin",
        )));
    }
    if by_site {
        return Ok(PlaceSource::Site {
            site_id: body.site_id,
            location_id: body.location_id,
        });
    }
    if let Some(id) = body.address_id {
        let found = tc.run(|conn| crate::repository::user_contact::get_address(conn, id));
        let address = match found {
            Ok(Some(address)) => address,
            Ok(None) => return Err(Box::new(not_found())),
            Err(e) => {
                error!(error = %e, "reading an address for a ticket's place failed");
                return Err(Box::new(errors::internal("Failed to process the place")));
            }
        };
        if crate::handlers::user_contact::guard_contact_access(&access.auth, tc, address.user_uuid)
            .is_some()
        {
            return Err(Box::new(not_found()));
        }
        // Its pin, while the workspace's map is on and the pin stands for
        // the text (`repository::address_pins`); the copy checks the hash.
        let pin = match tc.run(crate::repository::address_pins::map_on) {
            Ok(true) => Some(TicketPlacePin {
                latitude: address.latitude,
                longitude: address.longitude,
                geocode_precision: address.geocode_precision.clone(),
                geocode_source: address.geocode_source.clone(),
                geocode_place_confirmed: address.geocode_place_confirmed,
                geocoded_at: address.geocoded_at,
                geocoded_hash: address.geocoded_hash.clone(),
            }),
            Ok(false) => None,
            Err(e) => {
                error!(error = %e, "reading the workspace's map for a ticket's place failed");
                None
            }
        };
        return Ok(PlaceSource::PersonAddress {
            person: address.user_uuid,
            address_type: address.address_type,
            pin,
            address: AddressParts {
                street: address.street,
                city: address.city,
                region: address.region,
                postal_code: address.postal_code,
                country: address.country,
            },
        });
    }
    if by_address {
        let given = body.address.unwrap_or_default();
        let (address, pin) = match body.candidate {
            Some(c) => (
                AddressParts {
                    street: given.street,
                    city: given.city.or(c.locality),
                    region: given.region.or(c.region),
                    postal_code: given.postal_code.or(c.postcode),
                    country: given.country.or(c.country),
                },
                Some(GivenPin::Found {
                    latitude: c.position.lat,
                    longitude: c.position.lon,
                    precision: c.precision,
                    source: c.source,
                    place_confirmed: c.place_confirmed,
                }),
            ),
            None => (
                AddressParts {
                    street: given.street,
                    city: given.city,
                    region: given.region,
                    postal_code: given.postal_code,
                    country: given.country,
                },
                body.pin.map(|p| GivenPin::Manual {
                    latitude: p.latitude,
                    longitude: p.longitude,
                }),
            ),
        };
        return Ok(PlaceSource::Typed { address, pin });
    }
    match body.pin {
        Some(pin) => Ok(PlaceSource::Pin {
            latitude: pin.latitude,
            longitude: pin.longitude,
        }),
        None => Err(Box::new(unprocessable(
            "REQUIRED",
            "Choose a site, a person's address, an address or a pin",
        ))),
    }
}

/// `PUT /api/tickets/{id}/place`
pub async fn set_place(
    mut tc: TenantConn,
    access: TicketAccess,
    location: Location,
    body: web::Json<PlaceBody>,
) -> HttpResponse {
    let Some(reader) = staff_reader(&access) else {
        return not_found();
    };
    let ticket_id = access.ticket_id;
    let body = body.into_inner();
    let residential = body.residential;
    let source = match source_of(&mut tc, &access, body) {
        Ok(source) => source,
        Err(answer) => return *answer,
    };
    let input = PlaceInput {
        source,
        residential,
    };
    // The copy first, to ask the geocoder before the write when it has an
    // address and no pin; the write makes the copy again under its locks.
    let copy = match tc.run_result(|conn| ticket_places::resolve(conn, &reader, &input)) {
        Ok(copy) => copy,
        Err(e) => return place_error(e),
    };
    let geocoded = geocoded_for(&mut tc, &location, &copy).await;
    let actor = access.auth.user_uuid;
    match tc.run_result(|conn| {
        ticket_places::set_place(
            conn,
            &reader,
            ticket_id,
            &input,
            geocoded.as_ref(),
            Some(actor),
        )
    }) {
        Ok(place) => HttpResponse::Ok().json(ticket_places::rest_json(&PlaceView {
            place,
            site_moved_at: None,
        })),
        Err(e) => place_error(e),
    }
}

#[derive(Debug, Deserialize)]
pub struct MarkBody {
    pub residential: bool,
}

/// `PATCH /api/tickets/{id}/place`
pub async fn mark_place(
    mut tc: TenantConn,
    access: TicketAccess,
    body: web::Json<MarkBody>,
) -> HttpResponse {
    let Some(reader) = staff_reader(&access) else {
        return not_found();
    };
    let ticket_id = access.ticket_id;
    let residential = body.residential;
    match tc
        .run_result(|conn| ticket_places::set_residential(conn, &reader, ticket_id, residential))
    {
        Ok(view) => HttpResponse::Ok().json(ticket_places::rest_json(&view)),
        Err(e) => place_error(e),
    }
}

/// `GET /api/tickets/{id}/place/suggestion`
pub async fn suggest_place(mut tc: TenantConn, access: TicketAccess) -> HttpResponse {
    let Some(reader) = staff_reader(&access) else {
        return not_found();
    };
    let ticket_id = access.ticket_id;
    match tc.run_result(|conn| ticket_suggestion::for_ticket(conn, &reader, ticket_id)) {
        Ok(suggestion) => HttpResponse::Ok().json(ticket_suggestion::rest_json(&suggestion)),
        Err(e) => place_error(e),
    }
}

/// `DELETE /api/tickets/{id}/place`: 204, or 404 when it had none.
pub async fn clear_place(mut tc: TenantConn, access: TicketAccess) -> HttpResponse {
    let Some(reader) = staff_reader(&access) else {
        return not_found();
    };
    let ticket_id = access.ticket_id;
    match tc.run_result(|conn| ticket_places::clear_place(conn, &reader, ticket_id)) {
        Ok(true) => HttpResponse::NoContent().finish(),
        Ok(false) => not_found(),
        Err(e) => place_error(e),
    }
}

/// `POST /api/tickets/{id}/place/refresh`
pub async fn refresh_place(
    mut tc: TenantConn,
    access: TicketAccess,
    location: Location,
) -> HttpResponse {
    let Some(reader) = staff_reader(&access) else {
        return not_found();
    };
    let ticket_id = access.ticket_id;
    let copy = match tc.run_result(|conn| ticket_places::refresh_copy(conn, &reader, ticket_id)) {
        Ok(copy) => copy,
        Err(e) => return place_error(e),
    };
    let geocoded = geocoded_for(&mut tc, &location, &copy).await;
    match tc.run_result(|conn| {
        ticket_places::refresh_place(conn, &reader, ticket_id, geocoded.as_ref())
    }) {
        Ok(place) => HttpResponse::Ok().json(ticket_places::rest_json(&PlaceView {
            place,
            site_moved_at: None,
        })),
        Err(e) => place_error(e),
    }
}

/// `POST /api/tickets/{id}/place/keep`
pub async fn keep_site_move(mut tc: TenantConn, access: TicketAccess) -> HttpResponse {
    let Some(reader) = staff_reader(&access) else {
        return not_found();
    };
    let ticket_id = access.ticket_id;
    match tc.run_result(|conn| ticket_places::keep_site_move(conn, &reader, ticket_id)) {
        Ok(view) => HttpResponse::Ok().json(ticket_places::rest_json(&view)),
        Err(e) => place_error(e),
    }
}
