//! JWT Service for token signing and verification

use chrono::{Duration, Utc};
use jsonwebtoken::{encode, decode, Header, Algorithm, EncodingKey, DecodingKey, Validation};
use uuid::Uuid;

use super::{SessionClaims, AuthError};

pub struct JwtService {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    issuer: String,
    audience: String,
    session_ttl_secs: i64,
}

impl JwtService {
    pub fn new(
        private_key_pem: &[u8],
        public_key_pem: &[u8],
        issuer: String,
        audience: String,
    ) -> Result<Self, AuthError> {
        let encoding_key = EncodingKey::from_ed_pem(private_key_pem)
            .map_err(|_| AuthError::InternalError)?;
        let decoding_key = DecodingKey::from_ed_pem(public_key_pem)
            .map_err(|_| AuthError::InternalError)?;
        
        Ok(Self {
            encoding_key,
            decoding_key,
            issuer,
            audience,
            session_ttl_secs: 60, // 60 second short-lived tokens (Clerk-style)
        })
    }

    /// Create a new session token
    pub fn create_session_token(
        &self,
        user_id: Uuid,
        session_id: Uuid,
        client_id: Uuid,
        org_id: Option<Uuid>,
        org_role: Option<String>,
        org_permissions: Vec<String>,
    ) -> Result<String, AuthError> {
        let now = Utc::now();
        let exp = now + Duration::seconds(self.session_ttl_secs);
        
        let claims = SessionClaims {
            sub: user_id,
            sid: session_id,
            cid: client_id,
            org_id,
            org_role,
            org_permissions,
            exp: exp.timestamp(),
            iat: now.timestamp(),
            iss: self.issuer.clone(),
            aud: vec![self.audience.clone()],
        };
        
        let header = Header::new(Algorithm::EdDSA);
        
        encode(&header, &claims, &self.encoding_key)
            .map_err(|_| AuthError::InternalError)
    }

    /// Verify and decode a session token
    pub fn verify_token(&self, token: &str) -> Result<SessionClaims, AuthError> {
        let mut validation = Validation::new(Algorithm::EdDSA);
        validation.set_issuer(&[&self.issuer]);
        validation.set_audience(&[&self.audience]);
        validation.set_required_spec_claims(&["sub", "sid", "exp", "iss", "aud"]);
        
        let token_data = decode::<SessionClaims>(token, &self.decoding_key, &validation)
            .map_err(|_| AuthError::InvalidCredentials)?;
        
        Ok(token_data.claims)
    }
}
