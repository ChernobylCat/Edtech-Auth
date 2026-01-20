//! Organization routes

use axum::{
    routing::{get, post},
    Router, Json,
    extract::Path,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::{AuthError, AuthenticatedUser, RequireSchoolAdmin};

#[derive(Serialize)]
pub struct OrgInfo {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub role: String,
}

#[derive(Serialize)]
pub struct OrgListResponse {
    pub organizations: Vec<OrgInfo>,
}

#[derive(Deserialize)]
pub struct SwitchOrgRequest {
    pub org_id: Uuid,
}

/// List organizations user belongs to
async fn list_my_orgs(
    user: AuthenticatedUser,
) -> Result<Json<OrgListResponse>, AuthError> {
    // TODO: Implement with MembershipService
    Ok(Json(OrgListResponse {
        organizations: vec![],
    }))
}

/// Switch active organization
async fn switch_org(
    user: AuthenticatedUser,
    Json(payload): Json<SwitchOrgRequest>,
) -> Result<Json<serde_json::Value>, AuthError> {
    // TODO: Implement org switching
    // 1. Verify user is member of org
    // 2. Update session in Redis
    // 3. Issue new JWT with org_id claim
    
    Ok(Json(serde_json::json!({
        "success": true,
        "org_id": payload.org_id
    })))
}

/// Get organization members (requires SchoolAdmin)
async fn list_members(
    _role: RequireSchoolAdmin,
    user: AuthenticatedUser,
    Path(org_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AuthError> {
    // TODO: Implement with MembershipService
    // 🔒 SECURITY: org_id from JWT, not path (prevent IDOR)
    let _authorized_org_id = user.org_context
        .ok_or(AuthError::Forbidden)?
        .org_id;
    
    Ok(Json(serde_json::json!({
        "members": []
    })))
}

pub fn router() -> Router {
    Router::new()
        .route("/", get(list_my_orgs))
        .route("/switch", post(switch_org))
        .route("/:org_id/members", get(list_members))
}
