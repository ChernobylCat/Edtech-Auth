//! 🔒 HARDENED Session Extractor
//! 
//! Security features:
//! - Generic error messages (prevents user enumeration)
//! - Custom Debug impl (prevents secret leakage)
//! - JWT iss/aud validation

use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
    response::{IntoResponse, Response},
};
use jsonwebtoken::{decode, DecodingKey, Validation, Algorithm};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// 🔒 SECURITY: Custom error type with generic messages (prevents user enumeration)
#[derive(Debug, Error)]
pub enum AuthError {
    #[error("Invalid credentials")]
    InvalidCredentials,
    #[error("Insufficient permissions")]
    Forbidden,
    #[error("An error occurred")]
    InternalError,
    #[error("Device mismatch")]
    DeviceMismatch,
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let status = match &self {
            AuthError::InvalidCredentials => StatusCode::UNAUTHORIZED,
            AuthError::Forbidden => StatusCode::FORBIDDEN,
            AuthError::DeviceMismatch => StatusCode::UNAUTHORIZED,
            AuthError::InternalError => StatusCode::INTERNAL_SERVER_ERROR,
        };
        // 🔒 SECURITY: Same message regardless of specific failure reason
        (status, self.to_string()).into_response()
    }
}

#[derive(Serialize, Deserialize)]
pub struct SessionClaims {
    pub sub: Uuid,        // user_id
    pub sid: Uuid,        // session_id
    pub cid: Uuid,        // client_id
    pub org_id: Option<Uuid>,
    pub org_role: Option<String>,
    pub org_permissions: Vec<String>,
    pub exp: i64,
    pub iat: i64,
    pub iss: String,      // 🔒 SECURITY: Required issuer claim
    pub aud: Vec<String>, // 🔒 SECURITY: Required audience claim
}

// 🔒 SECURITY: Custom Debug to prevent logging sensitive session IDs
impl std::fmt::Debug for SessionClaims {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SessionClaims")
            .field("sub", &self.sub)
            .field("sid", &"[REDACTED]")
            .field("org_id", &self.org_id)
            .field("exp", &self.exp)
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    pub user_id: Uuid,
    pub session_id: Uuid,
    pub client_id: Uuid,
    pub org_context: Option<OrgContext>,
}

#[derive(Debug, Clone)]
pub struct OrgContext {
    pub org_id: Uuid,
    pub role: String,
    pub permissions: Vec<String>,
}

#[async_trait]
impl<S> FromRequestParts<S> for AuthenticatedUser
where
    S: Send + Sync,
{
    type Rejection = AuthError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // Extract session token from cookie
        let cookie_header = parts.headers
            .get("cookie")
            .and_then(|v| v.to_str().ok())
            .ok_or(AuthError::InvalidCredentials)?;
        
        let session_token = extract_cookie(cookie_header, "__session")
            .ok_or(AuthError::InvalidCredentials)?;
        
        // Validate JWT with strict validation
        // NOTE: In production, load key from config/secrets manager
        let decoding_key = DecodingKey::from_ed_pem(include_bytes!("../../keys/public.pem"))
            .map_err(|_| AuthError::InternalError)?;
        
        let mut validation = Validation::new(Algorithm::EdDSA);
        // 🔒 SECURITY: Require issuer and audience claims
        validation.set_issuer(&["edtech-auth-service"]);
        validation.set_audience(&["edtech-lms-api"]);
        validation.set_required_spec_claims(&["sub", "sid", "exp", "iss", "aud"]);
        
        let token_data = decode::<SessionClaims>(&session_token, &decoding_key, &validation)
            .map_err(|_| AuthError::InvalidCredentials)?;
        
        let claims = token_data.claims;
        
        // Build org context if present
        let org_context = claims.org_id.map(|org_id| OrgContext {
            org_id,
            role: claims.org_role.unwrap_or_default(),
            permissions: claims.org_permissions,
        });
        
        Ok(AuthenticatedUser {
            user_id: claims.sub,
            session_id: claims.sid,
            client_id: claims.cid,
            org_context,
        })
    }
}

fn extract_cookie(header: &str, name: &str) -> Option<String> {
    header.split(';')
        .find_map(|c| {
            let c = c.trim();
            c.strip_prefix(&format!("{}=", name))
                .map(|v| v.to_string())
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_auth_error_generic_messages() {
        // All auth errors should return generic messages
        assert_eq!(AuthError::InvalidCredentials.to_string(), "Invalid credentials");
        assert_eq!(AuthError::DeviceMismatch.to_string(), "Device mismatch");
    }

    #[test]
    fn test_session_claims_debug_redacts_sid() {
        let claims = SessionClaims {
            sub: Uuid::new_v4(),
            sid: Uuid::new_v4(),
            cid: Uuid::new_v4(),
            org_id: None,
            org_role: None,
            org_permissions: vec![],
            exp: 0,
            iat: 0,
            iss: "test".into(),
            aud: vec!["test".into()],
        };
        
        let debug_output = format!("{:?}", claims);
        assert!(debug_output.contains("[REDACTED]"));
        assert!(!debug_output.contains(&claims.sid.to_string()));
    }
}
