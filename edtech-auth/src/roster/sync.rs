//! 🔒 HARDENED Roster Sync Service
//! 
//! Security features:
//! - No panic paths (safe array access)
//! - spawn_blocking for Excel parsing
//! - Graceful error handling per row

use calamine::{Reader, Xlsx, open_workbook, DataType};
use sqlx::PgPool;
use uuid::Uuid;

use crate::auth::AuthError;

#[derive(Debug)]
pub struct RosterEntry {
    pub nisn: String,          // National Student ID (Indonesia)
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub grade: String,
    pub classroom: String,
    pub role: String,          // "student" or "teacher"
}

#[derive(Debug)]
pub struct SyncResult {
    pub created: usize,
    pub updated: usize,
    pub errors: Vec<String>,
}

pub struct RosterSyncService {
    db: PgPool,
}

/// 🔒 HARDENED: Safe row parsing without panic paths
fn parse_roster_row(row: &[DataType], row_num: usize) -> Result<RosterEntry, String> {
    // Helper to safely get required cells
    let get_required = |idx: usize, name: &str| -> Result<String, String> {
        row.get(idx)
            .map(|c| c.to_string())
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| format!("Row {}: Missing required column '{}'", row_num, name))
    };
    
    // Helper to safely get optional cells
    let get_optional = |idx: usize| -> Option<String> {
        row.get(idx)
            .map(|c| c.to_string())
            .filter(|s| !s.trim().is_empty())
    };
    
    Ok(RosterEntry {
        nisn: get_required(0, "NISN")?,
        name: get_required(1, "Name")?,
        email: get_optional(2),
        phone: get_optional(3),
        grade: get_required(4, "Grade")?,
        classroom: get_required(5, "Classroom")?,
        role: get_optional(6).unwrap_or_else(|| "student".into()),
    })
}

enum UpsertResult {
    Created,
    Updated,
}

impl RosterSyncService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    /// Sync roster from Excel file (Dapodik export)
    /// 🔒 HARDENED: No panic paths, graceful error handling per row
    pub async fn sync_from_excel(
        &self,
        org_id: Uuid,
        file_path: &str,
    ) -> Result<SyncResult, AuthError> {
        // 🔒 SECURITY: Run Excel parsing on blocking thread (CPU-intensive)
        let file_path = file_path.to_string();
        let rows: Vec<Vec<DataType>> = tokio::task::spawn_blocking(move || {
            let mut workbook: Xlsx<_> = open_workbook(&file_path)
                .map_err(|e| format!("Failed to open workbook: {}", e))?;
            
            let sheet = workbook.worksheet_range("Sheet1")
                .map_err(|e| format!("Failed to read Sheet1: {}", e))?;
            
            Ok::<_, String>(
                sheet.rows()
                    .skip(1) // Skip header
                    .map(|row| row.to_vec())
                    .collect()
            )
        })
        .await
        .map_err(|_| AuthError::InternalError)?
        .map_err(|_| AuthError::InternalError)?;
        
        let mut created = 0;
        let mut updated = 0;
        let mut errors = Vec::new();
        
        for (idx, row) in rows.iter().enumerate() {
            let row_num = idx + 2; // Excel rows are 1-indexed, skip header
            
            // 🔒 HARDENED: Safe parsing, no panics
            let entry = match parse_roster_row(row, row_num) {
                Ok(e) => e,
                Err(msg) => {
                    errors.push(msg);
                    continue;
                }
            };
            
            match self.upsert_user(&entry, org_id).await {
                Ok(UpsertResult::Created) => created += 1,
                Ok(UpsertResult::Updated) => updated += 1,
                Err(e) => errors.push(format!("Row {}: {:?}", row_num, e)),
            }
        }
        
        Ok(SyncResult { created, updated, errors })
    }

    async fn upsert_user(&self, entry: &RosterEntry, org_id: Uuid) -> Result<UpsertResult, AuthError> {
        // Generate email if not provided (school pattern)
        let email = entry.email.clone()
            .unwrap_or_else(|| format!("{}@school.local", entry.nisn));
        
        // Upsert user
        let user = sqlx::query!(
            r#"
            INSERT INTO users (email, external_id, full_name)
            VALUES ($1, $2, $3)
            ON CONFLICT (email) DO UPDATE SET updated_at = NOW(), full_name = $3
            RETURNING id, (xmax = 0) as "is_new!"
            "#,
            email,
            entry.nisn,
            entry.name
        )
        .fetch_one(&self.db)
        .await
        .map_err(|_| AuthError::InternalError)?;
        
        // Ensure org membership
        let role = match entry.role.to_lowercase().as_str() {
            "teacher" | "guru" => "teacher",
            _ => "student",
        };
        
        sqlx::query!(
            r#"
            INSERT INTO org_memberships (org_id, user_id, role, edtech_role)
            VALUES ($1, $2, $3, $3::edtech_role)
            ON CONFLICT (org_id, user_id) DO UPDATE SET role = $3, edtech_role = $3::edtech_role
            "#,
            org_id,
            user.id,
            role
        )
        .execute(&self.db)
        .await
        .map_err(|_| AuthError::InternalError)?;
        
        // Ensure classroom exists and enroll user
        let classroom = self.ensure_classroom(org_id, &entry.classroom, &entry.grade).await?;
        
        sqlx::query!(
            r#"
            INSERT INTO classroom_enrollments (classroom_id, user_id, role)
            VALUES ($1, $2, $3::edtech_role)
            ON CONFLICT (classroom_id, user_id) DO NOTHING
            "#,
            classroom,
            user.id,
            role
        )
        .execute(&self.db)
        .await
        .map_err(|_| AuthError::InternalError)?;
        
        Ok(if user.is_new { UpsertResult::Created } else { UpsertResult::Updated })
    }

    async fn ensure_classroom(&self, org_id: Uuid, name: &str, grade: &str) -> Result<Uuid, AuthError> {
        let classroom = sqlx::query!(
            r#"
            INSERT INTO classrooms (org_id, name, grade_level)
            VALUES ($1, $2, $3)
            ON CONFLICT (org_id, name) DO UPDATE SET grade_level = $3
            RETURNING id
            "#,
            org_id,
            name,
            grade
        )
        .fetch_one(&self.db)
        .await
        .map_err(|_| AuthError::InternalError)?;
        
        Ok(classroom.id)
    }
}
