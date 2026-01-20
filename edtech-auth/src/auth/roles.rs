//! EdTech Role Hierarchy and RBAC

use std::collections::HashSet;
use std::str::FromStr;

use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
};

use super::{AuthenticatedUser, AuthError};

/// EdTech role hierarchy
/// Higher ordinal = more permissions
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EdTechRole {
    Student = 0,
    Teacher = 1,
    SchoolAdmin = 2,
    SuperAdmin = 3,
}

impl FromStr for EdTechRole {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "student" | "siswa" => Ok(EdTechRole::Student),
            "teacher" | "guru" => Ok(EdTechRole::Teacher),
            "school_admin" | "admin_sekolah" => Ok(EdTechRole::SchoolAdmin),
            "super_admin" | "superadmin" => Ok(EdTechRole::SuperAdmin),
            _ => Err(()),
        }
    }
}

impl EdTechRole {
    /// Check if this role can perform actions on target role
    pub fn can_manage(&self, target: &EdTechRole) -> bool {
        self > target
    }

    /// Get all permissions for this role (hierarchical inheritance)
    pub fn permissions(&self) -> HashSet<&'static str> {
        let mut perms = HashSet::new();
        
        match self {
            EdTechRole::Student => {
                perms.insert("read:own_grades");
                perms.insert("read:own_courses");
                perms.insert("submit:assignments");
            }
            EdTechRole::Teacher => {
                perms.extend(EdTechRole::Student.permissions());
                perms.insert("read:classroom_students");
                perms.insert("write:grades");
                perms.insert("write:assignments");
                perms.insert("manage:classroom");
            }
            EdTechRole::SchoolAdmin => {
                perms.extend(EdTechRole::Teacher.permissions());
                perms.insert("manage:teachers");
                perms.insert("manage:students");
                perms.insert("manage:classrooms");
                perms.insert("view:school_analytics");
                perms.insert("roster:sync");
            }
            EdTechRole::SuperAdmin => {
                perms.extend(EdTechRole::SchoolAdmin.permissions());
                perms.insert("manage:schools");
                perms.insert("manage:admins");
                perms.insert("view:platform_analytics");
            }
        }
        
        perms
    }

    /// Check if role has specific permission
    pub fn has_permission(&self, permission: &str) -> bool {
        self.permissions().contains(permission)
    }
}

/// Axum extractor for role-based access control
/// Usage: `RequireRole::<1>` requires Teacher or higher
pub struct RequireRole<const ROLE: u8>;

#[async_trait]
impl<S, const ROLE: u8> FromRequestParts<S> for RequireRole<ROLE>
where
    S: Send + Sync,
{
    type Rejection = AuthError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let user = AuthenticatedUser::from_request_parts(parts, state).await?;
        
        let user_role = user.org_context
            .as_ref()
            .and_then(|ctx| EdTechRole::from_str(&ctx.role).ok())
            .ok_or(AuthError::Forbidden)?;
        
        let required_role = match ROLE {
            0 => EdTechRole::Student,
            1 => EdTechRole::Teacher,
            2 => EdTechRole::SchoolAdmin,
            3 => EdTechRole::SuperAdmin,
            _ => return Err(AuthError::InternalError),
        };
        
        if user_role >= required_role {
            Ok(RequireRole)
        } else {
            Err(AuthError::Forbidden)
        }
    }
}

// Type aliases for common role requirements
pub type RequireStudent = RequireRole<0>;
pub type RequireTeacher = RequireRole<1>;
pub type RequireSchoolAdmin = RequireRole<2>;
pub type RequireSuperAdmin = RequireRole<3>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_role_hierarchy() {
        assert!(EdTechRole::SuperAdmin > EdTechRole::SchoolAdmin);
        assert!(EdTechRole::SchoolAdmin > EdTechRole::Teacher);
        assert!(EdTechRole::Teacher > EdTechRole::Student);
    }

    #[test]
    fn test_can_manage() {
        assert!(EdTechRole::SuperAdmin.can_manage(&EdTechRole::SchoolAdmin));
        assert!(EdTechRole::SchoolAdmin.can_manage(&EdTechRole::Teacher));
        assert!(!EdTechRole::Teacher.can_manage(&EdTechRole::SchoolAdmin));
        assert!(!EdTechRole::Student.can_manage(&EdTechRole::Student));
    }

    #[test]
    fn test_permission_inheritance() {
        let teacher_perms = EdTechRole::Teacher.permissions();
        assert!(teacher_perms.contains("read:own_grades")); // Inherited from Student
        assert!(teacher_perms.contains("write:grades"));     // Own permission
    }

    #[test]
    fn test_role_parsing() {
        assert_eq!(EdTechRole::from_str("student"), Ok(EdTechRole::Student));
        assert_eq!(EdTechRole::from_str("guru"), Ok(EdTechRole::Teacher)); // Indonesian
        assert_eq!(EdTechRole::from_str("SUPER_ADMIN"), Ok(EdTechRole::SuperAdmin));
    }
}
