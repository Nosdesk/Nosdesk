//! Reading a handler's answer back as a tool result.

use actix_web::http::StatusCode;
use actix_web::{HttpResponse, Responder, ResponseError};
use serde_json::Value;

use super::{ToolError, ToolErrorKind};

/// The JSON body of a handler's response, or the tool error its status means.
pub async fn handler_json(
    req: &actix_web::HttpRequest,
    responder: impl Responder,
) -> Result<Value, ToolError> {
    read(responder.respond_to(req).map_into_boxed_body()).await
}

/// [`handler_json`] for a handler that returns `Result<HttpResponse, E>`.
pub async fn handler_result_json<E: ResponseError>(
    result: Result<HttpResponse, E>,
) -> Result<Value, ToolError> {
    match result {
        Ok(resp) => read(resp).await,
        Err(e) => read(e.error_response()).await,
    }
}

async fn read(resp: HttpResponse) -> Result<Value, ToolError> {
    let status = resp.status();
    let bytes = actix_web::body::to_bytes(resp.into_body())
        .await
        .map_err(|_| ToolError::unavailable())?;
    let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    if status.is_success() {
        return Ok(body);
    }
    let message = body
        .get("error")
        .or_else(|| body.get("message"))
        .and_then(Value::as_str)
        .map(str::to_string);
    Err(error_for(status, message))
}

/// The tool error an HTTP status means. A server failure's own words stay in
/// the server log; the agent gets the kind.
fn error_for(status: StatusCode, message: Option<String>) -> ToolError {
    let kind = match status {
        StatusCode::NOT_FOUND | StatusCode::GONE => ToolErrorKind::NotFound,
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => ToolErrorKind::NotPermitted,
        StatusCode::BAD_REQUEST
        | StatusCode::UNPROCESSABLE_ENTITY
        | StatusCode::PAYLOAD_TOO_LARGE => ToolErrorKind::InvalidInput,
        StatusCode::CONFLICT | StatusCode::PRECONDITION_FAILED => ToolErrorKind::Conflict,
        StatusCode::TOO_MANY_REQUESTS => ToolErrorKind::RateLimited,
        _ => return ToolError::unavailable(),
    };
    ToolError::new(
        kind,
        message.unwrap_or_else(|| match kind {
            ToolErrorKind::NotFound => "Not found".to_string(),
            ToolErrorKind::NotPermitted => "Not permitted".to_string(),
            _ => "The request was refused".to_string(),
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[actix_web::test]
    async fn statuses_map_to_kinds_an_agent_acts_on() {
        let cases = [
            (
                crate::errors::not_found_msg("Ticket not found"),
                ToolErrorKind::NotFound,
            ),
            (crate::errors::forbidden("No"), ToolErrorKind::NotPermitted),
            (
                crate::errors::bad_request_with_code("Bad", "BAD"),
                ToolErrorKind::InvalidInput,
            ),
            (
                crate::errors::internal("boom"),
                ToolErrorKind::TemporaryFailure,
            ),
        ];
        for (resp, kind) in cases {
            let err = read(resp).await.expect_err("an error status");
            assert_eq!(err.kind, kind);
        }
        let err = read(crate::errors::not_found_msg("Ticket not found"))
            .await
            .unwrap_err();
        assert_eq!(err.message, "Ticket not found");
        // A server failure's text isn't passed on.
        let err = read(crate::errors::internal("db exploded"))
            .await
            .unwrap_err();
        assert!(!err.message.contains("db exploded"));
    }
}
