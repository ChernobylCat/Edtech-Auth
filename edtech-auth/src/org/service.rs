//! Organization CRUD Service

use sqlx::PgPool;
use uuid::Uuid;

use crate::auth::AuthError;

#[derive(Debug, sqlx::FromRow)]
pub struct Organization {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub verified_domains: Option<Vec<String>>,
    pub metadata: serde_json::Value,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

pub struct OrgService {
    db: PgPool,
}

impl OrgService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    /// Create a new organization
    pub async fn create(
        &self,
        name: &str,
        slug: &str,
        verified_domains: Option<Vec<String>>,
    ) -> Result<Organization, AuthError> {
        let org = sqlx::query_as!(
            Organization,
            r#"
            INSERT INTO organizations (name, slug, verified_domains)
            VALUES ($1, $2, $3)
            RETURNING id, name, slug, verified_domains, metadata, created_at
            "#,
            name,
            slug,
            verified_domains.as_deref()
        )
        .fetch_one(&self.db)
        .await
        .map_err(|_| AuthError::InternalError)?;
        
        Ok(org)
    }

    /// Get organization by ID
    /// 🔒 SECURITY: Always returns None for non-existent orgs (no enumeration)
    pub async fn get_by_id(&self, org_id: Uuid) -> Result<Option<Organization>, AuthError> {
        let org = sqlx::query_as!(
            Organization,
            r#"
            SELECT id, name, slug, verified_domains, metadata, created_at
            FROM organizations
            WHERE id = $1
            "#,
            org_id
        )
        .fetch_optional(&self.db)
        .await
        .map_err(|_| AuthError::InternalError)?;
        
        Ok(org)
    }

    /// Get organization by slug
    pub async fn get_by_slug(&self, slug: &str) -> Result<Option<Organization>, AuthError> {
        let org = sqlx::query_as!(
            Organization,
            r#"
            SELECT id, name, slug, verified_domains, metadata, created_at
            FROM organizations
            WHERE slug = $1
            "#,
            slug
        )
        .fetch_optional(&self.db)
        .await
        .map_err(|_| AuthError::InternalError)?;
        
        Ok(org)
    }

    /// Find organization by verified domain (for auto-join)
    pub async fn find_by_domain(&self, domain: &str) -> Result<Option<Organization>, AuthError> {
        let org = sqlx::query_as!(
            Organization,
            r#"
            SELECT id, name, slug, verified_domains, metadata, created_at
            FROM organizations
            WHERE $1 = ANY(verified_domains)
            "#,
            domain
        )
        .fetch_optional(&self.db)
        .await
        .map_err(|_| AuthError::InternalError)?;
        
        Ok(org)
    }
}
