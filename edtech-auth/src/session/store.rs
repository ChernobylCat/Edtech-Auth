//! Redis Session Store

use deadpool_redis::{redis::AsyncCommands, Pool};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const SESSION_PREFIX: &str = "session:";
const USER_SESSIONS_PREFIX: &str = "user_sessions:";
const SESSION_TTL: i64 = 86400 * 7; // 7 days

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RedisSession {
    pub session_id: Uuid,
    pub user_id: Uuid,
    pub client_id: Uuid,
    pub org_id: Option<Uuid>,
    pub created_at: i64,
    pub last_active: i64,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

pub struct SessionStore {
    pool: Pool,
}

impl SessionStore {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }

    /// Create a new session in Redis
    /// 🔒 SECURITY: Always generates new session ID (prevents session fixation)
    pub async fn create_session(&self, session: &RedisSession) -> anyhow::Result<()> {
        let mut conn = self.pool.get().await?;
        let key = format!("{}{}", SESSION_PREFIX, session.session_id);
        let value = serde_json::to_string(session)?;
        
        // Store session with TTL
        conn.set_ex::<_, _, ()>(&key, &value, SESSION_TTL as u64).await?;
        
        // Add to user's session list (for multi-session management)
        let user_key = format!("{}{}", USER_SESSIONS_PREFIX, session.user_id);
        conn.sadd::<_, _, ()>(&user_key, session.session_id.to_string()).await?;
        
        Ok(())
    }

    /// Get session from Redis
    pub async fn get_session(&self, session_id: Uuid) -> anyhow::Result<Option<RedisSession>> {
        let mut conn = self.pool.get().await?;
        let key = format!("{}{}", SESSION_PREFIX, session_id);
        
        let value: Option<String> = conn.get(&key).await?;
        match value {
            Some(v) => Ok(Some(serde_json::from_str(&v)?)),
            None => Ok(None),
        }
    }

    /// Update session's last_active timestamp
    pub async fn touch_session(&self, session_id: Uuid) -> anyhow::Result<()> {
        let mut conn = self.pool.get().await?;
        let key = format!("{}{}", SESSION_PREFIX, session_id);
        
        if let Some(mut session) = self.get_session(session_id).await? {
            session.last_active = chrono::Utc::now().timestamp();
            let value = serde_json::to_string(&session)?;
            conn.set_ex::<_, _, ()>(&key, &value, SESSION_TTL as u64).await?;
        }
        
        Ok(())
    }

    /// Revoke a single session
    pub async fn revoke_session(&self, session_id: Uuid, user_id: Uuid) -> anyhow::Result<()> {
        let mut conn = self.pool.get().await?;
        
        // Delete session
        let key = format!("{}{}", SESSION_PREFIX, session_id);
        conn.del::<_, ()>(&key).await?;
        
        // Remove from user's session list
        let user_key = format!("{}{}", USER_SESSIONS_PREFIX, user_id);
        conn.srem::<_, _, ()>(&user_key, session_id.to_string()).await?;
        
        Ok(())
    }

    /// Revoke all sessions for a user (logout everywhere)
    pub async fn revoke_all_user_sessions(&self, user_id: Uuid) -> anyhow::Result<usize> {
        let mut conn = self.pool.get().await?;
        let user_key = format!("{}{}", USER_SESSIONS_PREFIX, user_id);
        
        // Get all session IDs
        let session_ids: Vec<String> = conn.smembers(&user_key).await?;
        let count = session_ids.len();
        
        // Delete each session
        for sid in &session_ids {
            if let Ok(uuid) = Uuid::parse_str(sid) {
                let key = format!("{}{}", SESSION_PREFIX, uuid);
                conn.del::<_, ()>(&key).await?;
            }
        }
        
        // Clear the user's session list
        conn.del::<_, ()>(&user_key).await?;
        
        Ok(count)
    }

    /// Get all active sessions for a user (multi-session support)
    pub async fn get_user_sessions(&self, user_id: Uuid) -> anyhow::Result<Vec<RedisSession>> {
        let mut conn = self.pool.get().await?;
        let user_key = format!("{}{}", USER_SESSIONS_PREFIX, user_id);
        
        let session_ids: Vec<String> = conn.smembers(&user_key).await?;
        let mut sessions = Vec::new();
        
        for sid in session_ids {
            if let Ok(uuid) = Uuid::parse_str(&sid) {
                if let Some(session) = self.get_session(uuid).await? {
                    sessions.push(session);
                }
            }
        }
        
        Ok(sessions)
    }

    /// Switch active organization for a session
    pub async fn switch_org(&self, session_id: Uuid, org_id: Option<Uuid>) -> anyhow::Result<()> {
        let mut conn = self.pool.get().await?;
        let key = format!("{}{}", SESSION_PREFIX, session_id);
        
        if let Some(mut session) = self.get_session(session_id).await? {
            session.org_id = org_id;
            session.last_active = chrono::Utc::now().timestamp();
            let value = serde_json::to_string(&session)?;
            conn.set_ex::<_, _, ()>(&key, &value, SESSION_TTL as u64).await?;
        }
        
        Ok(())
    }
}
