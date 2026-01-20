//! 🔒 HARDENED Magic Link Service
//! 
//! Security features:
//! - Atomic token verification (FOR UPDATE SKIP LOCKED)
//! - TLS-enforced SMTP
//! - spawn_blocking for SMTP (non-blocking)

use chrono::{Duration, Utc};
use lettre::{Message, SmtpTransport, Transport};
use lettre::transport::smtp::client::{Tls, TlsParameters};
use sha2::{Sha256, Digest};
use sqlx::PgPool;
use uuid::Uuid;

use super::AuthError;

const TOKEN_EXPIRY_SECS: i64 = 600; // 10 minutes

pub struct MagicLinkService {
    db: PgPool,
    mailer: SmtpTransport,
    base_url: String,
    from_email: String,
}

impl MagicLinkService {
    /// Create with TLS-enforced SMTP
    pub fn new(
        db: PgPool,
        smtp_host: &str,
        base_url: String,
        from_email: String,
    ) -> Result<Self, AuthError> {
        // 🔒 SECURITY: Enforce TLS for email transport
        let tls = TlsParameters::new(smtp_host.into())
            .map_err(|_| AuthError::InternalError)?;
        
        let mailer = SmtpTransport::relay(smtp_host)
            .map_err(|_| AuthError::InternalError)?
            .port(587)
            .tls(Tls::Required(tls))
            .build();
        
        Ok(Self { db, mailer, base_url, from_email })
    }

    /// Generate and send magic link
    pub async fn send_magic_link(
        &self,
        user_id: Uuid,
        email: &str,
        client_id: Uuid,
    ) -> Result<(), AuthError> {
        // Generate secure random token (64 chars = 384 bits entropy)
        let token: String = rand::Rng::sample_iter(rand::thread_rng(), &rand::distributions::Alphanumeric)
            .take(64)
            .map(char::from)
            .collect();
        
        // Hash token for storage (never store plaintext)
        let mut hasher = Sha256::new();
        hasher.update(token.as_bytes());
        let token_hash = hex::encode(hasher.finalize());
        
        let expires_at = Utc::now() + Duration::seconds(TOKEN_EXPIRY_SECS);
        
        // Store in DB
        sqlx::query!(
            r#"
            INSERT INTO verification_tokens (user_id, token_hash, token_type, client_id, expires_at)
            VALUES ($1, $2, 'magic_link', $3, $4)
            "#,
            user_id,
            token_hash,
            client_id,
            expires_at
        )
        .execute(&self.db)
        .await
        .map_err(|_| AuthError::InternalError)?;
        
        // Build magic link URL
        let magic_link = format!("{}/auth/verify?token={}", self.base_url, token);
        
        // 🔒 SECURITY: Send email via spawn_blocking (SMTP is blocking I/O)
        let from_email = self.from_email.clone();
        let to_email = email.to_string();
        let mailer = self.mailer.clone();
        
        tokio::task::spawn_blocking(move || {
            let email_msg = Message::builder()
                .from(from_email.parse().expect("Valid from email"))
                .to(to_email.parse().expect("Valid to email"))
                .subject("Sign in to EdTech LMS")
                .body(format!(
                    "Click here to sign in: {}\n\nThis link expires in 10 minutes.",
                    magic_link
                ))
                .expect("Valid email message");
            
            mailer.send(&email_msg)
        })
        .await
        .map_err(|_| AuthError::InternalError)?
        .map_err(|_| AuthError::InternalError)?;
        
        Ok(())
    }

    /// 🔒 HARDENED: Atomic token verification with race condition prevention
    pub async fn verify_token(
        &self,
        token: &str,
        client_id: Uuid,
    ) -> Result<Option<Uuid>, AuthError> {
        // Hash the incoming token
        let mut hasher = Sha256::new();
        hasher.update(token.as_bytes());
        let token_hash = hex::encode(hasher.finalize());
        
        // 🔒 SECURITY: Atomic check-and-update with row locking (prevents TOCTOU race)
        // FOR UPDATE SKIP LOCKED ensures only one request can claim a token
        let result = sqlx::query!(
            r#"
            UPDATE verification_tokens
            SET used_at = NOW()
            WHERE id = (
                SELECT id FROM verification_tokens
                WHERE token_hash = $1 
                  AND token_type = 'magic_link'
                  AND expires_at > NOW()
                  AND used_at IS NULL
                  AND client_id = $2
                FOR UPDATE SKIP LOCKED
                LIMIT 1
            )
            RETURNING user_id
            "#,
            token_hash,
            client_id
        )
        .fetch_optional(&self.db)
        .await
        .map_err(|_| AuthError::InternalError)?;
        
        Ok(result.map(|r| r.user_id))
    }
}
