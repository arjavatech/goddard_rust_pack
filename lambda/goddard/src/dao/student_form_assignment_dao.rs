use crate::models::student_form_assignment::{FormAssignmentDetailItem, ListByTemplateQuery,
    StudentFormAssignment, StudentFormAssignmentStatus, CreateStudentFormAssignmentRequest,
    UpdateStudentFormAssignmentRequest, FormAssignment
};
use crate::models::student_form_assignment_review::{
    ReviewStudentFormAssignmentRequest, ReviewStudentFormAssignmentResponse
};
use crate::models::student_form_assignment_revoke::{
    RevokeStudentFormAssignmentRequest, RevokeStudentFormAssignmentResponse
};
use crate::dao::enrollment_dao::{AssignmentNotificationContext, ReviewNotificationContext};
use crate::error::AppError;
use crate::models::form_review_queue::StudentFormReviewQueueItem;
use uuid::Uuid;
use chrono::{Utc, NaiveDateTime, DateTime};
use deadpool_postgres::Pool;
use tokio_postgres::Row;

pub struct CompletedFormForZip {
    pub assignment_id: Uuid,
    pub form_name: String,
    pub recent_pdf_link: Option<String>,
    pub submission_source: Option<String>,
    pub manual_pdf_storage_key: Option<String>,
}

pub struct StudentFormAssignmentDao {
    pool: Pool,
}

impl StudentFormAssignmentDao {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }

    pub async fn create_student_form_assignment(
        &self,
        request: &CreateStudentFormAssignmentRequest,
    ) -> Result<StudentFormAssignment, AppError> {

        let client = match self.pool.get().await {
            Ok(c) => {
                c
            }
            Err(e) => {
                println!("[ERROR] StudentFormAssignmentDAO: Failed to get database connection: {}", e);
                return Err(AppError::Database(e.to_string()));
            }
        };

        let id = Uuid::new_v4();
        let now = Utc::now().naive_utc();
        let status = request.status.as_ref().unwrap_or(&StudentFormAssignmentStatus::Incomplete);
        let is_required = request.is_required.unwrap_or(true);

        let status_str = match status {
            StudentFormAssignmentStatus::Incomplete => "incomplete",
            StudentFormAssignmentStatus::InProgress => "in_progress",
            StudentFormAssignmentStatus::Completed => "completed",
            StudentFormAssignmentStatus::ManuallyUploaded => "manually_uploaded",
            StudentFormAssignmentStatus::Approved => "approved",
            StudentFormAssignmentStatus::Rejected => "rejected",
        };

        let row = match client.query_one(
            r#"
            INSERT INTO student_form_assignments (
                id, school_id, enrollment_id, child_id, form_template_id,
                assignment_source, status, is_required, assigned_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            RETURNING *
            "#,
            &[
                &id,
                &request.school_id,
                &request.enrollment_id,
                &request.child_id,
                &request.form_template_id,
                &request.assignment_source,
                &status_str,
                &is_required,
                &now,
            ],
        ).await {
            Ok(row) => {
                row
            }
            Err(e) => {
                println!("[ERROR] StudentFormAssignmentDAO: INSERT query failed: {}", e);
                return Err(AppError::Database(e.to_string()));
            }
        };

        self.row_to_student_form_assignment(row)
    }

    pub async fn get_assignments_by_school(
        &self,
        school_id: Uuid,
        is_elevated: bool,
    ) -> Result<Vec<StudentFormAssignment>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(e.to_string()))?;

        let rows = client.query(
            r#"
            SELECT * FROM student_form_assignments
            WHERE school_id = $1 AND (is_active = true OR is_active IS NULL)
              AND (is_secure = false OR $2 = true)
            ORDER BY assigned_at DESC
            "#,
            &[&school_id, &is_elevated],
        )
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        rows.into_iter()
            .map(|row| self.row_to_student_form_assignment(row))
            .collect()
    }

    pub async fn get_review_queue(&self, school_id: Uuid, is_elevated: bool) -> Result<Vec<StudentFormReviewQueueItem>, AppError> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let rows = client.query(
            r#"
            SELECT sfa.id AS assignment_id, sfa.school_id, sfa.enrollment_id, sfa.child_id,
                   sfa.form_template_id, ft.form_name, ft.fillout_form_id, sfa.is_secure, sfa.status,
                   COALESCE(fs.submitted_at, sfa.updated_at, sfa.assigned_at) AS submitted_at,
                   COALESCE(fs.edit_link, sfa.recent_edit_link) AS recent_edit_link,
                   COALESCE(fs.pdf_link, sfa.recent_pdf_link) AS recent_pdf_link,
                   c.first_name AS student_first_name, c.last_name AS student_last_name,
                   parent.first_name AS parent_first_name, parent.last_name AS parent_last_name,
                   parent.email AS parent_email, cl.id AS classroom_id, cl.name AS classroom_name,
                   sfa.submission_source,
                   sb.first_name || ' ' || sb.last_name AS secured_by_name
            FROM student_form_assignments sfa
            JOIN form_templates ft ON ft.id = sfa.form_template_id
            JOIN children c ON c.id = sfa.child_id
            JOIN users parent ON parent.id = c.parent_id
            LEFT JOIN enrollments e ON e.id = sfa.enrollment_id
            LEFT JOIN classrooms cl ON cl.id = e.classroom_id
            LEFT JOIN users sb ON sb.id = sfa.secured_by
            LEFT JOIN LATERAL (
                SELECT submitted_at, edit_link, pdf_link
                FROM form_submissions
                WHERE student_form_assignment_id = sfa.id
                  AND (is_active = true OR is_active IS NULL)
                ORDER BY submitted_at DESC
                LIMIT 1
            ) fs ON true
            WHERE sfa.school_id = $1
              AND sfa.status IN ('in_progress', 'manually_uploaded')
              AND (sfa.is_active = true OR sfa.is_active IS NULL)
              AND (sfa.is_secure = false OR $2 = true)
            ORDER BY COALESCE(fs.submitted_at, sfa.updated_at, sfa.assigned_at) DESC
            "#,
            &[&school_id, &is_elevated],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        Ok(rows.into_iter().map(|row| StudentFormReviewQueueItem {
            assignment_id: row.get("assignment_id"), school_id: row.get("school_id"),
            enrollment_id: row.get("enrollment_id"), child_id: row.get("child_id"),
            form_template_id: row.get("form_template_id"), form_name: row.get("form_name"),
            fillout_form_id: row.get("fillout_form_id"), is_secure: row.try_get("is_secure").unwrap_or(false),
            status: row.get("status"),
            submitted_at: row.get("submitted_at"), recent_edit_link: row.get("recent_edit_link"),
            recent_pdf_link: row.get("recent_pdf_link"), student_first_name: row.get("student_first_name"),
            student_last_name: row.get("student_last_name"), parent_first_name: row.get("parent_first_name"),
            parent_last_name: row.get("parent_last_name"), parent_email: row.get("parent_email"),
            classroom_id: row.get("classroom_id"), classroom_name: row.get("classroom_name"),
            submission_source: row.try_get("submission_source").ok(),
            secured_by_name: row.try_get("secured_by_name").ok(),
        }).collect())
    }

    pub async fn update_student_form_assignment(
        &self,
        request: &UpdateStudentFormAssignmentRequest,
    ) -> Result<StudentFormAssignment, AppError> {

        let client = self.pool.get().await
            .map_err(|e| AppError::Database(e.to_string()))?;

        // Build dynamic query based on what fields need to be updated
        let now = Utc::now().naive_utc();
        let mut set_clauses = Vec::new();
        let mut param_count = 3; // Starting after id and school_id

        // Always update the updated_at timestamp
        set_clauses.push(format!("updated_at = ${}", param_count));
        param_count += 1;

        if request.enrollment_id.is_some() {
            set_clauses.push(format!("enrollment_id = ${}", param_count));
            param_count += 1;
        }

        if request.child_id.is_some() {
            set_clauses.push(format!("child_id = ${}", param_count));
            param_count += 1;
        }

        if request.form_template_id.is_some() {
            set_clauses.push(format!("form_template_id = ${}", param_count));
            param_count += 1;
        }

        if request.assignment_source.is_some() {
            set_clauses.push(format!("assignment_source = ${}", param_count));
            param_count += 1;
        }

        if request.status.is_some() {
            set_clauses.push(format!("status = ${}", param_count));
            param_count += 1;
        }

        if request.is_required.is_some() {
            set_clauses.push(format!("is_required = ${}", param_count));
        }

        if set_clauses.len() == 1 { // Only updated_at would be set
            return Err(AppError::Validation("No fields provided for update".to_string()));
        }

        let query = format!(
            "UPDATE student_form_assignments SET {} WHERE id = $1 AND school_id = $2 AND (is_active = true OR is_active IS NULL) RETURNING *",
            set_clauses.join(", ")
        );


        // Build parameters
        let mut params: Vec<&(dyn tokio_postgres::types::ToSql + Sync)> = vec![
            &request.id,
            &request.school_id,
            &now,
        ];

        if let Some(enrollment_id) = &request.enrollment_id {
            params.push(enrollment_id);
        }

        if let Some(child_id) = &request.child_id {
            params.push(child_id);
        }

        if let Some(form_template_id) = &request.form_template_id {
            params.push(form_template_id);
        }

        if let Some(assignment_source) = &request.assignment_source {
            params.push(assignment_source);
        }

        let status_str: Option<String> = request.status.as_ref().map(|s| match s {
            StudentFormAssignmentStatus::Incomplete => "incomplete".to_string(),
            StudentFormAssignmentStatus::InProgress => "in_progress".to_string(),
            StudentFormAssignmentStatus::Completed => "completed".to_string(),
            StudentFormAssignmentStatus::ManuallyUploaded => "manually_uploaded".to_string(),
            StudentFormAssignmentStatus::Approved => "approved".to_string(),
            StudentFormAssignmentStatus::Rejected => "rejected".to_string(),
        });
        if let Some(status_value) = &status_str {
            params.push(status_value);
        }

        if let Some(is_required) = &request.is_required {
            params.push(is_required);
        }

        let row = client.query_one(&query, &params)
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;

        self.row_to_student_form_assignment(row)
    }

    pub async fn delete_student_form_assignment(
        &self,
        assignment_id: Uuid,
        school_id: Uuid,
    ) -> Result<(), AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(e.to_string()))?;

        let rows_affected = client.execute(
            r#"
            UPDATE student_form_assignments
            SET is_active = false, updated_at = NOW()
            WHERE id = $1 AND school_id = $2
            "#,
            &[&assignment_id, &school_id],
        )
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        if rows_affected == 0 {
            return Err(AppError::NotFound("Student form assignment not found".to_string()));
        }

        Ok(())
    }

    pub async fn hard_delete(
        &self,
        assignment_id: Uuid,
        school_id: Uuid,
        revoked_by: Uuid,
        reason: &str,
    ) -> Result<(), AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(e.to_string()))?;
        client.execute(
            "INSERT INTO student_form_assignment_history \
             (original_id, school_id, enrollment_id, child_id, form_template_id, \
              assignment_source, status, is_required, assigned_at, updated_at, \
              submission_source, manual_pdf_storage_key, manual_pdf_file_name, \
              form_academic_year, approved_form_name, revoked_by, revoke_reason) \
             SELECT id, school_id, enrollment_id, child_id, form_template_id, \
                    assignment_source, status::text, is_required, assigned_at, updated_at, \
                    submission_source, manual_pdf_storage_key, manual_pdf_file_name, \
                    form_academic_year, approved_form_name, $3, $4 \
             FROM student_form_assignments WHERE id = $1 AND school_id = $2",
            &[&assignment_id, &school_id, &revoked_by, &reason],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        let n = client.execute(
            "DELETE FROM student_form_assignments WHERE id = $1 AND school_id = $2",
            &[&assignment_id, &school_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        if n == 0 { return Err(AppError::NotFound("Student form assignment not found".to_string())); }
        Ok(())
    }

    pub async fn review_student_form_assignment(
        &self,
        request: &ReviewStudentFormAssignmentRequest,
    ) -> Result<ReviewStudentFormAssignmentResponse, AppError> {

        let client = self.pool.get().await
            .map_err(|e| AppError::Database(e.to_string()))?;

        // Convert status enum to string for database
        let status_str = match request.status {
            StudentFormAssignmentStatus::Approved => "approved",
            StudentFormAssignmentStatus::Rejected => "rejected",
            _ => return Err(AppError::Validation("Review status must be 'approved' or 'rejected'".to_string())),
        };

        let now = Utc::now().naive_utc();

        let row = client.query_opt(
            r#"
            UPDATE student_form_assignments
            SET
                status = $1,
                notes = $2,
                approved_by = $3,
                approved_on = $4,
                updated_at = $4,
                form_academic_year = $6,
                approved_form_name = $7
            WHERE id = $5 AND status <> 'incomplete'
            RETURNING
                id, school_id, enrollment_id, child_id, form_template_id,
                assignment_source, status, is_required, assigned_at,
                notes, approved_by, approved_on, updated_at,
                form_academic_year, approved_form_name
            "#,
            &[
                &status_str,
                &request.notes,
                &request.approved_by,
                &now,
                &request.assignment_id,
                &request.form_academic_year,
                &request.approved_form_name,
            ],
        )
        .await
        .map_err(|e| {
            println!("[ERROR] StudentFormAssignmentDAO: Review update failed: {}", e);
            AppError::Database(e.to_string())
        })?
        .ok_or_else(|| AppError::Validation("Cannot approve or reject an assignment with no submission".to_string()))?;


        // Get the status from the returned row to confirm the update
        let status_str: String = row.try_get("status")
            .map_err(|e| AppError::Database(format!("Failed to extract status: {}", e)))?;

        // Convert back to enum for response
        let status = match status_str.as_str() {
            "approved" => StudentFormAssignmentStatus::Approved,
            "rejected" => StudentFormAssignmentStatus::Rejected,
            "incomplete" => StudentFormAssignmentStatus::Incomplete,
            "in_progress" => StudentFormAssignmentStatus::InProgress,
            "completed" => StudentFormAssignmentStatus::Completed,
            _ => return Err(AppError::Database(format!("Unknown status value: {}", status_str))),
        };

        Ok(ReviewStudentFormAssignmentResponse {
            id: row.try_get("id")
                .map_err(|e| AppError::Database(format!("Failed to extract id: {}", e)))?,
            school_id: row.try_get("school_id")
                .map_err(|e| AppError::Database(format!("Failed to extract school_id: {}", e)))?,
            enrollment_id: row.try_get("enrollment_id")
                .map_err(|e| AppError::Database(format!("Failed to extract enrollment_id: {}", e)))?,
            child_id: row.try_get("child_id")
                .map_err(|e| AppError::Database(format!("Failed to extract child_id: {}", e)))?,
            form_template_id: row.try_get("form_template_id")
                .map_err(|e| AppError::Database(format!("Failed to extract form_template_id: {}", e)))?,
            assignment_source: row.try_get("assignment_source")
                .map_err(|e| AppError::Database(format!("Failed to extract assignment_source: {}", e)))?,
            status,
            is_required: row.try_get("is_required")
                .map_err(|e| AppError::Database(format!("Failed to extract is_required: {}", e)))?,
            assigned_at: {
                let naive_dt: NaiveDateTime = row.try_get("assigned_at")
                    .map_err(|e| AppError::Database(format!("Failed to extract assigned_at: {}", e)))?;
                DateTime::from_naive_utc_and_offset(naive_dt, Utc)
            },
            notes: row.try_get("notes")
                .map_err(|e| AppError::Database(format!("Failed to extract notes: {}", e)))?,
            approved_by: row.try_get("approved_by")
                .map_err(|e| AppError::Database(format!("Failed to extract approved_by: {}", e)))?,
            approved_on: {
                let naive_dt_opt: Option<NaiveDateTime> = row.try_get("approved_on")
                    .map_err(|e| AppError::Database(format!("Failed to extract approved_on: {}", e)))?;
                naive_dt_opt.map(|dt| DateTime::from_naive_utc_and_offset(dt, Utc))
            },
            updated_at: {
                let naive_dt_opt: Option<NaiveDateTime> = row.try_get("updated_at")
                    .map_err(|e| AppError::Database(format!("Failed to extract updated_at: {}", e)))?;
                naive_dt_opt.map(|dt| DateTime::from_naive_utc_and_offset(dt, Utc))
            },
            form_academic_year: row.try_get("form_academic_year")
                .map_err(|e| AppError::Database(format!("Failed to extract form_academic_year: {}", e)))?,
            approved_form_name: row.try_get("approved_form_name")
                .map_err(|e| AppError::Database(format!("Failed to extract approved_form_name: {}", e)))?,
        })
    }

    pub async fn revoke_student_form_assignment(
        &self,
        request: &RevokeStudentFormAssignmentRequest,
    ) -> Result<RevokeStudentFormAssignmentResponse, AppError> {

        let client = self.pool.get().await
            .map_err(|e| AppError::Database(e.to_string()))?;

        // First, get the current notes to append revocation notes
        let current_notes_row = client.query_opt(
            "SELECT notes FROM student_form_assignments WHERE id = $1",
            &[&request.assignment_id],
        )
        .await
        .map_err(|e| {
            println!("[ERROR] StudentFormAssignmentDAO: Failed to fetch current notes: {}", e);
            AppError::Database(e.to_string())
        })?;

        let current_notes: Option<String> = current_notes_row
            .and_then(|row| row.try_get("notes").ok())
            .flatten();

        // Append revocation notes to existing notes
        let updated_notes = match current_notes {
            Some(existing) => {
                format!("{}\n\n[REVOKED] {}", existing, request.notes)
            }
            None => {
                format!("[REVOKED] {}", request.notes)
            }
        };

        let now = Utc::now().naive_utc();

        let target_status = request.target_status.as_deref().unwrap_or("in_progress");

        let rows = client.query(
            r#"
            UPDATE student_form_assignments
            SET
                status = $1,
                notes = $2,
                approved_by = NULL,
                approved_on = NULL,
                updated_at = $3
            WHERE id = $4
            RETURNING
                id, school_id, enrollment_id, child_id, form_template_id,
                assignment_source, status, is_required, assigned_at,
                notes, approved_by, approved_on, updated_at
            "#,
            &[
                &target_status,
                &updated_notes,
                &now,
                &request.assignment_id,
            ],
        )
        .await
        .map_err(|e| {
            println!("[ERROR] StudentFormAssignmentDAO: Revoke update failed: {}", e);
            AppError::Database(e.to_string())
        })?;

        if rows.is_empty() {
            return Err(AppError::NotFound("Student form assignment not found".to_string()));
        }

        let row = &rows[0];

        // Convert status
        let status = StudentFormAssignmentStatus::InProgress;

        Ok(RevokeStudentFormAssignmentResponse {
            id: row.try_get("id")
                .map_err(|e| AppError::Database(format!("Failed to extract id: {}", e)))?,
            school_id: row.try_get("school_id")
                .map_err(|e| AppError::Database(format!("Failed to extract school_id: {}", e)))?,
            enrollment_id: row.try_get("enrollment_id")
                .map_err(|e| AppError::Database(format!("Failed to extract enrollment_id: {}", e)))?,
            child_id: row.try_get("child_id")
                .map_err(|e| AppError::Database(format!("Failed to extract child_id: {}", e)))?,
            form_template_id: row.try_get("form_template_id")
                .map_err(|e| AppError::Database(format!("Failed to extract form_template_id: {}", e)))?,
            assignment_source: row.try_get("assignment_source")
                .map_err(|e| AppError::Database(format!("Failed to extract assignment_source: {}", e)))?,
            status,
            is_required: row.try_get("is_required")
                .map_err(|e| AppError::Database(format!("Failed to extract is_required: {}", e)))?,
            assigned_at: {
                let naive_dt: NaiveDateTime = row.try_get("assigned_at")
                    .map_err(|e| AppError::Database(format!("Failed to extract assigned_at: {}", e)))?;
                DateTime::from_naive_utc_and_offset(naive_dt, Utc)
            },
            notes: row.try_get("notes")
                .map_err(|e| AppError::Database(format!("Failed to extract notes: {}", e)))?,
            approved_by: row.try_get("approved_by")
                .map_err(|e| AppError::Database(format!("Failed to extract approved_by: {}", e)))?,
            approved_on: {
                let naive_dt_opt: Option<NaiveDateTime> = row.try_get("approved_on")
                    .map_err(|e| AppError::Database(format!("Failed to extract approved_on: {}", e)))?;
                naive_dt_opt.map(|dt| DateTime::from_naive_utc_and_offset(dt, Utc))
            },
            updated_at: {
                let naive_dt_opt: Option<NaiveDateTime> = row.try_get("updated_at")
                    .map_err(|e| AppError::Database(format!("Failed to extract updated_at: {}", e)))?;
                naive_dt_opt.map(|dt| DateTime::from_naive_utc_and_offset(dt, Utc))
            },
        })
    }

    fn row_to_student_form_assignment(&self, row: Row) -> Result<StudentFormAssignment, AppError> {

        let status_str: String = match row.try_get("status") {
            Ok(status) => {
                status
            }
            Err(e) => {
                println!("[ERROR] StudentFormAssignmentDAO: Failed to extract status: {}", e);
                return Err(AppError::Database(format!("Failed to extract status: {}", e)));
            }
        };

        let status = match status_str.as_str() {
            "incomplete" => StudentFormAssignmentStatus::Incomplete,
            "in_progress" => StudentFormAssignmentStatus::InProgress,
            "completed" => StudentFormAssignmentStatus::Completed,
            "manually_uploaded" => StudentFormAssignmentStatus::ManuallyUploaded,
            "approved" => StudentFormAssignmentStatus::Approved,
            "rejected" => StudentFormAssignmentStatus::Rejected,
            _ => {
                println!("[WARN] StudentFormAssignmentDAO: Unknown status '{}', defaulting to Incomplete", status_str);
                StudentFormAssignmentStatus::Incomplete
            }
        };


        let assignment = StudentFormAssignment {
            id: row.try_get("id").map_err(|e| {
                println!("[ERROR] StudentFormAssignmentDAO: Failed to extract id: {}", e);
                AppError::Database(format!("Failed to extract id: {}", e))
            })?,
            school_id: row.try_get("school_id").map_err(|e| {
                println!("[ERROR] StudentFormAssignmentDAO: Failed to extract school_id: {}", e);
                AppError::Database(format!("Failed to extract school_id: {}", e))
            })?,
            enrollment_id: row.try_get("enrollment_id").map_err(|e| {
                println!("[ERROR] StudentFormAssignmentDAO: Failed to extract enrollment_id: {}", e);
                AppError::Database(format!("Failed to extract enrollment_id: {}", e))
            })?,
            child_id: row.try_get("child_id").map_err(|e| {
                println!("[ERROR] StudentFormAssignmentDAO: Failed to extract child_id: {}", e);
                AppError::Database(format!("Failed to extract child_id: {}", e))
            })?,
            form_template_id: row.try_get("form_template_id").map_err(|e| {
                println!("[ERROR] StudentFormAssignmentDAO: Failed to extract form_template_id: {}", e);
                AppError::Database(format!("Failed to extract form_template_id: {}", e))
            })?,
            assignment_source: row.try_get("assignment_source").map_err(|e| {
                println!("[ERROR] StudentFormAssignmentDAO: Failed to extract assignment_source: {}", e);
                AppError::Database(format!("Failed to extract assignment_source: {}", e))
            })?,
            status,
            is_required: row.try_get("is_required").map_err(|e| {
                println!("[ERROR] StudentFormAssignmentDAO: Failed to extract is_required: {}", e);
                AppError::Database(format!("Failed to extract is_required: {}", e))
            })?,
            assigned_at: {
                let naive_dt: NaiveDateTime = row.try_get("assigned_at").map_err(|e| {
                    println!("[ERROR] StudentFormAssignmentDAO: Failed to extract assigned_at: {}", e);
                    AppError::Database(format!("Failed to extract assigned_at: {}", e))
                })?;
                DateTime::from_naive_utc_and_offset(naive_dt, Utc)
            },
            updated_at: {
                let naive_dt_opt: Option<NaiveDateTime> = row.try_get("updated_at").map_err(|e| {
                    println!("[ERROR] StudentFormAssignmentDAO: Failed to extract updated_at: {}", e);
                    AppError::Database(format!("Failed to extract updated_at: {}", e))
                })?;
                naive_dt_opt.map(|dt| DateTime::from_naive_utc_and_offset(dt, Utc))
            },
            submission_source: row.try_get("submission_source").unwrap_or_else(|_| "digital".to_string()),
            manual_pdf_storage_key: row.try_get("manual_pdf_storage_key").ok().flatten(),
            manual_pdf_file_name: row.try_get("manual_pdf_file_name").ok().flatten(),
            manual_pdf_content_type: row.try_get("manual_pdf_content_type").ok().flatten(),
            manual_pdf_file_size_bytes: row.try_get("manual_pdf_file_size_bytes").ok().flatten(),
            manual_pdf_uploaded_at: {
                let naive_dt_opt: Option<NaiveDateTime> = row.try_get("manual_pdf_uploaded_at").ok().flatten();
                naive_dt_opt.map(|dt| DateTime::from_naive_utc_and_offset(dt, Utc))
            },
            manual_pdf_uploaded_by: row.try_get("manual_pdf_uploaded_by").ok().flatten(),
            form_academic_year: row.try_get("form_academic_year").ok().flatten(),
            approved_form_name: row.try_get("approved_form_name").ok().flatten(),
            is_secure: row.try_get("is_secure").unwrap_or(false),
        };

        Ok(assignment)
    }

    pub async fn update_approved_metadata(
        &self,
        id: Uuid,
        school_id: &str,
        form_academic_year: Option<&str>,
        approved_form_name: Option<&str>,
    ) -> Result<serde_json::Value, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(e.to_string()))?;

        let school_uuid = Uuid::parse_str(school_id)
            .map_err(|_| AppError::Validation("Invalid school_id".to_string()))?;

        let row = client.query_opt(
            r#"
            UPDATE student_form_assignments
            SET form_academic_year = COALESCE($3, form_academic_year),
                approved_form_name  = COALESCE($4, approved_form_name),
                updated_at          = NOW()
            WHERE id = $1 AND school_id = $2 AND status = 'approved'
            RETURNING id, form_academic_year, approved_form_name
            "#,
            &[&id, &school_uuid, &form_academic_year, &approved_form_name],
        )
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        match row {
            Some(r) => {
                let result_id: Uuid = r.get("id");
                let fay: Option<String> = r.try_get("form_academic_year").ok().flatten();
                let afn: Option<String> = r.try_get("approved_form_name").ok().flatten();
                Ok(serde_json::json!({
                    "id": result_id,
                    "form_academic_year": fay,
                    "approved_form_name": afn
                }))
            }
            None => Err(AppError::NotFound("Assignment not found or not in approved status".to_string())),
        }
    }

    pub async fn get_completed_assignments_for_zip(
        &self,
        enrollment_id: Uuid,
    ) -> Result<Vec<CompletedFormForZip>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(e.to_string()))?;

        let rows = client.query(
            r#"
            SELECT sfa.id, ft.form_name, sfa.recent_pdf_link,
                   sfa.submission_source, sfa.manual_pdf_storage_key
            FROM student_form_assignments sfa
            JOIN form_templates ft ON sfa.form_template_id = ft.id
            WHERE sfa.enrollment_id = $1
              AND sfa.status IN ('completed', 'approved')
              AND (sfa.recent_pdf_link IS NOT NULL OR sfa.manual_pdf_storage_key IS NOT NULL)
              AND (sfa.is_active = true OR sfa.is_active IS NULL)
            ORDER BY ft.form_name
            "#,
            &[&enrollment_id],
        )
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        let forms = rows.into_iter().map(|row| {
            CompletedFormForZip {
                assignment_id: row.get("id"),
                form_name: row.get("form_name"),
                recent_pdf_link: row.get("recent_pdf_link"),
                submission_source: row.get("submission_source"),
                manual_pdf_storage_key: row.get("manual_pdf_storage_key"),
            }
        }).collect();

        Ok(forms)
    }

    pub async fn get_enrollment_parent_id(
        &self,
        enrollment_id: Uuid,
    ) -> Result<(Uuid, String, String), AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(e.to_string()))?;

        let row = client.query_opt(
            r#"
            SELECT c.parent_id, c.first_name, c.last_name
            FROM enrollments e
            JOIN children c ON e.child_id = c.id
            WHERE e.id = $1
            "#,
            &[&enrollment_id],
        )
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        match row {
            Some(row) => {
                let parent_id: Uuid = row.get("parent_id");
                let first_name: String = row.get("first_name");
                let last_name: String = row.get("last_name");
                Ok((parent_id, first_name, last_name))
            }
            None => Err(AppError::NotFound("Enrollment".to_string())),
        }
    }

    // Validate that all form templates are active
    pub async fn validate_form_templates_active(
        &self,
        form_template_ids: &[Uuid],
    ) -> Result<(), AppError> {

        let client = self.pool.get().await
            .map_err(|e| AppError::Database(e.to_string()))?;

        // Query to check if all form templates exist and are active
        let query = r#"
            SELECT id FROM form_templates
            WHERE id = ANY($1) AND (is_active = true OR is_active IS NULL)
        "#;

        let rows = client.query(query, &[&form_template_ids])
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;

        let active_ids: Vec<Uuid> = rows.iter()
            .map(|row| row.get::<_, Uuid>(0))
            .collect();

        // Check if all requested IDs are active
        for &template_id in form_template_ids {
            if !active_ids.contains(&template_id) {
                println!("[ERROR] StudentFormAssignmentDAO: Form template {} is not active or does not exist", template_id);
                return Err(AppError::Validation(
                    format!("Form template {} is not active or does not exist", template_id)
                ));
            }
        }

        Ok(())
    }

    // Check for duplicate assignments (child_id + form_template_id combination)
    pub async fn check_duplicate_assignments(
        &self,
        school_id: Uuid,
        assignments: &[FormAssignment],
    ) -> Result<(), AppError> {

        let client = self.pool.get().await
            .map_err(|e| AppError::Database(e.to_string()))?;

        // For each assignment, check if active assignment already exists
        for assignment in assignments {
            let query = r#"
                SELECT id FROM student_form_assignments
                WHERE school_id = $1
                  AND child_id = $2
                  AND form_template_id = $3
                  AND (is_active = true OR is_active IS NULL)
            "#;

            let rows = client.query(
                query,
                &[&school_id, &assignment.child_id, &assignment.form_template_id]
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;

            if !rows.is_empty() {
                println!("[ERROR] StudentFormAssignmentDAO: Duplicate assignment found for child {} and form {}",
                         assignment.child_id, assignment.form_template_id);
                return Err(AppError::Conflict(
                    format!(
                        "Student {} already has form {} assigned",
                        assignment.child_id, assignment.form_template_id
                    )
                ));
            }
        }

        Ok(())
    }

    // Bulk create assignments in a transaction
    pub async fn bulk_create_assignments(
        &self,
        school_id: Uuid,
        assignments: Vec<FormAssignment>,
    ) -> Result<Vec<StudentFormAssignment>, AppError> {

        let mut client = self.pool.get().await
            .map_err(|e| AppError::Database(e.to_string()))?;

        // Start transaction
        let transaction = client.transaction().await
            .map_err(|e| AppError::Database(format!("Failed to start transaction: {}", e)))?;

        let mut created_assignments = Vec::new();
        let now = Utc::now().naive_utc();

        for assignment in assignments {
            let id = Uuid::new_v4();
            let is_required = assignment.is_required.unwrap_or(false);
            let status_str = "incomplete"; // Default status
            let assignment_source = "manual"; // Manual assignment source

            let row = transaction.query_one(
                r#"
                INSERT INTO student_form_assignments (
                    id, school_id, enrollment_id, child_id, form_template_id,
                    assignment_source, status, is_required, assigned_at
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
                RETURNING *
                "#,
                &[
                    &id,
                    &school_id,
                    &assignment.enrollment_id,
                    &assignment.child_id,
                    &assignment.form_template_id,
                    &assignment_source,
                    &status_str,
                    &is_required,
                    &now,
                ],
            )
            .await
            .map_err(|e| {
                println!("[ERROR] StudentFormAssignmentDAO: Failed to insert assignment: {}", e);
                AppError::Database(e.to_string())
            })?;

            let created = self.row_to_student_form_assignment(row)?;
            created_assignments.push(created);
        }

        // Commit transaction
        transaction.commit().await
            .map_err(|e| AppError::Database(format!("Failed to commit transaction: {}", e)))?;

        Ok(created_assignments)
    }

    /// Assign a form template to all active students in a school
    /// Skips students who already have the form assigned
    pub async fn assign_form_to_school_students(
        &self,
        school_id: Uuid,
        form_template_id: Uuid,
        is_required: bool,
    ) -> Result<(Vec<StudentFormAssignment>, i64, i64), AppError> {

        let mut client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        // Start transaction
        let transaction = client.transaction().await
            .map_err(|e| AppError::Database(format!("Failed to start transaction: {}", e)))?;

        // First, get count of total active students
        let total_count_query = r#"
            SELECT COUNT(DISTINCT e.id) as total
            FROM enrollments e
            JOIN children c ON e.child_id = c.id
            WHERE e.school_id = $1
              AND (e.is_active = true OR e.is_active IS NULL)
              AND (c.status = 'active' OR c.status IS NULL)
        "#;

        let total_row = transaction.query_one(total_count_query, &[&school_id])
            .await
            .map_err(|e| {
                println!("[ERROR] StudentFormAssignmentDAO: Failed to count total students: {}", e);
                AppError::Database(e.to_string())
            })?;

        let total_active_students: i64 = total_row.get("total");

        // Get count of students already assigned
        let already_assigned_query = r#"
            SELECT COUNT(DISTINCT sfa.child_id) as already_assigned
            FROM student_form_assignments sfa
            WHERE sfa.school_id = $1
              AND sfa.form_template_id = $2
              AND (sfa.is_active = true OR sfa.is_active IS NULL)
        "#;

        let already_assigned_row = transaction.query_one(already_assigned_query, &[&school_id, &form_template_id])
            .await
            .map_err(|e| {
                println!("[ERROR] StudentFormAssignmentDAO: Failed to count already assigned: {}", e);
                AppError::Database(e.to_string())
            })?;

        let students_already_assigned: i64 = already_assigned_row.get("already_assigned");

        // Get all active enrollments that don't have this form assigned yet
        let query = r#"
            SELECT DISTINCT
                e.id as enrollment_id,
                e.child_id,
                e.school_id
            FROM enrollments e
            JOIN children c ON e.child_id = c.id
            WHERE e.school_id = $1
              AND (e.is_active = true OR e.is_active IS NULL)
              AND (c.status = 'active' OR c.status IS NULL)
              AND NOT EXISTS (
                SELECT 1 FROM student_form_assignments sfa
                WHERE sfa.school_id = $1
                  AND sfa.child_id = e.child_id
                  AND sfa.form_template_id = $2
                  AND (sfa.is_active = true OR sfa.is_active IS NULL)
              )
        "#;

        let rows = transaction.query(query, &[&school_id, &form_template_id])
            .await
            .map_err(|e| {
                println!("[ERROR] StudentFormAssignmentDAO: Failed to fetch active enrollments: {}", e);
                AppError::Database(e.to_string())
            })?;


        // Create assignments for each student
        let mut created_assignments = Vec::new();
        let assignment_source = "school_default";
        let status_str = "incomplete";
        let now = Utc::now().naive_utc();

        for row in rows {
            let enrollment_id: Uuid = row.get("enrollment_id");
            let child_id: Uuid = row.get("child_id");
            let row_school_id: Uuid = row.get("school_id");

            let id = Uuid::new_v4();

            let insert_query = r#"
                INSERT INTO student_form_assignments (
                    id, school_id, enrollment_id, child_id, form_template_id,
                    assignment_source, status, is_required, assigned_at
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
                RETURNING
                    id, school_id, enrollment_id, child_id, form_template_id,
                    assignment_source, status, is_required, assigned_at,
                    updated_at
            "#;

            let created_row = transaction.query_one(
                insert_query,
                &[
                    &id,
                    &row_school_id,
                    &enrollment_id,
                    &child_id,
                    &form_template_id,
                    &assignment_source,
                    &status_str,
                    &is_required,
                    &now,
                ],
            )
            .await
            .map_err(|e| {
                println!("[ERROR] StudentFormAssignmentDAO: Failed to insert assignment for child {}: {}", child_id, e);
                AppError::Database(e.to_string())
            })?;

            let created = self.row_to_student_form_assignment(created_row)?;
            created_assignments.push(created);
        }

        // Commit transaction
        transaction.commit().await
            .map_err(|e| AppError::Database(format!("Failed to commit transaction: {}", e)))?;


        Ok((created_assignments, total_active_students, students_already_assigned))
    }

    /// Assign a form template to all active students in a specific class
    /// Skips students who already have the form assigned
    pub async fn assign_form_to_class_students(
        &self,
        school_id: Uuid,
        class_id: Uuid,
        form_template_id: Uuid,
        is_required: bool,
    ) -> Result<(Vec<StudentFormAssignment>, i64, i64), AppError> {

        let mut client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        let transaction = client.transaction().await
            .map_err(|e| AppError::Database(format!("Failed to start transaction: {}", e)))?;

        // Total active students in class
        let total_count_query = r#"
            SELECT COUNT(DISTINCT e.id) as total
            FROM enrollments e
            JOIN children c ON e.child_id = c.id
            WHERE e.school_id = $1 AND e.classroom_id = $2
              AND (e.is_active = true OR e.is_active IS NULL)
              AND (c.status = 'active' OR c.status IS NULL)
        "#;

        let total_row = transaction.query_one(total_count_query, &[&school_id, &class_id])
            .await
            .map_err(|e| {
                println!("[ERROR] StudentFormAssignmentDAO: Failed to count total students in class: {}", e);
                AppError::Database(e.to_string())
            })?;

        let total_active_students: i64 = total_row.get("total");

        // Already assigned in class
        let already_assigned_query = r#"
            SELECT COUNT(DISTINCT sfa.child_id) as already_assigned
            FROM student_form_assignments sfa
            JOIN enrollments e ON sfa.enrollment_id = e.id
            WHERE sfa.school_id = $1 AND e.classroom_id = $2
              AND sfa.form_template_id = $3
              AND (sfa.is_active = true OR sfa.is_active IS NULL)
        "#;

        let already_assigned_row = transaction.query_one(already_assigned_query, &[&school_id, &class_id, &form_template_id])
            .await
            .map_err(|e| {
                println!("[ERROR] StudentFormAssignmentDAO: Failed to count already assigned in class: {}", e);
                AppError::Database(e.to_string())
            })?;

        let students_already_assigned: i64 = already_assigned_row.get("already_assigned");

        // Eligible students (not yet assigned) in this class
        let query = r#"
            SELECT DISTINCT
                e.id as enrollment_id,
                e.child_id,
                e.school_id
            FROM enrollments e
            JOIN children c ON e.child_id = c.id
            WHERE e.school_id = $1 AND e.classroom_id = $2
              AND (e.is_active = true OR e.is_active IS NULL)
              AND (c.status = 'active' OR c.status IS NULL)
              AND NOT EXISTS (
                SELECT 1 FROM student_form_assignments sfa
                WHERE sfa.school_id = $1
                  AND sfa.child_id = e.child_id
                  AND sfa.form_template_id = $3
                  AND (sfa.is_active = true OR sfa.is_active IS NULL)
              )
        "#;

        let rows = transaction.query(query, &[&school_id, &class_id, &form_template_id])
            .await
            .map_err(|e| {
                println!("[ERROR] StudentFormAssignmentDAO: Failed to fetch eligible enrollments in class: {}", e);
                AppError::Database(e.to_string())
            })?;


        let mut created_assignments = Vec::new();
        let assignment_source = "class_override";
        let status_str = "incomplete";
        let now = Utc::now().naive_utc();

        for row in rows {
            let enrollment_id: Uuid = row.get("enrollment_id");
            let child_id: Uuid = row.get("child_id");
            let row_school_id: Uuid = row.get("school_id");

            let id = Uuid::new_v4();

            let insert_query = r#"
                INSERT INTO student_form_assignments (
                    id, school_id, enrollment_id, child_id, form_template_id,
                    assignment_source, status, is_required, assigned_at
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
                RETURNING
                    id, school_id, enrollment_id, child_id, form_template_id,
                    assignment_source, status, is_required, assigned_at,
                    updated_at
            "#;

            let created_row = transaction.query_one(
                insert_query,
                &[
                    &id,
                    &row_school_id,
                    &enrollment_id,
                    &child_id,
                    &form_template_id,
                    &assignment_source,
                    &status_str,
                    &is_required,
                    &now,
                ],
            )
            .await
            .map_err(|e| {
                println!("[ERROR] StudentFormAssignmentDAO: Failed to insert class assignment for child {}: {}", child_id, e);
                AppError::Database(e.to_string())
            })?;

            let created = self.row_to_student_form_assignment(created_row)?;
            created_assignments.push(created);
        }

        transaction.commit().await
            .map_err(|e| AppError::Database(format!("Failed to commit transaction: {}", e)))?;


        Ok((created_assignments, total_active_students, students_already_assigned))
    }

    /// Returns the data needed to render a "Form Assigned" notification email
    /// for a given freshly created assignment. See docs/EMAIL_NOTIFICATIONS.md.
    pub async fn get_assignment_notification_context(
        &self,
        assignment_id: Uuid,
    ) -> Result<AssignmentNotificationContext, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;
        let row = client
            .query_one(
                r#"
                SELECT
                    sfa.school_id AS school_id,
                    p.id AS parent_id,
                    p.first_name AS parent_first_name,
                    p.last_name AS parent_last_name,
                    p.email AS parent_email,
                    sp.id AS secondary_parent_id,
                    sp.email AS secondary_parent_email,
                    c.first_name AS child_first_name,
                    c.last_name AS child_last_name,
                    ft.form_name AS form_name,
                    ft.due_date AS due_date,
                    sfa.is_required AS is_required,
                    s.name AS school_name,
                    cl.name AS classroom_name
                FROM student_form_assignments sfa
                INNER JOIN children c ON c.id = sfa.child_id
                INNER JOIN users p ON p.id = c.parent_id
                LEFT JOIN users sp ON sp.id = c.secondary_parent_id
                INNER JOIN form_templates ft ON ft.id = sfa.form_template_id
                INNER JOIN schools s ON s.id = sfa.school_id
                LEFT JOIN enrollments e ON e.id = sfa.enrollment_id
                LEFT JOIN classrooms cl ON cl.id = e.classroom_id
                WHERE sfa.id = $1
                "#,
                &[&assignment_id],
            )
            .await
            .map_err(|e| AppError::Database(format!("Failed to fetch assignment context: {}", e)))?;

        let child_first: String = row.get("child_first_name");
        let child_last: String = row.get("child_last_name");

        Ok(AssignmentNotificationContext {
            parent_id: row.get("parent_id"),
            secondary_parent_id: row.get("secondary_parent_id"),
            school_id: row.get("school_id"),
            parent_first_name: row.get("parent_first_name"),
            parent_last_name: row.get("parent_last_name"),
            parent_email: row.get("parent_email"),
            secondary_parent_email: row.get("secondary_parent_email"),
            child_full_name: format!("{} {}", child_first, child_last),
            form_name: row.get("form_name"),
            school_name: row.get("school_name"),
            classroom_name: row.get("classroom_name"),
            is_required: row.get("is_required"),
            due_date: row.get("due_date"),
        })
    }

    /// Returns the data needed to render a Form Approved / Form Rejected
    /// notification email for a given assignment + reviewer. See
    /// docs/EMAIL_NOTIFICATIONS.md.
    pub async fn get_review_notification_context(
        &self,
        assignment_id: Uuid,
        reviewer_id: Uuid,
    ) -> Result<ReviewNotificationContext, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;
        let row = client
            .query_one(
                r#"
                SELECT
                    sfa.school_id AS school_id,
                    sfa.child_id AS child_id,
                    p.id AS parent_id,
                    p.first_name AS parent_first_name,
                    p.last_name AS parent_last_name,
                    p.email AS parent_email,
                    sp.id AS secondary_parent_id,
                    sp.email AS secondary_parent_email,
                    c.first_name AS child_first_name,
                    c.last_name AS child_last_name,
                    ft.form_name AS form_name,
                    reviewer.first_name AS reviewer_first_name,
                    reviewer.last_name AS reviewer_last_name
                FROM student_form_assignments sfa
                INNER JOIN children c ON c.id = sfa.child_id
                INNER JOIN users p ON p.id = c.parent_id
                LEFT JOIN users sp ON sp.id = c.secondary_parent_id
                INNER JOIN form_templates ft ON ft.id = sfa.form_template_id
                LEFT JOIN users reviewer ON reviewer.id = $2
                WHERE sfa.id = $1
                "#,
                &[&assignment_id, &reviewer_id],
            )
            .await
            .map_err(|e| AppError::Database(format!("Failed to fetch review context: {}", e)))?;

        let child_first: String = row.get("child_first_name");
        let child_last: String = row.get("child_last_name");

        Ok(ReviewNotificationContext {
            parent_id: row.get("parent_id"),
            secondary_parent_id: row.get("secondary_parent_id"),
            school_id: row.get("school_id"),
            child_id: row.get("child_id"),
            parent_first_name: row.get("parent_first_name"),
            parent_last_name: row.get("parent_last_name"),
            parent_email: row.get("parent_email"),
            secondary_parent_email: row.get("secondary_parent_email"),
            child_full_name: format!("{} {}", child_first, child_last),
            form_name: row.get("form_name"),
            reviewer_first_name: row
                .try_get::<_, Option<String>>("reviewer_first_name")
                .ok()
                .flatten()
                .unwrap_or_else(|| "Goddard School".to_string()),
            reviewer_last_name: row
                .try_get::<_, Option<String>>("reviewer_last_name")
                .ok()
                .flatten()
                .unwrap_or_else(|| "Admin".to_string()),
        })
    }

    pub async fn complete_manual_pdf_upload(
        &self,
        assignment_id: Uuid,
        school_id: Uuid,
        storage_key: &str,
        file_name: &str,
        content_type: &str,
        file_size_bytes: i64,
        uploaded_by: &str,
        approved_by: Uuid,
        reason: Option<String>,
        form_academic_year: Option<&str>,
        approved_form_name: Option<&str>,
    ) -> Result<StudentFormAssignment, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(e.to_string()))?;

        let now = Utc::now().naive_utc();

        // Build the update notes if there's a reason (for replacement)
        let mut update_notes = String::new();
        if let Some(r) = reason {
            if !r.trim().is_empty() {
                update_notes = format!("[REPLACED] {}", r);
            }
        }

        // Fetch current notes to potentially append to them
        let current_notes_row = if !update_notes.is_empty() {
            client.query_opt(
                "SELECT notes FROM student_form_assignments WHERE id = $1",
                &[&assignment_id],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?
        } else {
            None
        };

        let final_notes: Option<String> = if !update_notes.is_empty() {
            let current: Option<String> = current_notes_row
                .and_then(|row| row.try_get("notes").ok())
                .flatten();
            match current {
                Some(existing) => Some(format!("{}\n\n{}", existing, update_notes)),
                None => Some(update_notes),
            }
        } else {
            None
        };

        let row = client.query_one(
            r#"
            UPDATE student_form_assignments
            SET status = 'approved',
                manual_pdf_storage_key = $3,
                manual_pdf_file_name = $4,
                manual_pdf_content_type = $5,
                manual_pdf_file_size_bytes = $6,
                manual_pdf_uploaded_at = $7,
                manual_pdf_uploaded_by = $8,
                submission_source = 'manual_upload',
                approved_by = $9,
                approved_on = $7,
                notes = COALESCE($10, notes),
                form_academic_year = COALESCE($11, form_academic_year),
                approved_form_name = COALESCE($12, approved_form_name),
                updated_at = $7
            WHERE id = $1 AND school_id = $2
            RETURNING *
            "#,
            &[
                &assignment_id,
                &school_id,
                &storage_key,
                &file_name,
                &content_type,
                &file_size_bytes,
                &now,
                &uploaded_by,
                &approved_by,
                &final_notes,
                &form_academic_year,
                &approved_form_name,
            ],
        )
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        self.row_to_student_form_assignment(row)
    }

    pub async fn get_manual_pdf_storage_key(
        &self,
        assignment_id: Uuid,
        school_id: Uuid,
    ) -> Result<Option<String>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(e.to_string()))?;

        let row = client.query_opt(
            r#"
            SELECT manual_pdf_storage_key
            FROM student_form_assignments
            WHERE id = $1 AND school_id = $2
            "#,
            &[&assignment_id, &school_id],
        )
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(row.and_then(|r| r.try_get("manual_pdf_storage_key").ok()))
    }

    pub async fn remove_manual_pdf(
        &self,
        assignment_id: Uuid,
        school_id: Uuid,
    ) -> Result<StudentFormAssignment, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(e.to_string()))?;

        let now = Utc::now().naive_utc();

        let row = client.query_one(
            r#"
            UPDATE student_form_assignments
            SET status = 'incomplete',
                manual_pdf_storage_key = NULL,
                manual_pdf_file_name = NULL,
                manual_pdf_content_type = NULL,
                manual_pdf_file_size_bytes = NULL,
                manual_pdf_uploaded_at = NULL,
                manual_pdf_uploaded_by = NULL,
                submission_source = 'digital',
                approved_by = NULL,
                approved_on = NULL,
                updated_at = $3
            WHERE id = $1 AND school_id = $2
            RETURNING *
            "#,
            &[&assignment_id, &school_id, &now],
        )
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        self.row_to_student_form_assignment(row)
    }

    pub async fn list_by_template(&self, q: &ListByTemplateQuery, is_elevated: bool) -> Result<Vec<FormAssignmentDetailItem>, crate::error::AppError> {
        let client = self.pool.get().await.map_err(|e| crate::error::AppError::Database(e.to_string()))?;
        let rows = client.query(
            r#"
            SELECT sfa.id, sfa.child_id, sfa.form_template_id, ft.form_name,
                   sfa.status::text,
                   c.first_name || ' ' || c.last_name AS student_name,
                   c.parent_id,
                   parent.first_name || ' ' || parent.last_name AS parent_name,
                   parent.email AS parent_email,
                   cl.name AS classroom_name,
                   sfa.assigned_at,
                   sfa.is_secure
            FROM student_form_assignments sfa
            JOIN form_templates ft ON ft.id = sfa.form_template_id
            JOIN children c ON c.id = sfa.child_id
            JOIN users parent ON parent.id = c.parent_id
            LEFT JOIN enrollments e ON e.id = sfa.enrollment_id
            LEFT JOIN classrooms cl ON cl.id = e.classroom_id
            WHERE sfa.school_id = $1
              AND ($2::uuid IS NULL OR sfa.form_template_id = $2)
              AND ($3::text IS NULL OR sfa.status::text = $3)
              AND ($4::text IS NULL OR (c.first_name || ' ' || c.last_name) ILIKE '%' || $4 || '%')
              AND (sfa.is_active = true OR sfa.is_active IS NULL)
              AND (sfa.is_secure = false OR $5 = true)
            ORDER BY sfa.assigned_at DESC
            "#,
            &[&q.school_id, &q.form_template_id, &q.status, &q.search, &is_elevated],
        ).await.map_err(|e| crate::error::AppError::Database(e.to_string()))?;
        Ok(rows.iter().map(|row| FormAssignmentDetailItem {
            id: row.get("id"),
            child_id: row.get("child_id"),
            form_template_id: row.get("form_template_id"),
            form_name: row.get("form_name"),
            status: row.get("status"),
            student_name: row.get("student_name"),
            parent_id: row.get("parent_id"),
            parent_name: row.get("parent_name"),
            parent_email: row.get("parent_email"),
            classroom_name: row.get("classroom_name"),
            assigned_at: row.get("assigned_at"),
            is_secure: row.try_get("is_secure").unwrap_or(false),
        }).collect())
    }

    pub async fn update_secure(&self, id: Uuid, school_id: Uuid, is_secure: bool, secured_by: Option<Uuid>) -> Result<bool, crate::error::AppError> {
        let client = self.pool.get().await.map_err(|e| crate::error::AppError::Database(e.to_string()))?;
        let secured_by_val: Option<Uuid> = if is_secure { secured_by } else { None };
        let row = client.query_one(
            "UPDATE student_form_assignments SET is_secure = $1, secured_by = CASE WHEN $1 THEN $4::uuid ELSE NULL::uuid END, secured_at = CASE WHEN $1 THEN NOW() ELSE NULL END WHERE id = $2 AND school_id = $3 RETURNING is_secure",
            &[&is_secure, &id, &school_id, &secured_by_val],
        ).await.map_err(|_| crate::error::AppError::NotFound(format!("Assignment {} not found", id)))?;
        Ok(row.get("is_secure"))
    }

    pub async fn get_assignment_is_secure(&self, id: Uuid, school_id: Uuid) -> Result<bool, crate::error::AppError> {
        let client = self.pool.get().await.map_err(|e| crate::error::AppError::Database(e.to_string()))?;
        let row = client.query_opt(
            "SELECT is_secure FROM student_form_assignments WHERE id = $1 AND school_id = $2",
            &[&id, &school_id],
        ).await.map_err(|e| crate::error::AppError::Database(e.to_string()))?;
        Ok(row.map(|r| r.try_get::<_, bool>("is_secure").unwrap_or(false)).unwrap_or(false))
    }

    pub async fn get_assignment_user_id(&self, id: Uuid, school_id: Uuid) -> Result<Option<(Uuid, Option<Uuid>)>, crate::error::AppError> {
        let client = self.pool.get().await.map_err(|e| crate::error::AppError::Database(e.to_string()))?;
        let row = client.query_opt(
            "SELECT ch.parent_id, ch.secondary_parent_id FROM student_form_assignments sfa JOIN children ch ON ch.id = sfa.child_id WHERE sfa.id = $1 AND sfa.school_id = $2 LIMIT 1",
            &[&id, &school_id],
        ).await.map_err(|e| crate::error::AppError::Database(e.to_string()))?;
        Ok(row.and_then(|r| {
            let parent_id = r.try_get::<_, Uuid>("parent_id").ok()?;
            let secondary_parent_id = r.try_get::<_, Option<Uuid>>("secondary_parent_id").ok().flatten();
            Some((parent_id, secondary_parent_id))
        }))
    }

    pub async fn bulk_update_secure(&self, assignment_ids: &[Uuid], school_id: Uuid, is_secure: bool, secured_by: Option<Uuid>) -> Result<u64, crate::error::AppError> {
        let client = self.pool.get().await.map_err(|e| crate::error::AppError::Database(e.to_string()))?;
        let secured_by_val: Option<Uuid> = if is_secure { secured_by } else { None };
        let n = client.execute(
            "UPDATE student_form_assignments SET is_secure = $1, secured_by = CASE WHEN $1 THEN $4::uuid ELSE NULL::uuid END, secured_at = CASE WHEN $1 THEN NOW() ELSE NULL END WHERE id = ANY($2) AND school_id = $3",
            &[&is_secure, &assignment_ids, &school_id, &secured_by_val],
        ).await.map_err(|e| crate::error::AppError::Database(e.to_string()))?;
        Ok(n)
    }

    pub async fn bulk_review_student_form_assignments(
        &self,
        request: &crate::models::student_form_assignment_review::BulkReviewStudentFormAssignmentRequest,
        approved_by: uuid::Uuid,
        is_elevated: bool,
    ) -> Result<u64, crate::error::AppError> {
        let status_str = match request.status {
            StudentFormAssignmentStatus::Approved => "approved",
            StudentFormAssignmentStatus::Rejected => "rejected",
            _ => return Err(crate::error::AppError::Validation("Review status must be 'approved' or 'rejected'".to_string())),
        };
        let client = self.pool.get().await.map_err(|e| crate::error::AppError::Database(e.to_string()))?;
        let now = chrono::Utc::now().naive_utc();
        let sql_approve =
            "UPDATE student_form_assignments \
             SET status=$1, notes=$2, approved_by=$3, approved_on=$4, updated_at=$4, \
                 form_academic_year=COALESCE($6,form_academic_year), \
                 approved_form_name=\
                     (SELECT ft.form_name FROM form_templates ft \
                      WHERE ft.id=student_form_assignments.form_template_id LIMIT 1) \
                     || ' - ' \
                     || COALESCE(\
                         (SELECT c.first_name || ' ' || c.last_name FROM children c \
                          WHERE c.id=student_form_assignments.child_id LIMIT 1), \
                         'Unknown'\
                     ) \
                     || CASE WHEN $6 IS NOT NULL THEN ' - ' || $6::text ELSE '' END \
             WHERE id=ANY($5) AND school_id=$7 AND status <> 'incomplete' AND (is_secure = false OR $8 = true)";
        let sql_reject =
            "UPDATE student_form_assignments \
             SET status=$1, notes=$2, approved_by=$3, approved_on=$4, updated_at=$4, \
                 form_academic_year=COALESCE($6,form_academic_year) \
             WHERE id=ANY($5) AND school_id=$7 AND status <> 'incomplete' AND (is_secure = false OR $8 = true)";
        let sql = if status_str == "approved" { sql_approve } else { sql_reject };
        let n = client.execute(sql,
            &[&status_str, &request.notes, &approved_by, &now,
              &request.assignment_ids, &request.form_academic_year,
              &request.school_id, &is_elevated],
        ).await.map_err(|e| crate::error::AppError::Database(e.to_string()))?;
        Ok(n)
    }

    pub async fn bulk_delete_student_form_assignments(
        &self,
        request: &crate::models::student_form_assignment_review::BulkDeleteStudentFormAssignmentRequest,
    ) -> Result<u64, crate::error::AppError> {
        let mut client = self.pool.get().await.map_err(|e| crate::error::AppError::Database(e.to_string()))?;
        let transaction = client.transaction().await
            .map_err(|e| AppError::Database(format!("Failed to start transaction: {}", e)))?;

        // Delete dependent form_submissions first to satisfy the FK constraint
        transaction.execute(
            "DELETE FROM form_submissions WHERE student_form_assignment_id = ANY($1)",
            &[&request.assignment_ids],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        let n = transaction.execute(
            "DELETE FROM student_form_assignments WHERE id = ANY($1) AND school_id = $2",
            &[&request.assignment_ids, &request.school_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        transaction.commit().await
            .map_err(|e| AppError::Database(format!("Failed to commit transaction: {}", e)))?;

        Ok(n)
    }

    pub async fn has_any_secure(&self, assignment_ids: &[Uuid]) -> Result<bool, crate::error::AppError> {
        let client = self.pool.get().await.map_err(|e| crate::error::AppError::Database(e.to_string()))?;
        let row = client.query_opt(
            "SELECT 1 FROM student_form_assignments WHERE id = ANY($1) AND is_secure = true LIMIT 1",
            &[&assignment_ids],
        ).await.map_err(|e| crate::error::AppError::Database(e.to_string()))?;
        Ok(row.is_some())
    }
}
