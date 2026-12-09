use crate::errors::ApiError;
use jsonwebtoken::{
    decode, encode, errors::ErrorKind, Algorithm, DecodingKey, EncodingKey, Header, Validation,
};
use std::time::{SystemTime, UNIX_EPOCH};
// Removed unused import: use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::{Claims, User};
use crate::repository;
use crate::utils::{parse_uuid, uuid_to_string};

// Lazy static for JWT secret - initialized once
lazy_static::lazy_static! {
    pub static ref JWT_SECRET: String =
        std::env::var("JWT_SECRET").expect("JWT_SECRET environment variable must be set");
}

/// Lifetime of a connection token (SSE + collab WebSocket). Single
/// source of truth: it sets both the JWT `exp` (in `create_connection_token`)
/// and the `expires_in` the mint endpoints report to the client, so the client's
/// refresh-before-expiry cache can never disagree with the real expiry.
///
/// Deliberately short, because these are the only tokens that travel in a URL.
/// `EventSource` and `WebSocket` cannot set headers, so both ride a query
/// parameter, and query strings are logged by default at essentially every
/// reverse proxy, CDN, and load balancer. That makes an ordinary access log a
/// store of replayable credentials, and the collab token is write-capable.
/// These are only ever presented at connection setup (an established stream
/// re-checks its session and account instead, see
/// `connection_still_authorised`), so the useful lifetime is seconds, not an hour: the
/// window only has to cover mint, navigate, connect, and the client re-mints
/// through the authenticated session when its cache goes stale.
///
/// Kept above the 30s `leeway` in `validate_token` by a comfortable margin, and
/// above `CONNECTION_TOKEN_REFRESH_BUFFER_SECS` so the client cache is still
/// worth having. If this ever needs to be raised, prefer making the token
/// single-use (exchanged for a session on connect) over lengthening it.
pub const CONNECTION_TOKEN_TTL_SECS: usize = 120;

/// How far before expiry the client should re-mint. Reported to the client so
/// the two cannot drift; must stay well below [`CONNECTION_TOKEN_TTL_SECS`] or
/// the client's cache never hits and every connect re-mints.
pub const CONNECTION_TOKEN_REFRESH_BUFFER_SECS: usize = 30;

/// How long a session access token (and the cookie that carries it) lasts.
pub const ACCESS_TOKEN_TTL_SECS: usize = 15 * 60;

/// Scope of a file token: read-only access to one file on the `/api/files`
/// serve routes (the path in its `file_path` claim), for a media element that
/// loads a file straight from the server and can't send a header (the app's
/// `<video>`). Refused everywhere else.
pub const FILES_SCOPE: &str = "files";

/// Lifetime of a file token. Longer than [`CONNECTION_TOKEN_TTL_SECS`] on
/// purpose: a stream presents its token once, at connect, but a media element
/// presents the file token on every range request for as long as it plays,
/// buffers or seeks, so a two-minute token would cut a video off mid-play.
///
/// Capped at the session access token's lifetime, which already authorises the
/// same bytes. The token is narrower than that session: GET and HEAD on the
/// one file it was minted for, bound to one workspace, and checked against its
/// session on every request, so signing out ends it at once.
pub const FILE_TOKEN_TTL_SECS: usize = ACCESS_TOKEN_TTL_SECS;

/// How far before expiry the client re-mints a file token. Large, so a video
/// starts with most of a token's life ahead of it rather than its last minute.
pub const FILE_TOKEN_REFRESH_BUFFER_SECS: usize = 10 * 60;

/// Response header telling the client how many seconds its access token has
/// left, so it can refresh before expiry rather than after a 401. Set on every
/// response to a request authenticated with a session token, and on a refresh.
pub const ACCESS_EXPIRES_IN_HEADER: &str = "x-access-expires-in";

/// JWT token creation and validation utilities
pub struct JwtUtils;

impl JwtUtils {
    /// Create a JWT token for a user with full scope (15 min expiry).
    /// Mints a session token. The only role carried is the
    /// platform role (read straight off `user.platform_role`); the
    /// per-workspace role is resolved per-request from
    /// `workspace_members`, so the token stays workspace-independent.
    pub fn create_token(user: &User, session_id: &uuid::Uuid) -> Result<String, JwtError> {
        // Belt-and-suspenders: refuse to mint a token for a
        // soft-deleted user even if a caller is holding a stale
        // User reference. login_timing already filters these at
        // verify; OAuth callbacks and other token-issuing paths
        // route through here so the guard covers all surfaces.
        if user.deleted_at.is_some() {
            return Err(JwtError::UserNotFound);
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| JwtError::SystemTime)?
            .as_secs() as usize;

        let claims = Claims {
            sub: uuid_to_string(&user.uuid),
            name: user.name.clone(),
            email: String::new(),
            platform_role: user.platform_role.clone(),
            scope: "full".to_string(),
            sid: Some(session_id.to_string()),
            workspace_uuid: None,
            exp: now + ACCESS_TOKEN_TTL_SECS,
            iat: now,
            file_path: None,
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(JWT_SECRET.as_bytes()),
        )
        .map_err(JwtError::EncodingError)
    }

    /// Mint a short-lived (`ttl_secs`) "connection token"
    /// for a URL-only
    /// channel that can't send an `Authorization` header (EventSource SSE,
    /// WebSocket collab), so the token rides in the query string instead.
    /// `workspace_uuid` binds the selected workspace (Model C) so the channel
    /// authorizes against it without the selection header; `None` for
    /// Host-derived / self-hosted callers. `scope` distinguishes what a channel
    /// accepts (read-only `sse` vs write-capable `collab`); the per-channel
    /// handler enforces the scope it requires.
    ///
    /// `sid` is the session that asked for it, when there is one (an API token
    /// has none): the token then works only while that session does, and the
    /// stream it opens re-checks the session as it runs.
    fn create_connection_token(
        user_id: &str,
        platform_role: &str,
        workspace_uuid: Option<uuid::Uuid>,
        sid: Option<&str>,
        scope: &str,
        name: &str,
        ttl_secs: usize,
    ) -> Result<String, JwtError> {
        Self::sign(&Self::connection_claims(
            user_id,
            platform_role,
            workspace_uuid,
            sid,
            scope,
            name,
            ttl_secs,
        )?)
    }

    /// The claims of a connection token (see [`Self::create_connection_token`]).
    fn connection_claims(
        user_id: &str,
        platform_role: &str,
        workspace_uuid: Option<uuid::Uuid>,
        sid: Option<&str>,
        scope: &str,
        name: &str,
        ttl_secs: usize,
    ) -> Result<Claims, JwtError> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| JwtError::SystemTime)?
            .as_secs() as usize;

        Ok(Claims {
            sub: user_id.to_string(),
            name: name.to_string(),
            email: String::new(),
            platform_role: platform_role.to_string(),
            scope: scope.to_string(),
            sid: sid.map(str::to_string),
            workspace_uuid,
            exp: now + ttl_secs,
            iat: now,
            file_path: None,
        })
    }

    fn sign(claims: &Claims) -> Result<String, JwtError> {
        encode(
            &Header::default(),
            claims,
            &EncodingKey::from_secret(JWT_SECRET.as_bytes()),
        )
        .map_err(JwtError::EncodingError)
    }

    /// Read-only connection token for Server-Sent Events.
    pub fn create_sse_token(
        user_id: &str,
        platform_role: &str,
        workspace_uuid: Option<uuid::Uuid>,
        sid: Option<&str>,
    ) -> Result<String, JwtError> {
        Self::create_connection_token(
            user_id,
            platform_role,
            workspace_uuid,
            sid,
            "sse",
            "SSE_TOKEN",
            CONNECTION_TOKEN_TTL_SECS,
        )
    }

    /// Write-capable connection token for the collaborative-editing WebSocket.
    /// Authorization is still per-document (workspace membership + visibility,
    /// enforced in the WS handler); this token only attests who + which workspace.
    pub fn create_collab_token(
        user_id: &str,
        platform_role: &str,
        workspace_uuid: Option<uuid::Uuid>,
        sid: Option<&str>,
    ) -> Result<String, JwtError> {
        Self::create_connection_token(
            user_id,
            platform_role,
            workspace_uuid,
            sid,
            "collab",
            "COLLAB_TOKEN",
            CONNECTION_TOKEN_TTL_SECS,
        )
    }

    /// Read-only file token for a media element that loads a file straight
    /// from the server (see [`FILES_SCOPE`]). It opens one file: `file_path`,
    /// the `/api/files` path the element loads, and only in the workspace it
    /// names (the file routes take the workspace from the file).
    pub fn create_file_token(
        user_id: &str,
        platform_role: &str,
        workspace_uuid: uuid::Uuid,
        sid: Option<&str>,
        file_path: &str,
    ) -> Result<String, JwtError> {
        let mut claims = Self::connection_claims(
            user_id,
            platform_role,
            Some(workspace_uuid),
            sid,
            FILES_SCOPE,
            "FILE_TOKEN",
            FILE_TOKEN_TTL_SECS,
        )?;
        claims.file_path = Some(file_path.to_string());
        Self::sign(&claims)
    }

    /// Create a customer-portal session access token (15 minutes).
    ///
    /// Scope `portal` (refused on the agent surface) and the workspace UUID
    /// bound into the token so the portal gate can confirm the session belongs
    /// to the origin's workspace and reject a token replayed onto a different
    /// tenant's portal. Mirrors [`create_token`] otherwise.
    pub fn create_portal_token(
        user: &User,
        workspace_uuid: uuid::Uuid,
        session_id: &uuid::Uuid,
    ) -> Result<String, JwtError> {
        if user.deleted_at.is_some() {
            return Err(JwtError::UserNotFound);
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| JwtError::SystemTime)?
            .as_secs() as usize;

        let claims = Claims {
            sub: uuid_to_string(&user.uuid),
            name: user.name.clone(),
            email: String::new(),
            platform_role: user.platform_role.clone(),
            scope: crate::middleware::cookie_auth::PORTAL_SCOPE.to_string(),
            sid: Some(session_id.to_string()),
            workspace_uuid: Some(workspace_uuid),
            exp: now + ACCESS_TOKEN_TTL_SECS,
            iat: now,
            file_path: None,
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(JWT_SECRET.as_bytes()),
        )
        .map_err(JwtError::EncodingError)
    }

    /// Validate a JWT token and return claims
    pub fn validate_token(token: &str) -> Result<Claims, JwtError> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.validate_exp = true; // Ensure token hasn't expired
        validation.validate_nbf = true; // Ensure token is not used before valid time
        validation.leeway = 30; // Allow 30 seconds of clock skew

        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(JWT_SECRET.as_bytes()),
            &validation,
        )?;

        Ok(token_data.claims)
    }

    /// The claims of a signed session token, expired or not. Only for logout:
    /// a tab left open past its 15-minute access token still ends its own
    /// session. Connection and MFA-pending tokens don't qualify.
    pub fn session_claims_ignoring_expiry(token: &str) -> Option<Claims> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.validate_exp = false;

        decode::<Claims>(
            token,
            &DecodingKey::from_secret(JWT_SECRET.as_bytes()),
            &validation,
        )
        .ok()
        .map(|data| data.claims)
        .filter(|claims| claims.scope == "full")
    }

    /// Validate token and ensure user exists in database
    pub async fn validate_token_with_user_check(
        token: &str,
        conn: &mut DbConnection,
    ) -> Result<(Claims, User), JwtError> {
        let claims = Self::validate_token(token)?;

        // Parse UUID from claims
        let user_uuid = parse_uuid(&claims.sub).map_err(|_| JwtError::InvalidUserUuid)?;

        // Get user from database to ensure they still exist and are
        // active. Soft-deleted users keep their row (audit / history)
        // but are not allowed to act with cached tokens. Existing
        // sessions stop working immediately on soft-delete, which is
        // the property the admin "delete user" flow promises.
        // `find_active_by_uuid` returns NotFound for both
        // "row missing" and "row soft-deleted" — same outcome here.
        let user = repository::users::find_active_by_uuid(&user_uuid, conn)
            .map_err(|_| JwtError::UserNotFound)?;

        // Verify the platform role hasn't changed since the token was
        // issued: a demotion out of platform_admin (or audit_reviewer)
        // invalidates the token immediately instead of waiting for the
        // 15-minute expiry. Per-workspace role changes don't need a
        // token-level guard because AuthContext re-reads
        // workspace_members on every request, so a workspace demotion
        // takes effect on the next call regardless of the token.
        if claims.platform_role != user.platform_role {
            return Err(JwtError::RoleMismatch {
                token_role: claims.platform_role,
                current_role: user.platform_role.clone(),
            });
        }

        // A connection token (sse / collab stream, file token) minted by an
        // API token has no session to check; one minted by a session is checked
        // like any other token, so it stops working once that session ends.
        let is_connection_token = matches!(claims.scope.as_str(), "sse" | "collab" | FILES_SCOPE);

        if !is_connection_token || claims.sid.is_some() {
            let sid_str = claims.sid.as_deref().ok_or(JwtError::SessionRevoked)?;
            let bound = check_session(conn, sid_str, user_uuid)?;
            // A session bound to a workspace (opened by its vouch or a proof
            // in it) carries only that workspace's portal: never the agent
            // app, never the account's own settings (design 3.6).
            if bound.is_some()
                && !is_connection_token
                && claims.scope != crate::middleware::cookie_auth::PORTAL_SCOPE
            {
                tracing::warn!(user_uuid = %user_uuid, "a workspace-bound session was offered outside its portal");
                return Err(JwtError::SessionRevoked);
            }
        } else {
            tracing::debug!(
                scope = %claims.scope,
                "Validating a connection token with no session for user {}",
                user_uuid
            );
        }

        Ok((claims, user))
    }

    /// Whether an open stream's credentials still hold: the account is active
    /// and, for a stream opened from a session, that session is live. Long-lived
    /// streams (SSE, the collab socket) call it as they run, so signing out,
    /// signing out everywhere, a password reset or deleting the account ends
    /// them rather than waiting for the connection to drop.
    pub fn connection_still_authorised(
        conn: &mut DbConnection,
        user_uuid: uuid::Uuid,
        sid: Option<&str>,
    ) -> bool {
        if repository::users::find_active_by_uuid(&user_uuid, conn).is_err() {
            return false;
        }
        sid.is_none_or(|sid| check_session(conn, sid, user_uuid).is_ok())
    }

    /// Authenticate request using token string (for cookie-based auth)
    pub async fn authenticate_with_token(
        token: &str,
        conn: &mut DbConnection,
    ) -> Result<(Claims, User), ApiError> {
        Ok(Self::validate_token_with_user_check(token, conn).await?)
    }

    /// Generate a cryptographically secure refresh token (32 bytes = 64 hex chars)
    pub fn generate_refresh_token() -> String {
        use rand::RngExt;
        let token_bytes: [u8; 32] = rand::rng().random();
        hex::encode(token_bytes)
    }

    /// Hash a refresh token using SHA-256 for storage
    pub fn hash_refresh_token(token: &str) -> String {
        use ring::digest;
        let hash = digest::digest(&digest::SHA256, token.as_bytes());
        hex::encode(hash.as_ref())
    }
}

/// Custom error types for JWT operations
#[derive(Debug)]
pub enum JwtError {
    EncodingError(jsonwebtoken::errors::Error),
    SystemTime,
    InvalidUserUuid,
    UserNotFound,
    RoleMismatch {
        token_role: String,
        current_role: String,
    },
    MissingToken,
    InsufficientPermissions {
        required: String,
        actual: String,
    },
    InsufficientScope {
        required: String,
        actual: String,
    },
    SessionRevoked,
}

impl std::fmt::Display for JwtError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EncodingError(e) => write!(f, "JWT encoding error: {e}"),
            Self::SystemTime => write!(f, "System time error"),
            Self::InvalidUserUuid => write!(f, "Invalid user UUID in token"),
            Self::UserNotFound => write!(f, "User not found or inactive"),
            Self::RoleMismatch {
                token_role,
                current_role,
            } => {
                write!(
                    f,
                    "Role mismatch - token has '{token_role}', current role is '{current_role}'"
                )
            }
            Self::MissingToken => write!(f, "Missing authentication token"),
            Self::InsufficientPermissions { required, actual } => {
                write!(
                    f,
                    "Insufficient permissions - required: {required}, actual: {actual}"
                )
            }
            Self::InsufficientScope { required, actual } => {
                write!(
                    f,
                    "Insufficient token scope - required: {required}, actual: {actual}"
                )
            }
            Self::SessionRevoked => write!(f, "Session has been revoked"),
        }
    }
}

impl std::error::Error for JwtError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::EncodingError(e) => Some(e),
            _ => None,
        }
    }
}

impl From<jsonwebtoken::errors::Error> for JwtError {
    fn from(err: jsonwebtoken::errors::Error) -> Self {
        Self::EncodingError(err)
    }
}

/// Map a token failure onto the API error envelope: 401 for anything
/// about the credential itself, 403 for a valid credential that lacks the
/// privilege or scope, 500 for a clock fault.
impl From<JwtError> for ApiError {
    fn from(error: JwtError) -> Self {
        match error {
            JwtError::EncodingError(ref jwt_err) => {
                let message = match jwt_err.kind() {
                    ErrorKind::ExpiredSignature => "Token has expired",
                    ErrorKind::InvalidToken => "Invalid token format",
                    _ => "Invalid token",
                };
                ApiError::Unauthorized(message.into())
            }
            JwtError::InvalidUserUuid | JwtError::UserNotFound => {
                ApiError::Unauthorized("Invalid user credentials".into())
            }
            JwtError::RoleMismatch { .. } => {
                ApiError::Unauthorized("Token role mismatch - please log in again".into())
            }
            JwtError::MissingToken => {
                ApiError::Unauthorized("Missing authentication token".into())
            }
            JwtError::InsufficientPermissions { required, actual } => ApiError::Forbidden(
                format!("Insufficient permissions - required: {required}, actual: {actual}"),
            ),
            JwtError::InsufficientScope { required, actual } => ApiError::Forbidden(format!(
                "This action requires a full session - please log in again (required: {required}, actual: {actual})"
            )),
            JwtError::SessionRevoked => {
                ApiError::Unauthorized("Session has been revoked - please log in again".into())
            }
            JwtError::SystemTime => ApiError::Internal("Server time error".into()),
        }
    }
}

/// Helper functions for common JWT operations
pub mod helpers {
    use super::*;
    use crate::errors::ApiError;

    /// Struct containing login tokens for cookie setting
    pub struct LoginTokens {
        pub access_token: String,
        pub refresh_token: String,
        pub csrf_token: String,
        /// When the session (and so its refresh token) expires. The refresh
        /// and CSRF cookies live exactly until then.
        pub expires_at: chrono::NaiveDateTime,
    }

    /// Generate access token, refresh token (stored in DB), and CSRF token.
    fn create_tokens(
        user: &User,
        session_id: &uuid::Uuid,
        family_id: &uuid::Uuid,
        conn: &mut DbConnection,
    ) -> Result<LoginTokens, ApiError> {
        let access_token = JwtUtils::create_token(user, session_id)
            .map_err(|_| ApiError::Internal("Error generating token".into()))?;

        let refresh_token = JwtUtils::generate_refresh_token();
        let refresh_token_hash = JwtUtils::hash_refresh_token(&refresh_token);

        // A new session: the idle window, clamped to the session's ceiling.
        let refresh_expires =
            crate::utils::session_policy::next_expiry(chrono::Utc::now().naive_utc());
        crate::repository::refresh_tokens::create_refresh_token(
            conn,
            crate::models::NewRefreshToken {
                token_hash: refresh_token_hash,
                user_uuid: user.uuid,
                expires_at: refresh_expires,
                session_id: Some(*session_id),
                family_id: *family_id,
                audience: crate::models::REFRESH_AUDIENCE_AGENT.to_string(),
            },
        )
        .map_err(|e| {
            tracing::error!("Failed to store refresh token: {}", e);
            ApiError::Internal("Failed to create refresh token".into())
        })?;

        let csrf_token = crate::utils::csrf::generate_csrf_token();

        Ok(LoginTokens {
            access_token,
            refresh_token,
            csrf_token,
            expires_at: refresh_expires,
        })
    }

    /// Customer-portal equivalent of [`create_tokens`]: a portal-scope access
    /// token (workspace-bound) plus the same refresh + CSRF machinery. The
    /// refresh row and CSRF token are issued identically to an agent session;
    /// only the access token's scope and workspace binding differ.
    pub fn create_portal_tokens(
        user: &User,
        workspace_uuid: uuid::Uuid,
        session_id: &uuid::Uuid,
        family_id: &uuid::Uuid,
        conn: &mut DbConnection,
    ) -> Result<LoginTokens, ApiError> {
        let access_token = JwtUtils::create_portal_token(user, workspace_uuid, session_id)
            .map_err(|_| ApiError::Internal("Error generating token".into()))?;

        let refresh_token = JwtUtils::generate_refresh_token();
        let refresh_token_hash = JwtUtils::hash_refresh_token(&refresh_token);
        // A new session: the idle window, clamped to the session's ceiling.
        let refresh_expires =
            crate::utils::session_policy::next_expiry(chrono::Utc::now().naive_utc());
        crate::repository::refresh_tokens::create_refresh_token(
            conn,
            crate::models::NewRefreshToken {
                token_hash: refresh_token_hash,
                user_uuid: user.uuid,
                expires_at: refresh_expires,
                session_id: Some(*session_id),
                family_id: *family_id,
                audience: crate::models::REFRESH_AUDIENCE_PORTAL.to_string(),
            },
        )
        .map_err(|e| {
            tracing::error!("Failed to store portal refresh token: {}", e);
            ApiError::Internal("Failed to create refresh token".into())
        })?;

        let csrf_token = crate::utils::csrf::generate_csrf_token();

        Ok(LoginTokens {
            access_token,
            refresh_token,
            csrf_token,
            expires_at: refresh_expires,
        })
    }

    /// Create a successful login response with tokens (caller sets cookies)
    pub fn create_login_response(
        user: User,
        session_id: &uuid::Uuid,
        family_id: &uuid::Uuid,
        conn: &mut DbConnection,
    ) -> Result<(crate::models::LoginResponse, LoginTokens), ApiError> {
        let tokens = create_tokens(&user, session_id, family_id, conn)?;

        let response = crate::models::LoginResponse {
            success: true,
            mfa_required: Some(false),
            mfa_setup_required: Some(false),
            passkey_mfa_required: None,
            user_uuid: Some(user.uuid.to_string()),
            csrf_token: Some(tokens.csrf_token.clone()),
            // Build the full UserResponse (the `/auth/me` shape) rather
            // than `user.into()`, whose `From<User>` can't read
            // `user_preferences` and so leaves `theme: None`. Carrying the
            // saved theme in the login response lets the client apply it
            // immediately on sign-in instead of only after the first
            // `/auth/me` (i.e. a page refresh).
            user: Some(crate::repository::user_helpers::get_self_with_primary_email(user, conn)),
            message: Some("Login successful".to_string()),
            mfa_backup_code_used: None,
            requires_backup_code_regeneration: None,
            backup_codes: None,
            access_token: None,
            refresh_token: None,
        };

        Ok((response, tokens))
    }

    /// Create a response indicating TOTP MFA is required
    pub fn create_mfa_required_response(user_uuid: uuid::Uuid) -> crate::models::LoginResponse {
        crate::models::LoginResponse {
            success: false,
            mfa_required: Some(true),
            mfa_setup_required: Some(false),
            passkey_mfa_required: None,
            user_uuid: Some(user_uuid.to_string()),
            csrf_token: None,
            user: None,
            message: Some("Multi-factor authentication required".to_string()),
            mfa_backup_code_used: None,
            requires_backup_code_regeneration: None,
            backup_codes: None,
            access_token: None,
            refresh_token: None,
        }
    }

    /// Create a response indicating MFA setup is required
    pub fn create_mfa_setup_required_response(
        user_uuid: uuid::Uuid,
    ) -> crate::models::LoginResponse {
        crate::models::LoginResponse {
            success: false,
            mfa_required: Some(false),
            mfa_setup_required: Some(true),
            passkey_mfa_required: None,
            user_uuid: Some(user_uuid.to_string()),
            csrf_token: None,
            user: None,
            message: Some(
                "Multi-factor authentication setup required for your account type".to_string(),
            ),
            mfa_backup_code_used: None,
            requires_backup_code_regeneration: None,
            backup_codes: None,
            access_token: None,
            refresh_token: None,
        }
    }

    /// Create a response indicating passkey verification is required after password login
    pub fn create_passkey_mfa_required_response(
        user_uuid: uuid::Uuid,
    ) -> crate::models::LoginResponse {
        crate::models::LoginResponse {
            success: false,
            mfa_required: None,
            mfa_setup_required: None,
            passkey_mfa_required: Some(true),
            user_uuid: Some(user_uuid.to_string()),
            csrf_token: None,
            user: None,
            message: Some("Passkey verification required".to_string()),
            mfa_backup_code_used: None,
            requires_backup_code_regeneration: None,
            backup_codes: None,
            access_token: None,
            refresh_token: None,
        }
    }

    /// Create a successful MFA login response with tokens (caller sets cookies)
    pub fn create_mfa_login_response(
        user: User,
        backup_code_used: bool,
        requires_regeneration: bool,
        session_id: &uuid::Uuid,
        family_id: &uuid::Uuid,
        conn: &mut DbConnection,
    ) -> Result<(crate::models::LoginResponse, LoginTokens), ApiError> {
        let tokens = create_tokens(&user, session_id, family_id, conn)?;

        let message = if backup_code_used && requires_regeneration {
            "Login successful using backup code. You have 2 or fewer backup codes remaining - please regenerate them soon."
        } else if backup_code_used {
            "Login successful using backup code"
        } else {
            "Login successful"
        };

        let response = crate::models::LoginResponse {
            success: true,
            mfa_required: Some(false),
            mfa_setup_required: Some(false),
            passkey_mfa_required: None,
            user_uuid: Some(user.uuid.to_string()),
            csrf_token: Some(tokens.csrf_token.clone()),
            // Carry the saved theme (see create_login_response).
            user: Some(crate::repository::user_helpers::get_self_with_primary_email(user, conn)),
            message: Some(message.to_string()),
            mfa_backup_code_used: Some(backup_code_used),
            requires_backup_code_regeneration: Some(requires_regeneration),
            backup_codes: None,
            access_token: None,
            refresh_token: None,
        };

        Ok((response, tokens))
    }
}

/// The session `sid_str` belongs to `user_uuid`, hasn't been revoked, and is
/// inside both its idle expiry and its absolute lifetime.
/// Returns the workspace the session is bound to, if any.
fn check_session(
    conn: &mut DbConnection,
    sid_str: &str,
    user_uuid: uuid::Uuid,
) -> Result<Option<i32>, JwtError> {
    let session_uuid = uuid::Uuid::parse_str(sid_str).map_err(|_| JwtError::SessionRevoked)?;
    match crate::repository::active_sessions::get_session_by_session_id(conn, &session_uuid) {
        Ok(session) => {
            if session.user_uuid != user_uuid {
                tracing::warn!(
                    "Session UUID mismatch: session belongs to {}, token claims {}",
                    session.user_uuid,
                    user_uuid
                );
                return Err(JwtError::SessionRevoked);
            }
            let now = chrono::Utc::now().naive_utc();
            if session.expires_at < now {
                tracing::debug!("Session expired for sid {}", sid_str);
                return Err(JwtError::SessionRevoked);
            }
            // The absolute ceiling, checked here as well as on
            // refresh: an access token minted just before the deadline
            // would otherwise keep working for the rest of its 15
            // minutes. The row is already loaded, so this is free.
            if crate::utils::session_policy::absolute_deadline(session.created_at) <= now {
                tracing::debug!("Session past its absolute lifetime for sid {}", sid_str);
                return Err(JwtError::SessionRevoked);
            }
            Ok(session.workspace_id)
        }
        Err(_) => {
            tracing::debug!("Session not found or revoked for sid: {}", sid_str);
            Err(JwtError::SessionRevoked)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_refresh_token_deterministic() {
        let token = "test-token-value";
        let hash1 = JwtUtils::hash_refresh_token(token);
        let hash2 = JwtUtils::hash_refresh_token(token);
        assert_eq!(hash1, hash2);
    }

    #[test]
    fn hash_refresh_token_differs() {
        let hash1 = JwtUtils::hash_refresh_token("token-a");
        let hash2 = JwtUtils::hash_refresh_token("token-b");
        assert_ne!(hash1, hash2);
    }

    #[test]
    fn generate_refresh_token_length() {
        let token = JwtUtils::generate_refresh_token();
        assert_eq!(token.len(), 64);
    }

    #[test]
    fn generate_refresh_token_unique() {
        let t1 = JwtUtils::generate_refresh_token();
        let t2 = JwtUtils::generate_refresh_token();
        assert_ne!(t1, t2);
    }

    #[test]
    fn create_token_and_validate_roundtrip() {
        unsafe {
            std::env::set_var("JWT_SECRET", "test-secret-key-for-testing-only");
        }

        // Force lazy_static initialization by accessing JWT_SECRET
        let _ = &*JWT_SECRET;

        let user = crate::models::User {
            uuid: uuid::Uuid::new_v4(),
            name: "Test User".to_string(),
            username: None,
            pronouns: None,
            avatar_url: None,
            banner_url: None,
            avatar_thumb: None,
            microsoft_uuid: None,
            mfa_secret: None,
            mfa_secret_kek_id: None,
            mfa_enabled: false,
            platform_role: "user".to_string(),
            created_at: chrono::Utc::now().naive_utc(),
            updated_at: chrono::Utc::now().naive_utc(),
            password_changed_at: None,
            feature_flag_overrides: serde_json::json!({}),
            deleted_at: None,
            home_workspace_id: None,
            claimed_at: None,
            claim_reason: None,
            absorbed_into: None,
            is_shared: false,
            erased_at: None,
        };

        let sid = uuid::Uuid::new_v4();
        let token = JwtUtils::create_token(&user, &sid).expect("Failed to create token");
        let claims = JwtUtils::validate_token(&token).expect("Failed to validate token");

        assert_eq!(claims.sub, user.uuid.to_string());
        assert_eq!(claims.name, "Test User");
        assert_eq!(claims.scope, "full");
        assert_eq!(claims.sid, Some(sid.to_string()));
    }

    #[test]
    fn create_token_refuses_soft_deleted_user() {
        unsafe {
            std::env::set_var("JWT_SECRET", "test-secret-key-for-testing-only");
        }
        let _ = &*JWT_SECRET;

        // Same fixture as the round-trip test, but with deleted_at
        // stamped. create_token's defence-in-depth guard should
        // refuse to mint a fresh token for the soft-deleted row
        // even though every other field is valid.
        let user = crate::models::User {
            uuid: uuid::Uuid::new_v4(),
            name: "Soft Deleted".to_string(),
            username: None,
            pronouns: None,
            avatar_url: None,
            banner_url: None,
            avatar_thumb: None,
            microsoft_uuid: None,
            mfa_secret: None,
            mfa_secret_kek_id: None,
            mfa_enabled: false,
            platform_role: "user".to_string(),
            created_at: chrono::Utc::now().naive_utc(),
            updated_at: chrono::Utc::now().naive_utc(),
            password_changed_at: None,
            feature_flag_overrides: serde_json::json!({}),
            deleted_at: Some(chrono::Utc::now().naive_utc()),
            home_workspace_id: None,
            claimed_at: None,
            claim_reason: None,
            absorbed_into: None,
            is_shared: false,
            erased_at: None,
        };

        let sid = uuid::Uuid::new_v4();
        match JwtUtils::create_token(&user, &sid) {
            Err(JwtError::UserNotFound) => {}
            other => panic!("expected UserNotFound for soft-deleted user, got {other:?}"),
        }
    }

    /// The URL-borne connection tokens must stay short-lived.
    ///
    /// These are the only credentials Nosdesk puts in a query string (EventSource
    /// and WebSocket cannot set headers), and query strings land in proxy, CDN,
    /// and load-balancer access logs by default. The collab variant is
    /// write-capable, so the TTL is the whole exposure window for a token
    /// recovered from a log. Guard rather than a comment, because "just bump the
    /// TTL" is the natural fix for an unrelated reconnect bug.
    #[test]
    fn connection_token_ttl_stays_short_and_above_its_buffer() {
        assert!(
            CONNECTION_TOKEN_TTL_SECS <= 300,
            "connection tokens travel in the URL; a {CONNECTION_TOKEN_TTL_SECS}s TTL is too long \
             a replay window. Make the token single-use instead of lengthening it."
        );
        // Below the 30s validation leeway the token could expire before it is
        // usable; below the client buffer the cache never hits.
        assert!(
            CONNECTION_TOKEN_TTL_SECS > CONNECTION_TOKEN_REFRESH_BUFFER_SECS * 2,
            "TTL must leave useful room above the refresh buffer, else every connect re-mints"
        );
    }

    /// A file token is presented on every range request while a video plays,
    /// so it outlives a connection token, but never the session access token
    /// that already authorises the same bytes.
    #[test]
    fn file_token_ttl_stays_within_a_session_token() {
        const {
            assert!(
                FILE_TOKEN_TTL_SECS <= ACCESS_TOKEN_TTL_SECS,
                "file tokens travel in the URL; keep them within the session token's life"
            );
            assert!(
                FILE_TOKEN_TTL_SECS > FILE_TOKEN_REFRESH_BUFFER_SECS,
                "TTL must leave room above the refresh buffer, else every video re-mints"
            );
        }
    }

    #[test]
    fn file_token_is_workspace_and_path_bound_with_files_scope() {
        unsafe {
            std::env::set_var("JWT_SECRET", "test-secret-key-for-testing-only");
        }
        let _ = &*JWT_SECRET;

        let ws = uuid::Uuid::new_v4();
        let user = uuid::Uuid::new_v4().to_string();
        let path = "/api/files/tickets/5/clip café.mov";
        let token =
            JwtUtils::create_file_token(&user, "user", ws, None, path).expect("mint file token");
        let claims = JwtUtils::validate_token(&token).expect("validate");
        assert_eq!(claims.scope, FILES_SCOPE);
        assert_eq!(claims.workspace_uuid, Some(ws));
        assert_eq!(claims.file_path.as_deref(), Some(path));
        assert_eq!(claims.exp - claims.iat, FILE_TOKEN_TTL_SECS);

        // Only a file token names a file.
        for token in [
            JwtUtils::create_sse_token(&user, "user", Some(ws), None).expect("sse"),
            JwtUtils::create_collab_token(&user, "user", Some(ws), None).expect("collab"),
        ] {
            let claims = JwtUtils::validate_token(&token).expect("validate");
            assert_eq!(claims.file_path, None);
        }
    }

    /// Tokens minted before the `file_path` claim existed (every session, sse
    /// and collab token in the wild at deploy) still validate, and a token that
    /// names no file doesn't grow the claim.
    #[test]
    fn a_token_without_the_file_path_claim_still_validates() {
        unsafe {
            std::env::set_var("JWT_SECRET", "test-secret-key-for-testing-only");
        }
        let _ = &*JWT_SECRET;

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_secs() as usize;
        let legacy = serde_json::json!({
            "sub": uuid::Uuid::new_v4().to_string(),
            "name": "Legacy",
            "email": "",
            "platform_role": "user",
            "scope": "full",
            "sid": uuid::Uuid::new_v4().to_string(),
            "exp": now + 600,
            "iat": now,
        });
        let claims: Claims = serde_json::from_value(legacy.clone()).expect("deserialize");
        assert_eq!(claims.file_path, None);
        let token = encode(
            &Header::default(),
            &legacy,
            &EncodingKey::from_secret(JWT_SECRET.as_bytes()),
        )
        .expect("encode");
        let claims = JwtUtils::validate_token(&token).expect("a legacy token validates");
        assert_eq!(claims.file_path, None);

        let json = serde_json::to_value(&claims).expect("serialize");
        assert!(json.get("file_path").is_none(), "{json}");
    }

    #[test]
    fn connection_token_expiry_matches_the_advertised_ttl() {
        unsafe {
            std::env::set_var("JWT_SECRET", "test-secret-key-for-testing-only");
        }
        let _ = &*JWT_SECRET;

        let token =
            JwtUtils::create_collab_token(&uuid::Uuid::new_v4().to_string(), "member", None, None)
                .expect("mint collab token");
        let claims = JwtUtils::validate_token(&token).expect("validate");
        assert_eq!(
            claims.exp - claims.iat,
            CONNECTION_TOKEN_TTL_SECS,
            "the JWT exp must match the expires_in the mint endpoints report, or the client's \
             refresh cache drifts from the real expiry"
        );
    }

    /// A crypto backend is compiled in.
    ///
    /// From jsonwebtoken 10 the crate dispatches through a backend trait, and
    /// its default feature set (`use_pem`) contains no provider. Dropping the
    /// `aws_lc_rs` feature in Cargo.toml therefore still COMPILES, and then
    /// fails every sign and verify at runtime: sessions, licence checks,
    /// platform provisioning, push. Without this guard that shows up as a dozen
    /// unrelated-looking failures across four modules, which is how it reached
    /// us in the first place (Dependabot's 9 -> 11 bump, PR #203).
    ///
    /// HS256 alone is a sufficient probe: with no provider registered, every
    /// algorithm family fails identically. The per-family coverage lives with
    /// each consumer (licence EdDSA, APNs ECDSA, FCM RSA).
    #[test]
    fn a_jwt_crypto_backend_is_configured() {
        unsafe {
            std::env::set_var("JWT_SECRET", "test-secret-key-for-testing-only");
        }
        let _ = &*JWT_SECRET;

        let token =
            JwtUtils::create_sse_token(&uuid::Uuid::new_v4().to_string(), "member", None, None)
                .expect(
                    "signing failed: jsonwebtoken has no crypto backend. Restore \
                 `features = [\"aws_lc_rs\"]` on the jsonwebtoken dependency in Cargo.toml.",
                );
        JwtUtils::validate_token(&token).expect(
            "verification failed: jsonwebtoken has no crypto backend. Restore \
             `features = [\"aws_lc_rs\"]` on the jsonwebtoken dependency in Cargo.toml.",
        );
    }

    #[test]
    fn create_sse_token_has_sse_scope() {
        unsafe {
            std::env::set_var("JWT_SECRET", "test-secret-key-for-testing-only");
        }
        let _ = &*JWT_SECRET;

        let user_id = uuid::Uuid::new_v4().to_string();
        let ws = uuid::Uuid::new_v4();
        let token = JwtUtils::create_sse_token(&user_id, "platform_admin", Some(ws), None)
            .expect("Failed to create SSE token");
        let claims = JwtUtils::validate_token(&token).expect("Failed to validate SSE token");
        assert_eq!(claims.scope, "sse");
        assert_eq!(claims.sub, user_id);
        assert_eq!(
            claims.workspace_uuid,
            Some(ws),
            "SSE token carries the workspace"
        );
    }

    #[test]
    fn mfa_required_response() {
        let uuid = uuid::Uuid::new_v4();
        let resp = helpers::create_mfa_required_response(uuid);
        assert!(!resp.success);
        assert_eq!(resp.mfa_required, Some(true));
        assert_eq!(resp.mfa_setup_required, Some(false));
        assert_eq!(resp.user_uuid, Some(uuid.to_string()));
    }

    #[test]
    fn mfa_setup_required_response() {
        let uuid = uuid::Uuid::new_v4();
        let resp = helpers::create_mfa_setup_required_response(uuid);
        assert!(!resp.success);
        assert_eq!(resp.mfa_required, Some(false));
        assert_eq!(resp.mfa_setup_required, Some(true));
        assert_eq!(resp.user_uuid, Some(uuid.to_string()));
    }
}
