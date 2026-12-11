use deadpool_postgres::Pool;
use serde_json::Value;
use uuid::Uuid;

use crate::error::{ApiResult, AppError};
use crate::models::vendor::VendorOfferLetter;
use chrono::NaiveDateTime;

#[derive(Clone)]
pub struct VendorOfferLetterDao {
    pool: Pool,
}

impl VendorOfferLetterDao {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }

    fn row_to_vendor_offer_letter(row: &tokio_postgres::Row) -> VendorOfferLetter {
        VendorOfferLetter {
            id: row.get("id"),
            school_id: row.get("school_id"),
            vendor_id: row.get("vendor_id"),
            first_name: row.get("first_name"),
            last_name: row.get("last_name"),
            email: row.get("email"),
            phone: row.get("phone"),
            custom_fields: row.get("custom_fields"),
            fillout_form_id: row.get("fillout_form_id"),
            fillout_submission_id: row.get("fillout_submission_id"),
            fillout_edit_link: row.get("fillout_edit_link"),
            fillout_pdf_link: row.get("fillout_pdf_link"),
            form_data: row.get("form_data"),
            prefill_url: row.get("prefill_url"),
            status: row.get("status"),
            vendor_responded_at: row.get("vendor_responded_at"),
            vendor_rejection_reason: row.get("vendor_rejection_reason"),
            reviewed_by: row.get("reviewed_by"),
            admin_reviewed_at: row.get("admin_reviewed_at"),
            admin_rejection_reason: row.get("admin_rejection_reason"),
            sent_at: row.get("sent_at"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            is_current: row.try_get("is_current").unwrap_or(true),
            vendor_submitted_at: row.try_get("vendor_submitted_at").unwrap_or(None),
            is_manually_uploaded: row.try_get("is_manually_uploaded").unwrap_or(false),
            manually_uploaded_pdf_url: row.try_get("manually_uploaded_pdf_url").unwrap_or(None),
            role: row.try_get("role").unwrap_or_else(|_| "vendor".to_string()),
        }
    }

    pub async fn create(
        &self,
        school_id: Uuid,
        vendor_id: Uuid,
        first_name: &str,
        last_name: &str,
        email: &str,
        phone: Option<&str>,
        fillout_form_id: Option<&str>,
        custom_fields: Option<&Value>,
    ) -> ApiResult<VendorOfferLetter> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let _ = client.execute(
            "UPDATE vendor_offer_letters SET is_current = FALSE WHERE vendor_id = $1 AND school_id = $2 AND status = 'approved'",
            &[&vendor_id, &school_id],
        ).await;

        let row = client.query_one(
            "INSERT INTO vendor_offer_letters (school_id, vendor_id, first_name, last_name, email, phone,
                                               fillout_form_id, custom_fields, role, status, is_current, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8,
               COALESCE(
                 (SELECT CASE WHEN u.role IN ('Admin', 'SuperAdmin', 'Owner') THEN 'admin' ELSE 'vendor' END
                  FROM vendors v JOIN users u ON u.id = v.user_id WHERE v.id = $2 LIMIT 1),
                 'vendor'
               ),
               'draft', TRUE, NOW())
             RETURNING *",
            &[&school_id, &vendor_id, &first_name, &last_name, &email, &phone,
              &fillout_form_id, &custom_fields],
        ).await.map_err(|e| AppError::Database(format!("Failed to create vendor offer letter: {}", e)))?;

        Ok(Self::row_to_vendor_offer_letter(&row))
    }

    pub async fn get_by_vendor_id(&self, vendor_id: Uuid, school_id: Uuid) -> ApiResult<Option<VendorOfferLetter>> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT * FROM vendor_offer_letters WHERE vendor_id = $1 AND school_id = $2 AND is_current = TRUE",
            &[&vendor_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch vendor offer letter: {}", e)))?;

        Ok(row.map(|r| Self::row_to_vendor_offer_letter(&r)))
    }

    pub async fn get_by_user_id(&self, user_id: Uuid, school_id: Uuid) -> ApiResult<Option<VendorOfferLetter>> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT vl.* FROM vendor_offer_letters vl
             JOIN vendors v ON vl.vendor_id = v.id
             WHERE v.user_id = $1 AND vl.school_id = $2 AND vl.is_current = TRUE",
            &[&user_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch vendor offer letter by user: {}", e)))?;

        Ok(row.map(|r| Self::row_to_vendor_offer_letter(&r)))
    }

    pub async fn get_by_id(&self, id: Uuid, school_id: Uuid) -> ApiResult<Option<VendorOfferLetter>> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT * FROM vendor_offer_letters WHERE id = $1 AND school_id = $2",
            &[&id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch vendor offer letter: {}", e)))?;

        Ok(row.map(|r| Self::row_to_vendor_offer_letter(&r)))
    }

    pub async fn get_by_id_no_school(&self, id: Uuid) -> ApiResult<Option<VendorOfferLetter>> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT * FROM vendor_offer_letters WHERE id = $1",
            &[&id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch vendor offer letter: {}", e)))?;

        Ok(row.map(|r| Self::row_to_vendor_offer_letter(&r)))
    }

    pub async fn update(
        &self,
        vendor_id: Uuid,
        school_id: Uuid,
        first_name: Option<&str>,
        last_name: Option<&str>,
        phone: Option<&str>,
        fillout_form_id: Option<&str>,
        custom_fields: Option<&Value>,
    ) -> ApiResult<VendorOfferLetter> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_one(
            "UPDATE vendor_offer_letters
             SET first_name = COALESCE($3, first_name),
                 last_name = COALESCE($4, last_name),
                 phone = COALESCE($5, phone),
                 fillout_form_id = COALESCE($6, fillout_form_id),
                 custom_fields = COALESCE($7, custom_fields),
                 updated_at = NOW()
             WHERE vendor_id = $1 AND school_id = $2 AND is_current = TRUE
             RETURNING *",
            &[&vendor_id, &school_id, &first_name, &last_name, &phone,
              &fillout_form_id, &custom_fields],
        ).await.map_err(|e| AppError::Database(format!("Failed to update vendor offer letter: {}", e)))?;

        Ok(Self::row_to_vendor_offer_letter(&row))
    }

    pub async fn set_sent(&self, vendor_id: Uuid, school_id: Uuid, prefill_url: &str) -> ApiResult<VendorOfferLetter> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_one(
            "UPDATE vendor_offer_letters SET status = 'offer_sent', prefill_url = $3, sent_at = NOW(), updated_at = NOW()
             WHERE vendor_id = $1 AND school_id = $2 AND is_current = TRUE
             RETURNING *",
            &[&vendor_id, &school_id, &prefill_url],
        ).await.map_err(|e| AppError::Database(format!("Failed to mark vendor offer letter sent: {}", e)))?;

        Ok(Self::row_to_vendor_offer_letter(&row))
    }

    pub async fn set_reopened(&self, vendor_id: Uuid, school_id: Uuid, prefill_url: &str) -> ApiResult<VendorOfferLetter> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_one(
            "UPDATE vendor_offer_letters
             SET status = 'offer_sent',
                 prefill_url = $3,
                 sent_at = NOW(),
                 updated_at = NOW(),
                 fillout_pdf_link = NULL,
                 fillout_edit_link = NULL,
                 fillout_submission_id = NULL,
                 vendor_responded_at = NULL,
                 admin_rejection_reason = NULL,
                 vendor_rejection_reason = NULL
             WHERE vendor_id = $1 AND school_id = $2 AND is_current = TRUE
             RETURNING *",
            &[&vendor_id, &school_id, &prefill_url],
        ).await.map_err(|e| AppError::Database(format!("Failed to reopen vendor offer letter: {}", e)))?;

        Ok(Self::row_to_vendor_offer_letter(&row))
    }

    pub async fn set_viewed(&self, offer_letter_id: Uuid, school_id: Uuid) -> ApiResult<()> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;
        client.execute(
            "UPDATE vendor_offer_letters SET status = 'viewed', updated_at = NOW()
             WHERE id = $1 AND school_id = $2 AND status = 'offer_sent'",
            &[&offer_letter_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to mark vendor offer letter viewed: {}", e)))?;
        Ok(())
    }

    pub async fn set_fillout_submission(
        &self,
        offer_letter_id: Uuid,
        school_id: Uuid,
        fillout_submission_id: &str,
        pdf_link: Option<&str>,
        edit_link: Option<&str>,
        form_data: Option<&Value>,
        accepted: bool,
        rejection_reason: Option<&str>,
        source_submitted_at: Option<chrono::DateTime<chrono::Utc>>,
    ) -> ApiResult<VendorOfferLetter> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let new_status = if accepted { "employee_signed" } else { "offer_rejected" };

        let source_ts = source_submitted_at.unwrap_or_else(chrono::Utc::now);
        let vendor_submitted_at: NaiveDateTime = client.query_one(
            "SELECT to_school_local_time($1, $2)", &[&school_id, &source_ts],
        ).await
            .map(|r| r.get(0))
            .unwrap_or_else(|_| source_ts.naive_utc());

        let row = client.query_one(
            "UPDATE vendor_offer_letters
             SET fillout_submission_id = $2,
                 fillout_pdf_link = COALESCE($3, fillout_pdf_link),
                 fillout_edit_link = COALESCE($4, fillout_edit_link),
                 form_data = COALESCE($5, form_data),
                 status = $6,
                 vendor_responded_at = NOW(),
                 vendor_rejection_reason = $7,
                 vendor_submitted_at = $8,
                 updated_at = NOW()
             WHERE id = $1
             RETURNING *",
            &[&offer_letter_id, &fillout_submission_id, &pdf_link, &edit_link, &form_data,
              &new_status, &rejection_reason, &vendor_submitted_at],
        ).await.map_err(|e| AppError::Database(format!("Failed to update vendor offer letter from webhook: {}", e)))?;

        Ok(Self::row_to_vendor_offer_letter(&row))
    }

    pub async fn set_admin_review(
        &self,
        vendor_id: Uuid,
        school_id: Uuid,
        reviewer_id: Uuid,
        approved: bool,
        rejection_reason: Option<&str>,
    ) -> ApiResult<VendorOfferLetter> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let new_status = if approved { "approved" } else { "offer_rejected" };

        let row = client.query_one(
            "UPDATE vendor_offer_letters
             SET status = $3,
                 reviewed_by = $4,
                 admin_reviewed_at = NOW(),
                 admin_rejection_reason = $5,
                 updated_at = NOW()
             WHERE vendor_id = $1 AND school_id = $2 AND is_current = TRUE
             RETURNING *",
            &[&vendor_id, &school_id, &new_status, &reviewer_id, &rejection_reason],
        ).await.map_err(|e| AppError::Database(format!("Failed to record admin review of vendor offer: {}", e)))?;

        if approved {
            let _ = client.execute(
                "UPDATE vendors SET offer_status = 'approved' WHERE id = $1 AND school_id = $2",
                &[&vendor_id, &school_id],
            ).await;
        }

        Ok(Self::row_to_vendor_offer_letter(&row))
    }

    pub async fn list_history_by_vendor(&self, vendor_id: Uuid, school_id: Uuid) -> ApiResult<Vec<VendorOfferLetter>> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let rows = client.query(
            "SELECT * FROM vendor_offer_letters WHERE vendor_id = $1 AND school_id = $2 ORDER BY created_at DESC",
            &[&vendor_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch vendor offer letter history: {}", e)))?;

        Ok(rows.iter().map(|r| Self::row_to_vendor_offer_letter(r)).collect())
    }

    pub async fn list_by_school(&self, school_id: Uuid) -> ApiResult<Vec<VendorOfferLetter>> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let rows = client.query(
            "SELECT * FROM vendor_offer_letters WHERE school_id = $1 AND is_current = TRUE ORDER BY created_at DESC",
            &[&school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to list vendor offer letters: {}", e)))?;

        Ok(rows.iter().map(|r| Self::row_to_vendor_offer_letter(r)).collect())
    }

    pub async fn set_manually_uploaded(
        &self,
        vendor_id: Uuid,
        school_id: Uuid,
        pdf_url: &str,
    ) -> ApiResult<VendorOfferLetter> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            r#"UPDATE vendor_offer_letters
               SET is_manually_uploaded = TRUE,
                   manually_uploaded_pdf_url = $3,
                   status = 'approved',
                   updated_at = NOW()
               WHERE vendor_id = $1 AND school_id = $2 AND is_current = TRUE
               RETURNING *"#,
            &[&vendor_id, &school_id, &pdf_url],
        ).await.map_err(|e| AppError::Database(format!("Failed to update vendor offer letter: {}", e)))?;

        if let Some(r) = row {
            let _ = client.execute(
                "UPDATE vendors SET offer_status = 'approved' WHERE id = $1 AND school_id = $2",
                &[&vendor_id, &school_id],
            ).await;
            return Ok(Self::row_to_vendor_offer_letter(&r));
        }

        let row = client.query_one(
            r#"INSERT INTO vendor_offer_letters
               (school_id, vendor_id, first_name, last_name, email, status,
                is_current, is_manually_uploaded, manually_uploaded_pdf_url, created_at)
               SELECT $2, $1, u.first_name, u.last_name, u.email, 'approved',
                      TRUE, TRUE, $3, NOW()
               FROM vendors v
               JOIN users u ON v.user_id = u.id
               WHERE v.id = $1 AND v.school_id = $2
               RETURNING *"#,
            &[&vendor_id, &school_id, &pdf_url],
        ).await.map_err(|e| AppError::Database(format!("Failed to create manual vendor offer letter: {}", e)))?;

        let _ = client.execute(
            "UPDATE vendors SET offer_status = 'approved' WHERE id = $1 AND school_id = $2",
            &[&vendor_id, &school_id],
        ).await;

        Ok(Self::row_to_vendor_offer_letter(&row))
    }
}
