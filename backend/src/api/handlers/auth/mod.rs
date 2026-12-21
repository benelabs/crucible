//! Auth Handlers providing Asymmetric JWT Key Rotation and Token Revocation endpoints.

pub mod jwt;
pub mod revocation;

pub use jwt::{JwkKey, JwksResponse, JwtKeyManager, JwtKeyPair};
pub use revocation::{RevokeTokenRequest, RevokedTokenEntry, TokenBlocklistService};

use axum::{
    extract::State,
    middleware,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use std::sync::Arc;
use tracing::instrument;

use crate::api::middleware::auth::{require_admin_auth, AdminAuthState};

#[derive(Clone)]
pub struct AuthState {
    pub key_manager: Arc<JwtKeyManager>,
    pub blocklist: Arc<TokenBlocklistService>,
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/jwks",
    responses((status = 200, description = "JSON Web Key Set for JWT verification", body = JwksResponse)),
    tag = "auth"
)]
#[instrument(skip(state))]
pub async fn get_jwks(State(state): State<AuthState>) -> impl IntoResponse {
    Json(state.key_manager.get_jwks())
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/revoke",
    request_body = RevokeTokenRequest,
    responses((status = 200, description = "JWT Token successfully revoked")),
    tag = "auth"
)]
#[instrument(skip(state))]
pub async fn revoke_token(
    State(state): State<AuthState>,
    Json(payload): Json<RevokeTokenRequest>,
) -> Result<impl IntoResponse, crate::error::AppError> {
    state
        .blocklist
        .revoke_token(payload, &state.key_manager)
        .await?;
    Ok(axum::http::StatusCode::OK)
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/rotate",
    responses((status = 200, description = "JWT Key pair rotated successfully", body = JwtKeyPair)),
    tag = "auth"
)]
#[instrument(skip(state))]
pub async fn rotate_keys(
    State(state): State<AuthState>,
) -> Result<impl IntoResponse, crate::error::AppError> {
    let new_pair = state.key_manager.rotate_keys().await?;
    Ok(Json(new_pair))
}

/// Builds the `/jwks`, `/revoke`, and `/rotate` routes.
///
/// `/jwks` is deliberately public (that's the whole point of JWKS
/// distribution: any relying party verifying a signature needs to reach it
/// without authenticating first). `/revoke` self-authenticates by requiring
/// the caller to present the actual signed token being revoked — so
/// "ownership" here means "possession of a validly-signed token for that
/// `jti`", which is the standard logout model. `/rotate` forcibly rotates
/// the active signing key, which is an administrative action with no
/// equivalent self-authentication story, so it's gated behind the same
/// admin auth used by the rest of the privileged surface.
pub fn routes(state: AuthState, admin_auth_state: Arc<AdminAuthState>) -> Router {
    Router::new()
        .route("/jwks", get(get_jwks))
        .route("/revoke", post(revoke_token))
        .route(
            "/rotate",
            post(rotate_keys).route_layer(middleware::from_fn_with_state(
                admin_auth_state,
                require_admin_auth,
            )),
        )
        .with_state(state)
}
