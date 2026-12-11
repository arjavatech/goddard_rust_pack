use deadpool_postgres::Pool;
use uuid::Uuid;
use crate::models::vendor::VendorFormSubmission;
use crate::error::error_types::AppError;

#[derive(Clone)]
pub struct VendorFormSubmissionDao {
    pool: Pool,
}

impl VendorFormSubmissionDao {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }

    fn row_to_submission(row: &tokio_postgres::Row) -> VendorFormSubmission {
        VendorFormSubmission {
            id: row.get("id"),
            school_id: row.get("school_id"),
            vendor_id: row.get("vendor_id"),
            vendor_form_assignment_id: row.get("vendor_form_assignment_id"),
            vendor_form_template_id: row.get("vendor_form_template_id"),
            fillout_submission_id: row.get("fillout_submission_id"),
            form_data: row.get("form_data"),
            metadata: row.get("metadata"),
            status: row.get("status"),
            revision_number: row.get("revision_number"),
            edit_link: row.get("edit_link"),
            pdf_link: row.get("pdf_link"),
            submitted_at: row.get("submitted_at"),
            created_at: row.get("created_at"),
        }
    }

    pub async fn upsert_submission(
        &self,
        school_id: Uuid,
        vendor_id: Option<Uuid>,
        assignment_id: Uuid,
        template_id: Uuid,
        fillout_submission_id: &str,
        form_data: Option<&serde_json::Value>,
        metadata: Option<&serde_json::Value>,
        edit_link: Option<&str>,
        pdf_link: Option<&str>,
        source_submitted_at: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Result<VendorFormSubmission, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;
        let source_submitted_at = source_submitted_at.unwrap_or_else(chrono::Utc::now);
        let submitted_at: chrono::NaiveDateTime = client.query_one(
            "SELECT to_school_local_time($1, $2)", &[&school_id, &source_submitted_at],
        ).await.map_err(|e| AppError::Database(format!("Failed to resolve school-local submission time: {}", e)))?.get(0);

        let row = client.query_one(
            "INSERT INTO vendor_form_submissions
             (id, school_id, vendor_id, vendor_form_assignment_id, vendor_form_template_id,
              fillout_submission_id, form_data, metadata, status, edit_link, pdf_link,
              submitted_at, is_active, created_at, updated_at)
             VALUES (gen_random_uuid(), $1, $2, $3, $4, $5, $6, $7, 'completed', $8, $9, $10, true, NOW(), NOW())
             ON CONFLICT (fillout_submission_id) DO UPDATE SET
               form_data = EXCLUDED.form_data, metadata = EXCLUDED.metadata,
               edit_link = COALESCE(EXCLUDED.edit_link, vendor_form_submissions.edit_link),
               pdf_link = COALESCE(EXCLUDED.pdf_link, vendor_form_submissions.pdf_link),
               revision_number = vendor_form_submissions.revision_number + 1,
               updated_at = NOW()
             RETURNING id, school_id, vendor_id, vendor_form_assignment_id, vendor_form_template_id,
                       fillout_submission_id, form_data, metadata, status, revision_number,
                       edit_link, pdf_link, submitted_at, created_at",
            &[&school_id, &vendor_id, &assignment_id, &template_id,
              &fillout_submission_id, &form_data, &metadata, &edit_link, &pdf_link, &submitted_at],
        ).await.map_err(|e| AppError::Database(format!("Failed to upsert vendor form submission: {}", e)))?;

        Ok(Self::row_to_submission(&row))
    }

    pub async fn get_submission_by_assignment(&self, assignment_id: Uuid) -> Result<Option<VendorFormSubmission>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT id, school_id, vendor_id, vendor_form_assignment_id, vendor_form_template_id,
                    fillout_submission_id, form_data, metadata, status, revision_number,
                    edit_link, pdf_link, submitted_at, created_at
             FROM vendor_form_submissions WHERE vendor_form_assignment_id = $1
             ORDER BY revision_number DESC LIMIT 1",
            &[&assignment_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch submission: {}", e)))?;

        Ok(row.map(|r| Self::row_to_submission(&r)))
    }

    pub async fn get_submissions_by_vendor(&self, vendor_id: Uuid) -> Result<Vec<VendorFormSubmission>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let rows = client.query(
            "SELECT id, school_id, vendor_id, vendor_form_assignment_id, vendor_form_template_id,
                    fillout_submission_id, form_data, metadata, status, revision_number,
                    edit_link, pdf_link, submitted_at, created_at
             FROM vendor_form_submissions WHERE vendor_id = $1
             ORDER BY created_at DESC",
            &[&vendor_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch submissions by vendor: {}", e)))?;

        Ok(rows.iter().map(Self::row_to_submission).collect())
    }
}
