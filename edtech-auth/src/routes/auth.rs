//! Authentication routes

use axum::{
    routing::{get, post},
    Router, Json,
    extract::Query,
};
use serde::{Deserialize, Serialize};

use crate::auth::AuthError;

#[derive(Deserialize)]
pub struct MagicLinkRequest {
    pub email: String,
}

#[derive(Deserialize)]
pub struct VerifyTokenQuery {
    pub token: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub success: bool,
    pub message: String,
}

/// Request magic link
async fn request_magic_link(
    Json(payload): Json<MagicLinkRequest>,
) -> Result<Json<AuthResponse>, AuthError> {
    // TODO: Implement with MagicLinkService
    // 1. Find or create user by email
    // 2. Generate magic link
    // 3. Send email
    
    Ok(Json(AuthResponse {
        success: true,
        message: "If an account exists, a magic link has been sent.".into(),
    }))
}

/// Verify magic link token
async fn verify_magic_link(
    Query(query): Query<VerifyTokenQuery>,
) -> Result<Json<AuthResponse>, AuthError> {
    // TODO: Implement with MagicLinkService
    // 1. Verify token
    // 2. Create session
    // 3. Set cookies
    
    Ok(Json(AuthResponse {
        success: true,
        message: "Authenticated successfully.".into(),
    }))
}

/// Get current user info
async fn me(
    user: crate::auth::AuthenticatedUser,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "user_id": user.user_id,
        "session_id": user.session_id,
        "org_context": user.org_context.map(|ctx| serde_json::json!({
            "org_id": ctx.org_id,
            "role": ctx.role,
            "permissions": ctx.permissions,
        })),
    }))
}

pub fn router() -> Router {
    Router::new()
        .route("/magic-link", post(request_magic_link))
        .route("/verify", get(verify_magic_link))
        .route("/me", get(me))
}
