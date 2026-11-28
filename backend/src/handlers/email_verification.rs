//! Redeem an address-confirmation link.
//!
//! Public and unauthenticated on purpose: the link is clicked from a mail
//! client, which may not be the browser holding the session, and requiring a
//! login first would mean a user who cannot receive mail at their signed-in
//! address can never confirm a second one. Possession of the token is the
//! proof; nothing here reveals anything to someone who does not hold one.

use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::json;
use tracing::{info, warn};

use crate::errors::ApiError;
use crate::handlers::helpers;
use crate::utils::reset_tokens::TokenType;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/verify-email", web::post().to(verify_email));
}

#[derive(Debug, Deserialize)]
pub struct VerifyEmailRequest {
    pub token: String,
}

/// `POST /api/public/verify-email`
///
/// Claiming the token and verifying the row are separate steps, and the claim
/// comes first: it is a single atomic UPDATE guarded on `is_used = false`, so
/// two clicks on the same link cannot both proceed.
///
/// Confirming an address is an account event: the mailbox answered, so the
/// address becomes the account's proven one (`repository::addresses`). The
/// address lock comes first, then the token. When another account holds the
/// address, the answer is a neutral "couldn't verify" (D4): the token is
/// spent, the refusal is logged for the operator, and the row stays
/// unverified.
pub async fn verify_email(
    db_pool: web::Data<crate::db::Pool>,
    _req: HttpRequest,
    body: web::Json<VerifyEmailRequest>,
) -> Result<HttpResponse, ApiError> {
    let mut conn = helpers::db_conn(&db_pool)?;
    let invalid =
        || ApiError::BadRequest("This confirmation link is invalid or has expired".into());

    // The address the token names, read without spending it, for the lock.
    let peeked = crate::repository::reset_tokens::find_token_by_hash(
        &mut conn,
        &crate::utils::reset_tokens::ResetTokenUtils::hash_token(&body.token),
    )
    .ok()
    .and_then(|t| t.metadata)
    .and_then(|m| {
        m.get("address")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
    });

    enum Done {
        Verified(uuid::Uuid, i64, String),
        NoLongerMatches(uuid::Uuid, i64),
        Refused(crate::repository::addresses::Refusal),
        Invalid,
    }
    let done = diesel::Connection::transaction::<_, diesel::result::Error, _>(&mut conn, |c| {
        if let Some(address) = peeked.as_deref() {
            crate::repository::addresses::lock(c, &[address])?;
        }
        let (user_uuid, metadata) =
            match crate::repository::reset_tokens::validate_and_consume_token_with_metadata(
                c,
                &body.token,
                TokenType::EmailVerification.as_str(),
            ) {
                Ok(claimed) => claimed,
                // Expired, already used, wrong type, or never existed. One
                // message for all of them: telling them apart tells a
                // token-guesser which of their guesses was once real.
                Err(_) => return Ok(Done::Invalid),
            };

        let Some(email_id) = metadata
            .as_ref()
            .and_then(|m| m.get("user_email_id"))
            .and_then(serde_json::Value::as_i64)
        else {
            warn!(%user_uuid, "email verification: token carries no user_email_id");
            return Ok(Done::Invalid);
        };
        let Some(address) = metadata
            .as_ref()
            .and_then(|m| m.get("address"))
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
        else {
            warn!(%user_uuid, "email verification: token carries no address");
            return Ok(Done::Invalid);
        };

        // The row was deleted, reassigned, or now holds a different address.
        // The token is still spent, which is correct: it was valid once and a
        // link is not a standing permission to verify whatever that row later
        // becomes.
        let still_matches = crate::repository::user_emails::get_email_by_id(c, email_id as i32)
            .ok()
            .is_some_and(|row| row.user_uuid == user_uuid && row.email == address);
        if !still_matches {
            return Ok(Done::NoLongerMatches(user_uuid, email_id));
        }

        let claim = crate::repository::addresses::claim(
            c,
            user_uuid,
            &address,
            crate::repository::addresses::How::Mailbox,
        )?;
        if let Some(refusal) = claim.refusal() {
            return Ok(Done::Refused(refusal));
        }
        match crate::repository::user_emails::mark_verified_if_matches(
            c,
            email_id as i32,
            user_uuid,
            &address,
        )? {
            1 => Ok(Done::Verified(user_uuid, email_id, address)),
            _ => Ok(Done::NoLongerMatches(user_uuid, email_id)),
        }
    });

    match done {
        Ok(Done::Verified(user_uuid, email_id, address)) => {
            info!(%user_uuid, email_id, "Email address confirmed");
            Ok(HttpResponse::Ok().json(json!({ "status": "verified", "email": address })))
        }
        Ok(Done::NoLongerMatches(user_uuid, email_id)) => {
            warn!(%user_uuid, email_id, "email verification: row no longer matches the token");
            Err(ApiError::BadRequest(
                "That address is no longer on this account".into(),
            ))
        }
        Ok(Done::Refused(refusal)) => Err(ApiError::BadRequest(
            crate::repository::addresses::refusal_message(refusal).into(),
        )),
        Ok(Done::Invalid) => Err(invalid()),
        Err(e) => {
            warn!(error = ?e, "email verification: update failed");
            Err(ApiError::Internal("Could not confirm this address".into()))
        }
    }
}
