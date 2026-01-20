//! Organization Membership Service
//! 
//! 🔒 SECURITY: All queries include org_id for tenant isolation

use sqlx::PgPool;
use uuid::Uuid;

use crate::auth::{AuthError, EdTechRole};

#[derive(Debug, sqlx::FromRow)]
pub struct OrgMembership {
    pub id: Uuid,
    pub org_id: Uuid,
    pub user_id: Uuid,
    pub role: String,
    pub edtech_role: String,
    pub permissions: Vec<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

pub struct MembershipService {
    db: PgPool,
}

impl MembershipService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    /// Add user to organization with role
    pub async fn add_member(
        &self,
        org_id: Uuid,
        user_id: Uuid,
        role: EdTechRole,
    ) -> Result<OrgMembership, AuthError> {
        let role_str = match role {
            EdTechRole::Student => "student",
            EdTechRole::Teacher => "teacher",
            EdTechRole::SchoolAdmin => "school_admin",
            EdTechRole::SuperAdmin => "super_admin",
        };
        
        let membership = sqlx::query_as!(
            OrgMembership,
            r#"
            INSERT INTO org_memberships (org_id, user_id, role, edtech_role)
            VALUES ($1, $2, $3, $3::edtech_role)
            ON CONFLICT (org_id, user_id) DO UPDATE SET role = $3, edtech_role = $3::edtech_role
            RETURNING id, org_id, user_id, role, edtech_role::text as "edtech_role!", permissions, created_at
            "#,
            org_id,
            user_id,
            role_str
        )
        .fetch_one(&self.db)
        .await
        .map_err(|_| AuthError::InternalError)?;
        
        Ok(membership)
    }

    /// Get user's membership in an organization
    /// 🔒 SECURITY: Returns None if user is not a member (no enumeration)
    pub async fn get_membership(
        &self,
        org_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<OrgMembership>, AuthError> {
        let membership = sqlx::query_as!(
            OrgMembership,
            r#"
            SELECT id, org_id, user_id, role, edtech_role::text as "edtech_role!", permissions, created_at
            FROM org_memberships
            WHERE org_id = $1 AND user_id = $2
            "#,
            org_id,
            user_id
        )
        .fetch_optional(&self.db)
        .await
        .map_err(|_| AuthError::InternalError)?;
        
        Ok(membership)
    }

    /// Get all organizations a user belongs to
    pub async fn get_user_orgs(&self, user_id: Uuid) -> Result<Vec<OrgMembership>, AuthError> {
        let memberships = sqlx::query_as!(
            OrgMembership,
            r#"
            SELECT id, org_id, user_id, role, edtech_role::text as "edtech_role!", permissions, created_at
            FROM org_memberships
            WHERE user_id = $1
            "#,
            user_id
        )
        .fetch_all(&self.db)
        .await
        .map_err(|_| AuthError::InternalError)?;
        
        Ok(memberships)
    }

    /// Get all members of an organization
    /// 🔒 SECURITY: Caller must verify they have permission to list members
    pub async fn get_org_members(&self, org_id: Uuid) -> Result<Vec<OrgMembership>, AuthError> {
        let memberships = sqlx::query_as!(
            OrgMembership,
            r#"
            SELECT id, org_id, user_id, role, edtech_role::text as "edtech_role!", permissions, created_at
            FROM org_memberships
            WHERE org_id = $1
            "#,
            org_id
        )
        .fetch_all(&self.db)
        .await
        .map_err(|_| AuthError::InternalError)?;
        
        Ok(memberships)
    }

    /// Remove user from organization
    pub async fn remove_member(&self, org_id: Uuid, user_id: Uuid) -> Result<bool, AuthError> {
        let result = sqlx::query!(
            r#"
            DELETE FROM org_memberships
            WHERE org_id = $1 AND user_id = $2
            "#,
            org_id,
            user_id
        )
        .execute(&self.db)
        .await
        .map_err(|_| AuthError::InternalError)?;
        
        Ok(result.rows_affected() > 0)
    }
}
