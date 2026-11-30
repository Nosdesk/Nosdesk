//! Structured error responses for HTTP handlers.
//!
//! # Two patterns, one wire shape
//!
//! Handlers can produce error responses two ways. Both render the
//! same JSON shape (`{ "error": "...", "code": "..." }`); pick
//! whichever fits the surrounding code:
//!
//! ## 1. Free-function helpers (`errors::forbidden(...)` etc.)
//!
//! Returns an `HttpResponse` directly. For handlers that stay
//! `impl Responder` because nothing in them is fallible, and for the
//! bespoke shapes the enum doesn't cover (`*_with_code`,
//! `too_many_requests`, `externally_managed`, ...).
//!
//! ```ignore
//! pub async fn flag(req: HttpRequest) -> impl Responder {
//!     if !is_admin(&claims) {
//!         return errors::forbidden("Admin required");
//!     }
//!     HttpResponse::Ok().json(...)
//! }
//! ```
//!
//! ## 2. `ApiError` enum + `?` operator (canonical Actix shape)
//!
//! Implements [`actix_web::ResponseError`], so handlers returning
//! `Result<HttpResponse, ApiError>` get the `?` operator and
//! automatic conversion from common error types (`diesel::Error`,
//! `r2d2::Error`, `actix_web::Error`). This is the shape of every
//! handler that calls a fallible helper, and the one new handlers
//! should take.
//!
//! Every builder stamps an [`ErrorKind`] on the response it returns, so the
//! canonical request event reports `error_kind` whichever pattern produced
//! the response. Only a raw `HttpResponse::BadRequest()` built by hand in a
//! handler carries no kind; use the builders.
//!
//! ```ignore
//! pub async fn flag(req: HttpRequest, pool: web::Data<Pool>)
//!     -> Result<HttpResponse, ApiError>
//! {
//!     let mut conn = pool.get()?;        // r2d2::Error → 503
//!     let user = users::get(&mut conn)?; // diesel::Error → mapped
//!     if !is_admin(&claims) {
//!         return Err(ApiError::Forbidden("Admin required".into()));
//!     }
//!     Ok(HttpResponse::Ok().json(...))
//! }
//! ```
//!
//! Both patterns produce identical JSON. The enum delegates to the
//! free functions internally, so clients can't tell which the
//! handler used.
//!
//! Fallible helpers return `Result<T, ApiError>`, or `actix_web::Result<T>`
//! when the failure is a bespoke response (see [`from_response`]); never
//! `Result<T, HttpResponse>`, which is too large an error type for `?`
//! (clippy `result_large_err`). Both propagate with `?` from a
//! `Result<HttpResponse, ApiError>` handler.
//!
//! # Error-code naming
//!
//! `SCREAMING_SNAKE_CASE`, domain-prefixed where useful
//! (`AUTH_REQUIRED`, `DB_UNIQUE_VIOLATION`, `RESOURCE_NOT_FOUND`).
//! Keep them stable; clients branch on them.

use actix_web::http::StatusCode;
use actix_web::{web, HttpResponse, ResponseError};
use serde_json::json;
use tracing::error;

use crate::db::{DbConnection, Pool};

// =================================================================
// Error kind stamp
// =================================================================

/// Stable, low-cardinality machine code for an error response, attached to
/// the response extensions by every builder below so the canonical wide
/// event can report `error_kind` without any handler restating it. Distinct
/// from `status_code`: it separates a unique-violation 409 from a plain
/// conflict, and a pool outage 503 from a service-unavailable 503, so
/// `group by error_kind` is possible. Read by
/// `middleware::request_context::emit_canonical_event`.
#[derive(Clone, Copy)]
pub struct ErrorKind(pub &'static str);

/// Attach `kind` to `resp`. Every builder ends with this; a later stamp
/// replaces an earlier one, which is how `db_error` overrides the kind of
/// the builder it delegates to.
fn stamp(mut resp: HttpResponse, kind: &'static str) -> HttpResponse {
    resp.extensions_mut().insert(ErrorKind(kind));
    resp
}

// =================================================================
// Standard error builders
// =================================================================

/// 400 Bad Request — caller sent malformed or invalid input.
/// Uses the generic `BAD_REQUEST` code; callers needing a more
/// specific error code use [`bad_request_with_code`].
pub fn bad_request(message: impl Into<String>) -> HttpResponse {
    bad_request_with_code(message, "BAD_REQUEST")
}

/// 400 Bad Request with a specific machine-readable code clients
/// can branch on (e.g. `INVALID_EMAIL`, `WEAK_PASSWORD`).
pub fn bad_request_with_code(message: impl Into<String>, code: &str) -> HttpResponse {
    stamp(
        HttpResponse::BadRequest().json(json!({
            "error": message.into(),
            "code": code,
        })),
        "bad_request",
    )
}

/// [`bad_request_with_code`] plus a `details` object saying where the
/// problem is, for a client that marks the offending input.
pub fn bad_request_with_details(
    message: impl Into<String>,
    code: &str,
    details: serde_json::Value,
) -> HttpResponse {
    stamp(
        HttpResponse::BadRequest().json(json!({
            "error": message.into(),
            "code": code,
            "details": details,
        })),
        "bad_request",
    )
}

/// 401 Unauthorized — caller is unauthenticated.
pub fn unauthorized(message: impl Into<String>) -> HttpResponse {
    unauthorized_with_code(message, "AUTH_REQUIRED")
}

/// 401 Unauthorized with a specific machine-readable code.
pub fn unauthorized_with_code(message: impl Into<String>, code: &str) -> HttpResponse {
    // RFC 7235 requires a challenge on every 401. Sessions are bearer
    // tokens (cookie or header), so the scheme is `Bearer`; browsers only
    // prompt for Basic/Digest, so this never raises a native dialog.
    stamp(
        HttpResponse::Unauthorized()
            .insert_header(("WWW-Authenticate", "Bearer"))
            .json(json!({
                "error": message.into(),
                "code": code,
            })),
        "unauthorized",
    )
}

/// 403 Forbidden — caller is authenticated but lacks permission.
pub fn forbidden(message: impl Into<String>) -> HttpResponse {
    forbidden_with_code(message, "FORBIDDEN")
}

/// 403 Forbidden with a specific machine-readable code (e.g.
/// `seat_limit_reached`, which the control plane branches on).
pub fn forbidden_with_code(message: impl Into<String>, code: &str) -> HttpResponse {
    stamp(
        HttpResponse::Forbidden().json(json!({
            "error": message.into(),
            "code": code,
        })),
        "forbidden",
    )
}

/// 404 Not Found — the named entity doesn't exist or isn't visible.
/// The response body reads "{entity} not found"; clients also get
/// a structured `entity` field for programmatic dispatch.
pub fn not_found(entity: impl Into<String>) -> HttpResponse {
    let entity = entity.into();
    stamp(
        HttpResponse::NotFound().json(json!({
            "error": format!("{} not found", entity),
            "code": "RESOURCE_NOT_FOUND",
            "entity": entity,
        })),
        "not_found",
    )
}

/// 404 Not Found with a verbatim message — for cases where the
/// existing copy doesn't fit the "{entity} not found" template.
pub fn not_found_msg(message: impl Into<String>) -> HttpResponse {
    not_found_with_code(message, "RESOURCE_NOT_FOUND")
}

/// 404 Not Found with a specific machine-readable code.
pub fn not_found_with_code(message: impl Into<String>, code: &str) -> HttpResponse {
    stamp(
        HttpResponse::NotFound().json(json!({
            "error": message.into(),
            "code": code,
        })),
        "not_found",
    )
}

/// 409 Conflict — request violates a uniqueness or state constraint.
/// Uses the generic `CONFLICT` code; callers needing a more
/// specific code use [`conflict_with_code`].
pub fn conflict(message: impl Into<String>) -> HttpResponse {
    conflict_with_code(message, "CONFLICT")
}

/// 409 `ticket_merged`: a write to a ticket that was merged into another.
pub fn ticket_merged() -> HttpResponse {
    conflict_with_code(crate::repository::tickets::MERGED_TICKET, "ticket_merged")
}

/// 409 Conflict with a specific machine-readable code.
pub fn conflict_with_code(message: impl Into<String>, code: &str) -> HttpResponse {
    stamp(
        HttpResponse::Conflict().json(json!({
            "error": message.into(),
            "code": code,
        })),
        "conflict",
    )
}

/// 409 for a staff-seat action refused because the control plane owns the
/// identity in hosted mode. `code: "externally_managed"` is the stable code the
/// SPA reflects; the product must hand the caller off to the control plane.
/// Message of [`externally_managed`], for callers that report it per row.
pub const EXTERNALLY_MANAGED_MESSAGE: &str =
    "Team members are managed in the Nosdesk control plane. Add, re-role, or remove seats there.";

pub fn externally_managed() -> HttpResponse {
    let resp = conflict_with_code(EXTERNALLY_MANAGED_MESSAGE, "externally_managed");
    stamp(resp, "externally_managed")
}

/// 409 for a change to part of a hosted staff member's identity (name, avatar,
/// email addresses) that their Nosdesk account owns. Same code as
/// [`externally_managed`] so clients handle both alike; `manage_url` says where
/// the change can be made (see `utils::nosdesk_account::manage_url`).
pub fn identity_managed_in_account(is_self: bool, manage_url: Option<String>) -> HttpResponse {
    let message = if is_self {
        "This is managed in your Nosdesk account. Change it there."
    } else {
        "This is managed in their Nosdesk account. Change it there."
    };
    stamp(
        HttpResponse::Conflict().json(json!({
            "error": message,
            "code": "externally_managed",
            "manage_url": manage_url,
        })),
        "externally_managed",
    )
}

/// 409 for a local-credential action refused because local password auth is
/// disabled (hosted mode), where identity is SSO/portal-owned. Distinct from
/// [`externally_managed`]: this is not staff-specific (no one has a local
/// password in hosted), so it stays a plain "not available here".
pub fn local_auth_disabled() -> HttpResponse {
    let resp = conflict_with_code(
        "Local password authentication is disabled on this instance.",
        "local_auth_disabled",
    );
    stamp(resp, "local_auth_disabled")
}

/// 410 Gone — the resource existed but is permanently no longer
/// available, and no forwarding address is known. Used for one-shot
/// endpoints (e.g. initial-admin setup) once they have been consumed:
/// unlike 404, it tells the client not to retry. Uses the generic
/// `GONE` code; callers needing a specific code use [`gone_with_code`].
pub fn gone(message: impl Into<String>) -> HttpResponse {
    gone_with_code(message, "GONE")
}

/// 410 Gone with a specific machine-readable code.
pub fn gone_with_code(message: impl Into<String>, code: &str) -> HttpResponse {
    stamp(
        HttpResponse::Gone().json(json!({
            "error": message.into(),
            "code": code,
        })),
        "gone",
    )
}

/// 400 for a payload that failed several field checks at once. `errors`
/// lists them, one human-readable line per field, so a form can show all
/// of them in one round trip.
pub fn validation_failed(errors: Vec<String>) -> HttpResponse {
    stamp(
        HttpResponse::BadRequest().json(json!({
            "error": "Validation failed",
            "code": "VALIDATION_FAILED",
            "errors": errors,
        })),
        "bad_request",
    )
}

/// 413 Payload Too Large — the upload exceeds the configured limit.
pub fn payload_too_large(message: impl Into<String>) -> HttpResponse {
    stamp(
        HttpResponse::PayloadTooLarge().json(json!({
            "error": message.into(),
            "code": "PAYLOAD_TOO_LARGE",
        })),
        "payload_too_large",
    )
}

/// An upload the server refused, naming the file: `{error, code, file}`, so a
/// client can say which file and why without reading the message. 413 for a
/// file over the size limit, else 400.
pub fn file_refused(
    status: actix_web::http::StatusCode,
    message: impl Into<String>,
    code: &str,
    file: &str,
) -> HttpResponse {
    let kind = if status == actix_web::http::StatusCode::PAYLOAD_TOO_LARGE {
        "payload_too_large"
    } else {
        "bad_request"
    };
    stamp(
        HttpResponse::build(status).json(json!({
            "error": message.into(),
            "code": code,
            "file": file,
        })),
        kind,
    )
}

/// 422 Unprocessable Entity — request was syntactically valid but
/// semantically invalid (e.g. validation failure on a well-formed
/// payload). Use 400 for malformed input, 422 for "we understood it
/// but it can't be applied."
pub fn unprocessable_entity(message: impl Into<String>) -> HttpResponse {
    stamp(
        HttpResponse::UnprocessableEntity().json(json!({
            "error": message.into(),
            "code": "UNPROCESSABLE_ENTITY",
        })),
        "unprocessable_entity",
    )
}

/// 429 Too Many Requests — caller hit a rate limit. `retry_after` is
/// the suggested backoff in seconds; the value rides both the
/// `Retry-After` header (per RFC 6585) and the JSON body for clients
/// that read either.
pub fn too_many_requests(message: impl Into<String>, retry_after_secs: u64) -> HttpResponse {
    stamp(
        HttpResponse::TooManyRequests()
            .insert_header(("Retry-After", retry_after_secs.to_string()))
            .json(json!({
                "error": message.into(),
                "code": "RATE_LIMITED",
                "retry_after": retry_after_secs,
            })),
        "rate_limited",
    )
}

/// 500 Internal Server Error — generic server-side failure. Prefer
/// `db_error` or a more specific helper when applicable; the raw
/// 500 should be a last resort.
pub fn internal(message: impl Into<String>) -> HttpResponse {
    internal_with_code(message, "INTERNAL_ERROR")
}

/// 500 Internal Server Error with a specific machine-readable code.
pub fn internal_with_code(message: impl Into<String>, code: &str) -> HttpResponse {
    stamp(
        HttpResponse::InternalServerError().json(json!({
            "error": message.into(),
            "code": code,
        })),
        "internal",
    )
}

/// 502 Bad Gateway — an upstream this request depends on (a plugin
/// registry, a CDN) answered badly. Distinct from 503 so the client
/// knows retrying here will not help until the upstream does.
pub fn bad_gateway(message: impl Into<String>) -> HttpResponse {
    stamp(
        HttpResponse::BadGateway().json(json!({
            "error": message.into(),
            "code": "BAD_GATEWAY",
        })),
        "bad_gateway",
    )
}

/// 503 Service Unavailable — server is alive but a dependency is
/// temporarily down (DB pool exhausted, Redis unreachable, etc.).
/// Clients can retry with backoff.
pub fn service_unavailable(message: impl Into<String>) -> HttpResponse {
    stamp(
        HttpResponse::ServiceUnavailable()
            .insert_header(("Retry-After", "5"))
            .json(json!({
                "error": message.into(),
                "code": "SERVICE_UNAVAILABLE",
            })),
        "service_unavailable",
    )
}

/// The `{error, code}` body with extra diagnostic fields: a sample of the
/// rows a change would break, the limit the caller hit, a URL to retry
/// against. `extra` must be a JSON object; its `error` and `code` keys, if
/// any, are overwritten so the contract holds. The kind stamp follows the
/// status.
pub fn with_fields(
    status: StatusCode,
    code: &str,
    message: impl Into<String>,
    extra: serde_json::Value,
) -> HttpResponse {
    let mut body = match extra {
        serde_json::Value::Object(map) => map,
        _ => serde_json::Map::new(),
    };
    body.insert("error".into(), json!(message.into()));
    body.insert("code".into(), json!(code));
    stamp(
        HttpResponse::build(status).json(body),
        kind_for_status(status),
    )
}

/// The kind a builder stamps for a status, for bodies built by
/// [`with_fields`] rather than a status-specific builder.
fn kind_for_status(status: StatusCode) -> &'static str {
    match status {
        StatusCode::BAD_REQUEST => "bad_request",
        StatusCode::UNAUTHORIZED => "unauthorized",
        StatusCode::FORBIDDEN => "forbidden",
        StatusCode::NOT_FOUND => "not_found",
        StatusCode::CONFLICT => "conflict",
        StatusCode::GONE => "gone",
        StatusCode::PAYLOAD_TOO_LARGE => "payload_too_large",
        StatusCode::UNPROCESSABLE_ENTITY => "unprocessable_entity",
        StatusCode::TOO_MANY_REQUESTS => "rate_limited",
        StatusCode::PAYMENT_REQUIRED => "payment_required",
        StatusCode::BAD_GATEWAY => "bad_gateway",
        StatusCode::SERVICE_UNAVAILABLE => "service_unavailable",
        s if s.is_server_error() => "internal",
        _ => "other",
    }
}

// =================================================================
// Diesel error mapping
// =================================================================

/// Map a Diesel error to the appropriate HTTP status + structured
/// body. Logs the raw error so operators can find it in the server
/// log without leaking column names or input values to clients.
pub fn db_error(err: &diesel::result::Error) -> HttpResponse {
    use diesel::result::DatabaseErrorKind as Kind;
    use diesel::result::Error;

    let (resp, kind) = match err {
        Error::NotFound => (
            HttpResponse::NotFound().json(json!({
                "error": "Resource not found",
                "code": "RESOURCE_NOT_FOUND",
            })),
            "not_found",
        ),
        // An account event refused on an address another account holds
        // (`repository::addresses`): 409 "address in use" (D2), or a neutral
        // 400 "couldn't verify" (D4).
        Error::DatabaseError(..) if crate::repository::addresses::refusal(err).is_some() => {
            match crate::repository::addresses::refusal(err) {
                Some(crate::repository::addresses::Refusal::InUse) => (
                    HttpResponse::Conflict().json(json!({
                        "error": crate::repository::addresses::refusal_message(
                            crate::repository::addresses::Refusal::InUse,
                        ),
                        "code": "ADDRESS_IN_USE",
                    })),
                    "conflict",
                ),
                _ => (
                    HttpResponse::BadRequest().json(json!({
                        "error": crate::repository::addresses::refusal_message(
                            crate::repository::addresses::Refusal::NotVerified,
                        ),
                        "code": "ADDRESS_NOT_VERIFIED",
                    })),
                    "bad_request",
                ),
            }
        }
        // A kind rule refused the write (a contact seated, given a credential
        // or named outside its home; an account without a reason): a 400
        // with the rule's own words, never a 500 or a silent success.
        Error::DatabaseError(..) if crate::repository::addresses::contact_rule(err) => (
            HttpResponse::BadRequest().json(json!({
                "error": crate::repository::addresses::contact_rule_message(err),
                "code": "CONTACT_RULE",
            })),
            "bad_request",
        ),
        Error::DatabaseError(kind, info) => {
            error!(error = ?err, ?kind, message = info.message(), "DB error");
            match kind {
                Kind::UniqueViolation => (
                    HttpResponse::Conflict().json(json!({
                        "error": "A record with these values already exists",
                        "code": "DB_UNIQUE_VIOLATION",
                    })),
                    "db_unique_violation",
                ),
                Kind::ForeignKeyViolation => (
                    HttpResponse::BadRequest().json(json!({
                        "error": "Referenced record does not exist",
                        "code": "DB_FOREIGN_KEY_VIOLATION",
                    })),
                    "db_constraint_violation",
                ),
                Kind::NotNullViolation => (
                    HttpResponse::BadRequest().json(json!({
                        "error": "A required field was missing",
                        "code": "DB_NOT_NULL_VIOLATION",
                    })),
                    "db_constraint_violation",
                ),
                Kind::CheckViolation => (
                    HttpResponse::BadRequest().json(json!({
                        "error": "A field value violated a database constraint",
                        "code": "DB_CHECK_VIOLATION",
                    })),
                    "db_constraint_violation",
                ),
                _ => (
                    HttpResponse::InternalServerError().json(json!({
                        "error": "Database operation failed",
                        "code": "DB_ERROR",
                    })),
                    "db_error",
                ),
            }
        }
        // Connection-level errors — most likely a transient
        // infrastructure problem rather than a request problem.
        Error::BrokenTransactionManager | Error::AlreadyInTransaction => {
            error!(error = ?err, "DB transaction state error");
            (
                service_unavailable("Database transaction error"),
                "db_error",
            )
        }
        _ => {
            error!(error = ?err, "Unhandled DB error");
            (
                HttpResponse::InternalServerError().json(json!({
                    "error": "Database operation failed",
                    "code": "DB_ERROR",
                })),
                "db_error",
            )
        }
    };
    stamp(resp, kind)
}

// =================================================================
// Pool acquisition
// =================================================================

/// Acquire a DB connection from the pool, returning a 503 response
/// on exhaustion or timeout. Replaces the panic-on-failure
/// `pool.get().unwrap()` pattern that's scattered through the
/// older handlers, pool exhaustion is a normal runtime condition
/// under load, not a programming error.
pub fn db_conn(pool: &web::Data<Pool>) -> Result<DbConnection, ApiError> {
    Ok(pool.get()?)
}

/// Carry a fully built response (bespoke body, headers, a redirect) as an
/// `actix_web::Error`, for helpers whose failure isn't one of the plain
/// [`ApiError`] shapes. `cause` is what logs see, so keep it a fixed
/// literal, never request content.
pub fn from_response(cause: &'static str, resp: HttpResponse) -> actix_web::Error {
    BuiltResponse::new(cause, resp).into()
}

/// A built response carried as an error, rendered the same every time it is
/// asked for. actix's `InternalError::from_response` hands its response out
/// once and renders an empty 500 after that, and a failed request's error is
/// rendered more than once: the request log reads its status before actix
/// writes it to the client.
pub struct BuiltResponse {
    cause: &'static str,
    status: StatusCode,
    headers: actix_web::http::header::HeaderMap,
    body: actix_web::web::Bytes,
    kind: Option<ErrorKind>,
}

impl BuiltResponse {
    fn new(cause: &'static str, resp: HttpResponse) -> Self {
        let kind = resp.extensions().get::<ErrorKind>().copied();
        let (head, body) = resp.into_parts();
        // Every error response here is a buffered body (JSON, text, a
        // redirect's empty one), never a stream.
        let body = actix_web::body::MessageBody::try_into_bytes(body).unwrap_or_else(|_| {
            tracing::error!(
                kind = cause,
                "an error response carried a streaming body; sending it empty"
            );
            actix_web::web::Bytes::new()
        });
        Self {
            cause,
            status: head.status(),
            headers: head.headers().clone(),
            body,
            kind,
        }
    }
}

impl std::fmt::Debug for BuiltResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BuiltResponse")
            .field("cause", &self.cause)
            .field("status", &self.status)
            .finish()
    }
}

impl std::fmt::Display for BuiltResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.cause)
    }
}

impl actix_web::ResponseError for BuiltResponse {
    fn status_code(&self) -> StatusCode {
        self.status
    }

    fn error_response(&self) -> HttpResponse {
        let mut resp =
            HttpResponse::with_body(self.status, self.body.clone()).map_into_boxed_body();
        for (name, value) in self.headers.iter() {
            resp.headers_mut().append(name.clone(), value.clone());
        }
        if let Some(kind) = self.kind {
            resp.extensions_mut().insert(kind);
        }
        resp
    }
}

// =================================================================
// The envelope as an `actix_web::Error`
// =================================================================
//
// For middleware, extractors and handlers that return `actix_web::Error`.
// Use these, never `actix_web::error::Error*` (`ErrorNotFound("...")` and
// the rest), whose body is plain text with no code; `error_envelope_lint`
// holds that. The message is shown to the client, so keep it free of
// internal detail.

/// 400 `BAD_REQUEST`.
pub fn bad_request_error(message: impl Into<String>) -> actix_web::Error {
    ApiError::BadRequest(message.into()).into()
}

/// 401 `AUTH_REQUIRED`, with a bare `Bearer` challenge.
pub fn unauthorized_error(message: impl Into<String>) -> actix_web::Error {
    ApiError::Unauthorized(message.into()).into()
}

/// 401 `INVALID_TOKEN`: a credential was presented and failed. The challenge
/// says so (`Bearer error="invalid_token"`, RFC 6750 section 3); with no
/// credential, use [`unauthorized_error`], whose challenge is bare.
pub fn invalid_token_error(message: impl Into<String>) -> actix_web::Error {
    let mut resp = unauthorized_with_code(message, "INVALID_TOKEN");
    resp.headers_mut().insert(
        actix_web::http::header::WWW_AUTHENTICATE,
        actix_web::http::header::HeaderValue::from_static("Bearer error=\"invalid_token\""),
    );
    from_response("invalid token", resp)
}

/// 403 `FORBIDDEN`.
pub fn forbidden_error(message: impl Into<String>) -> actix_web::Error {
    ApiError::Forbidden(message.into()).into()
}

/// 404 `RESOURCE_NOT_FOUND`.
pub fn not_found_error(message: impl Into<String>) -> actix_web::Error {
    ApiError::NotFoundMsg(message.into()).into()
}

/// 413 `PAYLOAD_TOO_LARGE`.
pub fn payload_too_large_error(message: impl Into<String>) -> actix_web::Error {
    from_response("payload too large", payload_too_large(message))
}

/// 500 `INTERNAL_ERROR`.
pub fn internal_error(message: impl Into<String>) -> actix_web::Error {
    ApiError::Internal(message.into()).into()
}

// =================================================================
// Extractor failures and unknown API routes
// =================================================================

/// The envelope for a request actix couldn't extract: a body that isn't the
/// JSON or form the route takes, a query or path that doesn't parse. The
/// status is the extractor's own; the message describes the request, never
/// the server.
fn extractor_error(status: StatusCode, message: impl Into<String>) -> actix_web::Error {
    let code = match status {
        StatusCode::NOT_FOUND => "RESOURCE_NOT_FOUND",
        StatusCode::PAYLOAD_TOO_LARGE => "PAYLOAD_TOO_LARGE",
        _ => "BAD_REQUEST",
    };
    from_response(
        "request could not be read",
        with_fields(status, code, message, json!({})),
    )
}

/// `web::JsonConfig` with `limit` whose failures answer with the envelope.
pub fn json_config(limit: usize) -> web::JsonConfig {
    use actix_web::error::JsonPayloadError as E;
    web::JsonConfig::default()
        .limit(limit)
        .error_handler(|err, _| {
            let status = err.status_code();
            let message = match &err {
                E::Deserialize(e) => format!("Invalid JSON body: {e}"),
                E::OverflowKnownLength { .. } | E::Overflow { .. } => {
                    "Request body is too large".to_string()
                }
                E::ContentType => "Expected a JSON body (Content-Type: application/json)".into(),
                _ => "Invalid JSON body".to_string(),
            };
            extractor_error(status, message)
        })
}

/// `web::FormConfig` with `limit` whose failures answer with the envelope.
pub fn form_config(limit: usize) -> web::FormConfig {
    use actix_web::error::UrlencodedError as E;
    web::FormConfig::default()
        .limit(limit)
        .error_handler(|err, _| {
            let status = err.status_code();
            let message = match &err {
                E::Overflow { .. } | E::UnknownLength => "Request body is too large",
                E::ContentType => "Expected a form body",
                _ => "Invalid form body",
            };
            extractor_error(status, message)
        })
}

/// `web::QueryConfig` whose failures answer with the envelope.
pub fn query_config() -> web::QueryConfig {
    use actix_web::error::QueryPayloadError as E;
    web::QueryConfig::default().error_handler(|err, _| {
        let status = err.status_code();
        let message = match &err {
            E::Deserialize(e) => format!("Invalid query string: {e}"),
            _ => "Invalid query string".to_string(),
        };
        extractor_error(status, message)
    })
}

/// `web::PathConfig` whose failures answer with the envelope.
pub fn path_config() -> web::PathConfig {
    use actix_web::error::PathError as E;
    web::PathConfig::default().error_handler(|err, _| {
        let status = err.status_code();
        let message = match &err {
            E::Deserialize(e) => format!("Invalid path: {e}"),
            _ => "Invalid path".to_string(),
        };
        extractor_error(status, message)
    })
}

/// Default service for the API scopes: a path no route under the scope
/// matches. A scope's middleware wraps its default service, so an unknown
/// path is refused the same way (401 without a credential) before this runs.
pub async fn api_route_not_found() -> HttpResponse {
    not_found_msg("No such API route")
}

// =================================================================
// ApiError: canonical Actix error enum
// =================================================================

/// Error type for handlers that return `Result<HttpResponse, ApiError>`.
///
/// Implements [`actix_web::ResponseError`] so handlers get the `?`
/// operator and automatic conversion from common error types
/// (`diesel::result::Error`, `r2d2::Error`). Variants delegate to
/// the free-function helpers above, so the JSON shape on the wire
/// is identical regardless of which pattern a handler uses.
#[derive(thiserror::Error, Debug)]
pub enum ApiError {
    #[error("{0}")]
    BadRequest(String),

    #[error("{0}")]
    Unauthorized(String),

    #[error("{0}")]
    Forbidden(String),

    /// Body renders as `{entity} not found`.
    #[error("{0} not found")]
    NotFound(String),

    /// 404 with the message verbatim, for copy the entity template
    /// doesn't fit (see [`not_found_msg`]).
    #[error("{0}")]
    NotFoundMsg(String),

    #[error("{0}")]
    Conflict(String),

    #[error("{0}")]
    Internal(String),

    #[error("{0}")]
    ServiceUnavailable(String),

    /// Diesel error, mapped via [`db_error`] when rendered.
    #[error(transparent)]
    Database(#[from] diesel::result::Error),

    /// Pool acquire failure, renders as 503.
    #[error(transparent)]
    Pool(#[from] r2d2::Error),

    /// A ready actix error (a bespoke response from [`from_response`], or
    /// an `actix_web::Result` helper), passed through as is. Renders and
    /// stamps whatever it already carries; nothing is added here. This
    /// makes `ApiError` `!Send`: it is the handler-side type, so don't
    /// return it from `web::block` or a spawned task.
    #[error(transparent)]
    Actix(#[from] actix_web::Error),
}

/// A ticket write's refusal is the caller's mistake: 400 `INVALID_ASSIGNEE` for
/// an assignee who can't work tickets, 409 `ticket_merged` for a merged ticket,
/// 400 for plan fields that break the plan's rules.
impl From<crate::repository::tickets::TicketWriteError> for ApiError {
    fn from(err: crate::repository::tickets::TicketWriteError) -> Self {
        use crate::repository::tickets::TicketWriteError;
        match err {
            TicketWriteError::IneligibleAssignee(_) => ApiError::Actix(from_response(
                "ineligible assignee",
                bad_request_with_code(
                    crate::repository::tickets::INELIGIBLE_ASSIGNEE,
                    "INVALID_ASSIGNEE",
                ),
            )),
            TicketWriteError::Merged => {
                ApiError::Actix(from_response("merged ticket", ticket_merged()))
            }
            TicketWriteError::Plan(e) => ApiError::BadRequest(e.to_string()),
            TicketWriteError::Database(e) => ApiError::Database(e),
        }
    }
}

impl ResponseError for ApiError {
    fn status_code(&self) -> StatusCode {
        match self {
            ApiError::BadRequest(_) => StatusCode::BAD_REQUEST,
            ApiError::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            ApiError::Forbidden(_) => StatusCode::FORBIDDEN,
            ApiError::NotFound(_) | ApiError::NotFoundMsg(_) => StatusCode::NOT_FOUND,
            ApiError::Conflict(_) => StatusCode::CONFLICT,
            ApiError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
            ApiError::ServiceUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            ApiError::Database(diesel::result::Error::NotFound) => StatusCode::NOT_FOUND,
            ApiError::Database(e) if crate::repository::addresses::contact_rule(e) => {
                StatusCode::BAD_REQUEST
            }
            ApiError::Database(e) if crate::repository::addresses::refusal(e).is_some() => {
                match crate::repository::addresses::refusal(e) {
                    Some(crate::repository::addresses::Refusal::InUse) => StatusCode::CONFLICT,
                    _ => StatusCode::BAD_REQUEST,
                }
            }
            ApiError::Database(diesel::result::Error::DatabaseError(kind, _)) => {
                use diesel::result::DatabaseErrorKind as Kind;
                match kind {
                    Kind::UniqueViolation => StatusCode::CONFLICT,
                    Kind::ForeignKeyViolation | Kind::NotNullViolation | Kind::CheckViolation => {
                        StatusCode::BAD_REQUEST
                    }
                    _ => StatusCode::INTERNAL_SERVER_ERROR,
                }
            }
            ApiError::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
            ApiError::Pool(_) => StatusCode::SERVICE_UNAVAILABLE,
            ApiError::Actix(e) => e.as_response_error().status_code(),
        }
    }

    fn error_response(&self) -> HttpResponse {
        // Each builder stamps its own `ErrorKind`; nothing is added here.
        match self {
            ApiError::Actix(e) => e.error_response(),
            ApiError::BadRequest(m) => bad_request(m.clone()),
            ApiError::Unauthorized(m) => unauthorized(m.clone()),
            ApiError::Forbidden(m) => forbidden(m.clone()),
            ApiError::NotFound(entity) => not_found(entity.clone()),
            ApiError::NotFoundMsg(m) => not_found_msg(m.clone()),
            ApiError::Conflict(m) => conflict(m.clone()),
            ApiError::Internal(m) => internal(m.clone()),
            ApiError::ServiceUnavailable(m) => service_unavailable(m.clone()),
            ApiError::Database(e) => db_error(e),
            ApiError::Pool(e) => {
                error!(error = ?e, "DB pool acquire failed");
                // Same body as a dependency outage, distinct kind so a pool
                // exhaustion is separable from a generic 503 in the log.
                stamp(
                    service_unavailable("Database connection unavailable, please retry"),
                    "pool_unavailable",
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::body::to_bytes;

    /// Each extractor config answers a request it can't read with the
    /// envelope, keeping the extractor's status.
    #[actix_web::test]
    async fn extractor_configs_answer_with_the_envelope() {
        use actix_web::{test, App};

        #[derive(serde::Deserialize)]
        struct Body {
            #[allow(dead_code)]
            n: i32,
        }
        let app = test::init_service(
            App::new()
                .app_data(json_config(16))
                .app_data(form_config(16))
                .app_data(query_config())
                .app_data(path_config())
                .route("/json", web::post().to(|_: web::Json<Body>| async { "ok" }))
                .route("/form", web::post().to(|_: web::Form<Body>| async { "ok" }))
                .route(
                    "/query",
                    web::get().to(|_: web::Query<Body>| async { "ok" }),
                )
                .route(
                    "/path/{n}",
                    web::get().to(|_: web::Path<i32>| async { "ok" }),
                ),
        )
        .await;
        let cases = [
            (
                test::TestRequest::post()
                    .uri("/json")
                    .insert_header(("Content-Type", "application/json"))
                    .set_payload(r#"{"n":"x"}"#),
                StatusCode::BAD_REQUEST,
                "BAD_REQUEST",
            ),
            (
                test::TestRequest::post()
                    .uri("/json")
                    .insert_header(("Content-Type", "application/json"))
                    .set_payload(r#"{"n":1,"padding":"far too long"}"#),
                StatusCode::PAYLOAD_TOO_LARGE,
                "PAYLOAD_TOO_LARGE",
            ),
            (
                test::TestRequest::post()
                    .uri("/form")
                    .insert_header(("Content-Type", "application/x-www-form-urlencoded"))
                    .set_payload("n=x"),
                StatusCode::BAD_REQUEST,
                "BAD_REQUEST",
            ),
            (
                test::TestRequest::get().uri("/query?n=x"),
                StatusCode::BAD_REQUEST,
                "BAD_REQUEST",
            ),
            (
                test::TestRequest::get().uri("/path/x"),
                StatusCode::BAD_REQUEST,
                "BAD_REQUEST",
            ),
        ];
        for (req, status, code) in cases {
            let req = req.to_request();
            let what = req.path().to_string();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), status, "{what}");
            let body: serde_json::Value = test::read_body_json(resp).await;
            assert!(body["error"].is_string(), "{what}: {body}");
            assert_eq!(body["code"], code, "{what}: {body}");
        }
    }

    /// A handler's `Err(ApiError)` must render the same body as the
    /// free-function builder it delegates to, plus the `ErrorKind` stamp
    /// the canonical event reads.
    #[actix_web::test]
    async fn api_error_renders_the_builder_body_and_stamps_the_kind() {
        let rendered = HttpResponse::from_error(ApiError::Forbidden("Admin required".into()));
        assert_eq!(rendered.status(), StatusCode::FORBIDDEN);
        assert_eq!(
            rendered.extensions().get::<ErrorKind>().map(|k| k.0),
            Some("forbidden")
        );

        let expected = to_bytes(forbidden("Admin required").into_body())
            .await
            .unwrap();
        let actual = to_bytes(rendered.into_body()).await.unwrap();
        assert_eq!(actual, expected);
    }

    /// A built response renders the same however many times it is asked
    /// for: the request log renders a failed request's error before actix
    /// does, and a second render used to be an empty 500.
    #[actix_web::test]
    async fn a_built_response_renders_the_same_every_time() {
        let err = invalid_token_error("Invalid or expired token");
        for _ in 0..3 {
            let rendered = err.error_response();
            assert_eq!(rendered.status(), StatusCode::UNAUTHORIZED);
            assert_eq!(
                rendered
                    .headers()
                    .get(actix_web::http::header::WWW_AUTHENTICATE)
                    .and_then(|v| v.to_str().ok()),
                Some("Bearer error=\"invalid_token\"")
            );
            assert_eq!(kind_of(&rendered), Some("unauthorized"));
            let body: serde_json::Value =
                serde_json::from_slice(&to_bytes(rendered.into_body()).await.unwrap()).unwrap();
            assert_eq!(body["code"], "INVALID_TOKEN", "{body}");
        }
    }

    /// A wrapped actix error keeps its own response, stamp included when
    /// it came from a builder and absent when it did not.
    #[actix_web::test]
    async fn actix_variant_passes_the_response_through() {
        let bespoke = from_response("unit", HttpResponse::ImATeapot().body("brew"));
        let rendered = HttpResponse::from_error(ApiError::Actix(bespoke));
        assert_eq!(rendered.status(), StatusCode::IM_A_TEAPOT);
        assert!(rendered.extensions().get::<ErrorKind>().is_none());
        assert_eq!(to_bytes(rendered.into_body()).await.unwrap(), "brew");

        let built = from_response("unit", too_many_requests("slow down", 7));
        let rendered = HttpResponse::from_error(ApiError::Actix(built));
        assert_eq!(rendered.status(), StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(
            rendered.extensions().get::<ErrorKind>().map(|k| k.0),
            Some("rate_limited")
        );
    }

    fn kind_of(resp: &HttpResponse) -> Option<&'static str> {
        resp.extensions().get::<ErrorKind>().map(|k| k.0)
    }

    /// Every builder stamps the kind the canonical event reports, so a
    /// bare `errors::x(..)` return from an `impl Responder` handler is as
    /// observable as an `Err(ApiError)`.
    #[test]
    fn every_builder_stamps_its_kind() {
        let cases: Vec<(HttpResponse, &str)> = vec![
            (bad_request("x"), "bad_request"),
            (bad_request_with_code("x", "INVALID_EMAIL"), "bad_request"),
            (unauthorized("x"), "unauthorized"),
            (unauthorized_with_code("x", "TOKEN_EXPIRED"), "unauthorized"),
            (forbidden("x"), "forbidden"),
            (forbidden_with_code("x", "seat_limit_reached"), "forbidden"),
            (not_found("Ticket"), "not_found"),
            (not_found_msg("x"), "not_found"),
            (not_found_with_code("x", "workspace_not_found"), "not_found"),
            (
                validation_failed(vec!["email: required".into()]),
                "bad_request",
            ),
            (payload_too_large("x"), "payload_too_large"),
            (
                with_fields(
                    StatusCode::CONFLICT,
                    "last_owner",
                    "x",
                    json!({ "sample": [1] }),
                ),
                "conflict",
            ),
            (conflict("x"), "conflict"),
            (conflict_with_code("x", "SLUG_TAKEN"), "conflict"),
            (externally_managed(), "externally_managed"),
            (local_auth_disabled(), "local_auth_disabled"),
            (gone("x"), "gone"),
            (gone_with_code("x", "SETUP_DONE"), "gone"),
            (unprocessable_entity("x"), "unprocessable_entity"),
            (too_many_requests("x", 1), "rate_limited"),
            (internal("x"), "internal"),
            (internal_with_code("x", "BOOM"), "internal"),
            (service_unavailable("x"), "service_unavailable"),
            (bad_gateway("x"), "bad_gateway"),
        ];
        for (resp, expected) in &cases {
            assert_eq!(kind_of(resp), Some(*expected), "kind for {expected}");
        }
    }

    /// Extra fields ride alongside the contract keys and cannot replace them.
    #[actix_web::test]
    async fn with_fields_keeps_error_and_code() {
        let resp = with_fields(
            StatusCode::BAD_REQUEST,
            "UNKNOWN_KEY",
            "unknown include key",
            json!({ "key": "x", "allowed": ["a"], "error": "overwritten" }),
        );
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        let body: serde_json::Value =
            serde_json::from_slice(&to_bytes(resp.into_body()).await.unwrap()).unwrap();
        assert_eq!(body["error"], "unknown include key");
        assert_eq!(body["code"], "UNKNOWN_KEY");
        assert_eq!(body["allowed"], json!(["a"]));
    }

    /// `db_error` classifies Diesel failures finely enough to separate a
    /// unique violation from a constraint violation from an outage.
    #[test]
    fn db_error_stamps_by_diesel_kind() {
        use diesel::result::{DatabaseErrorInformation, DatabaseErrorKind, Error};

        struct Info;
        impl DatabaseErrorInformation for Info {
            fn message(&self) -> &str {
                "unit"
            }
            fn details(&self) -> Option<&str> {
                None
            }
            fn hint(&self) -> Option<&str> {
                None
            }
            fn table_name(&self) -> Option<&str> {
                None
            }
            fn column_name(&self) -> Option<&str> {
                None
            }
            fn constraint_name(&self) -> Option<&str> {
                None
            }
            fn statement_position(&self) -> Option<i32> {
                None
            }
        }
        let db = |kind| Error::DatabaseError(kind, Box::new(Info));

        assert_eq!(kind_of(&db_error(&Error::NotFound)), Some("not_found"));
        assert_eq!(
            kind_of(&db_error(&db(DatabaseErrorKind::UniqueViolation))),
            Some("db_unique_violation")
        );
        assert_eq!(
            kind_of(&db_error(&db(DatabaseErrorKind::ForeignKeyViolation))),
            Some("db_constraint_violation")
        );
        assert_eq!(
            kind_of(&db_error(&db(DatabaseErrorKind::Unknown))),
            Some("db_error")
        );
        assert_eq!(
            kind_of(&db_error(&Error::BrokenTransactionManager)),
            Some("db_error")
        );
    }
}
