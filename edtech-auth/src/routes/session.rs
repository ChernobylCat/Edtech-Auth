//! Session management routes

use axum::{
    routing::{get, post, delete},
    Router, Json,
};
use serde::Serialize;
use uuid::Uuid;

use crate::auth::{AuthError, AuthenticatedUser};

#[derive(Serialize)]
pub struct SessionInfo {
    pub session_id: Uuid,
    pub created_at: i64,
    pub last_active: i64,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub is_current: bool,
}

#[derive(Serialize)]
pub struct SessionListResponse {
    pub sessions: Vec<SessionInfo>,
}

/// List all active sessions for current user (multi-session support)
async fn list_sessions(
    user: AuthenticatedUser,
) -> Result<Json<SessionListResponse>, AuthError> {
    // TODO: Implement with SessionStore
    Ok(Json(SessionListResponse {
        sessions: vec![],
    }))
}

/// Revoke current session (logout)
async fn logout(
    user: AuthenticatedUser,
) -> Result<Json<serde_json::Value>, AuthError> {
    // TODO: Implement with SessionStore
    // 1. Revoke current session
    // 2. Clear cookies
    
    Ok(Json(serde_json::json!({
        "success": true,
        "message": "Logged out successfully."
    })))
}

/// Revoke all sessions (logout everywhere)
async fn logout_all(
    user: AuthenticatedUser,
) -> Result<Json<serde_json::Value>, AuthError> {
    // TODO: Implement with SessionStore
    
    Ok(Json(serde_json::json!({
        "success": true,
        "message": "All sessions revoked."
    })))
}

/// Refresh session token (called every 50s by frontend SDK)
async fn refresh(
    user: AuthenticatedUser,
) -> Result<Json<serde_json::Value>, AuthError> {
    // TODO: Generate new short-lived JWT
    // 1. Verify session still valid in Redis
    // 2. Touch session (update last_active)
    // 3. Generate new 60s JWT
    
    Ok(Json(serde_json::json!({
        "token": "new-jwt-token-here"
    })))
}

pub fn router() -> Router {
    Router::new()
        .route("/", get(list_sessions))
        .route("/logout", post(logout))
        .route("/logout-all", post(logout_all))
        .route("/refresh", post(refresh))
}
