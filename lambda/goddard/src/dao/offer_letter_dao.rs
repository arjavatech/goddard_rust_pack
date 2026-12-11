use deadpool_postgres::Pool;
use serde_json::Value;
use uuid::Uuid;

use crate::error::{ApiResult, AppError};
use crate::models::offer_letter::OfferLetter;
use chrono::NaiveDateTime;

#[derive(Clone)]
pub struct OfferLetterDao {
    pool: Pool,
}

impl OfferLetterDao {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }

    fn row_to_offer_letter(row: &tokio_postgres::Row) -> OfferLetter {
        OfferLetter {
            id: row.get("id"),
            school_id: row.get("school_id"),
            employee_id: row.try_get("employee_id").ok().flatten(),
            vendor_id: row.try_get("vendor_id").ok().flatten(),
            entity_type: row.try_get("entity_type").unwrap_or_else(|_| "employee".to_string()),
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
            employee_responded_at: row.get("employee_responded_at"),
            employee_rejection_reason: row.get("employee_rejection_reason"),
            reviewed_by: row.get("reviewed_by"),
            admin_reviewed_at: row.get("admin_reviewed_at"),
            admin_rejection_reason: row.get("admin_rejection_reason"),
            sent_at: row.get("sent_at"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            is_current: row.try_get("is_current").unwrap_or(true),
            employee_submitted_at: row.try_get("employee_submitted_at").unwrap_or(None),
            is_manually_uploaded: row.try_get("is_manually_uploaded").unwrap_or(false),
            manually_uploaded_pdf_url: row.try_get("manually_uploaded_pdf_url").unwrap_or(None),
            role: row.try_get("role").unwrap_or_else(|_| "employee".to_string()),
        }
    }

    pub async fn create(
        &self,
        school_id: Uuid,
        employee_id: Uuid,
        first_name: &str,
        last_name: &str,
        email: &str,
        phone: Option<&str>,
        fillout_form_id: Option<&str>,
        custom_fields: Option<&Value>,
    ) -> ApiResult<OfferLetter> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        // Only archive a previous offer if it was fully approved (no history for in-progress offers)
        let _ = client.execute(
            "UPDATE offer_letters SET is_current = FALSE WHERE employee_id = $1 AND school_id = $2 AND status = 'approved'",
            &[&employee_id, &school_id],
        ).await;

        let row = client.query_one(
            "INSERT INTO offer_letters (school_id, employee_id, first_name, last_name, email, phone,
                                       fillout_form_id, custom_fields, role, status, is_current, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8,
               COALESCE(
                 (SELECT CASE WHEN u.role IN ('Admin', 'SuperAdmin', 'Owner') THEN 'admin' ELSE 'employee' END
                  FROM employees e JOIN users u ON u.id = e.user_id WHERE e.id = $2 LIMIT 1),
                 'employee'
               ),
               'draft', TRUE, NOW())
             RETURNING *",
            &[&school_id, &employee_id, &first_name, &last_name, &email, &phone,
              &fillout_form_id, &custom_fields],
        ).await.map_err(|e| AppError::Database(format!("Failed to create offer letter: {}", e)))?;

        Ok(Self::row_to_offer_letter(&row))
    }

    pub async fn get_by_employee_id(&self, employee_id: Uuid, school_id: Uuid) -> ApiResult<Option<OfferLetter>> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT * FROM offer_letters WHERE employee_id = $1 AND school_id = $2 AND is_current = TRUE",
            &[&employee_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch offer letter: {}", e)))?;

        Ok(row.map(|r| Self::row_to_offer_letter(&r)))
    }

    pub async fn get_by_user_id(&self, user_id: Uuid, school_id: Uuid) -> ApiResult<Option<OfferLetter>> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT ol.* FROM offer_letters ol
             JOIN employees e ON ol.employee_id = e.id
             WHERE e.user_id = $1 AND ol.school_id = $2 AND ol.is_current = TRUE",
            &[&user_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch offer letter by user: {}", e)))?;

        Ok(row.map(|r| Self::row_to_offer_letter(&r)))
    }

    pub async fn get_by_id(&self, id: Uuid, school_id: Uuid) -> ApiResult<Option<OfferLetter>> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT * FROM offer_letters WHERE id = $1 AND school_id = $2",
            &[&id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch offer letter: {}", e)))?;

        Ok(row.map(|r| Self::row_to_offer_letter(&r)))
    }

    pub async fn get_by_id_no_school(&self, id: Uuid) -> ApiResult<Option<OfferLetter>> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT * FROM offer_letters WHERE id = $1",
            &[&id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch offer letter: {}", e)))?;

        Ok(row.map(|r| Self::row_to_offer_letter(&r)))
    }

    pub async fn update(
        &self,
        employee_id: Uuid,
        school_id: Uuid,
        first_name: Option<&str>,
        last_name: Option<&str>,
        phone: Option<&str>,
        fillout_form_id: Option<&str>,
        custom_fields: Option<&Value>,
    ) -> ApiResult<OfferLetter> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_one(
            "UPDATE offer_letters
             SET first_name = COALESCE($3, first_name),
                 last_name = COALESCE($4, last_name),
                 phone = COALESCE($5, phone),
                 fillout_form_id = COALESCE($6, fillout_form_id),
                 custom_fields = COALESCE($7, custom_fields),
                 updated_at = NOW()
             WHERE employee_id = $1 AND school_id = $2 AND is_current = TRUE
             RETURNING *",
            &[&employee_id, &school_id, &first_name, &last_name, &phone,
              &fillout_form_id, &custom_fields],
        ).await.map_err(|e| AppError::Database(format!("Failed to update offer letter: {}", e)))?;

        Ok(Self::row_to_offer_letter(&row))
    }

    pub async fn set_sent(&self, employee_id: Uuid, school_id: Uuid, prefill_url: &str) -> ApiResult<OfferLetter> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_one(
            "UPDATE offer_letters SET status = 'offer_sent', prefill_url = $3, sent_at = NOW(), updated_at = NOW()
             WHERE employee_id = $1 AND school_id = $2 AND is_current = TRUE
             RETURNING *",
            &[&employee_id, &school_id, &prefill_url],
        ).await.map_err(|e| AppError::Database(format!("Failed to mark offer letter sent: {}", e)))?;

        Ok(Self::row_to_offer_letter(&row))
    }

    pub async fn set_reopened(&self, employee_id: Uuid, school_id: Uuid, prefill_url: &str) -> ApiResult<OfferLetter> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_one(
            "UPDATE offer_letters
             SET status = 'offer_sent',
                 prefill_url = $3,
                 sent_at = NOW(),
                 updated_at = NOW(),
                 fillout_pdf_link = NULL,
                 fillout_edit_link = NULL,
                 fillout_submission_id = NULL,
                 employee_responded_at = NULL,
                 admin_rejection_reason = NULL,
                 employee_rejection_reason = NULL
             WHERE employee_id = $1 AND school_id = $2 AND is_current = TRUE
             RETURNING *",
            &[&employee_id, &school_id, &prefill_url],
        ).await.map_err(|e| AppError::Database(format!("Failed to reopen offer letter: {}", e)))?;

        Ok(Self::row_to_offer_letter(&row))
    }

    pub async fn set_viewed(&self, offer_letter_id: Uuid, school_id: Uuid) -> ApiResult<()> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;
        client.execute(
            "UPDATE offer_letters SET status = 'viewed', updated_at = NOW()
             WHERE id = $1 AND school_id = $2 AND status = 'offer_sent'",
            &[&offer_letter_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to mark offer letter viewed: {}", e)))?;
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
        entity_type: &str,
    ) -> ApiResult<OfferLetter> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let new_status = if !accepted {
            "offer_rejected"
        } else if entity_type == "vendor" {
            "vendor_signed"
        } else {
            "employee_signed"
        };

        let source_ts = source_submitted_at.unwrap_or_else(chrono::Utc::now);
        let employee_submitted_at: NaiveDateTime = client.query_one(
            "SELECT to_school_local_time($1, $2)", &[&school_id, &source_ts],
        ).await
            .map(|r| r.get(0))
            .unwrap_or_else(|_| source_ts.naive_utc());

        let row = client.query_one(
            "UPDATE offer_letters
             SET fillout_submission_id = $2,
                 fillout_pdf_link = COALESCE($3, fillout_pdf_link),
                 fillout_edit_link = COALESCE($4, fillout_edit_link),
                 form_data = COALESCE($5, form_data),
                 status = $6,
                 employee_responded_at = NOW(),
                 employee_rejection_reason = $7,
                 employee_submitted_at = $8,
                 updated_at = NOW()
             WHERE id = $1
             RETURNING *",
            &[&offer_letter_id, &fillout_submission_id, &pdf_link, &edit_link, &form_data,
              &new_status, &rejection_reason, &employee_submitted_at],
        ).await.map_err(|e| AppError::Database(format!("Failed to update offer letter from webhook: {}", e)))?;

        Ok(Self::row_to_offer_letter(&row))
    }

    pub async fn set_admin_review(
        &self,
        employee_id: Uuid,
        school_id: Uuid,
        reviewer_id: Uuid,
        approved: bool,
        rejection_reason: Option<&str>,
    ) -> ApiResult<OfferLetter> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let new_status = if approved { "approved" } else { "offer_rejected" };

        let row = client.query_one(
            "UPDATE offer_letters
             SET status = $3,
                 reviewed_by = $4,
                 admin_reviewed_at = NOW(),
                 admin_rejection_reason = $5,
                 updated_at = NOW()
             WHERE employee_id = $1 AND school_id = $2 AND is_current = TRUE
             RETURNING *",
            &[&employee_id, &school_id, &new_status, &reviewer_id, &rejection_reason],
        ).await.map_err(|e| AppError::Database(format!("Failed to record admin review: {}", e)))?;

        if approved {
            let _ = client.execute(
                "UPDATE employees SET offer_status = 'approved' WHERE id = $1 AND school_id = $2",
                &[&employee_id, &school_id],
            ).await;
        }

        Ok(Self::row_to_offer_letter(&row))
    }

    pub async fn list_history_by_employee(&self, employee_id: Uuid, school_id: Uuid) -> ApiResult<Vec<OfferLetter>> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let rows = client.query(
            "SELECT * FROM offer_letters WHERE employee_id = $1 AND school_id = $2 ORDER BY created_at DESC",
            &[&employee_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch offer letter history: {}", e)))?;

        Ok(rows.iter().map(|r| Self::row_to_offer_letter(r)).collect())
    }

    pub async fn list_by_school(&self, school_id: Uuid) -> ApiResult<Vec<OfferLetter>> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let rows = client.query(
            "SELECT * FROM offer_letters WHERE school_id = $1 AND is_current = TRUE ORDER BY created_at DESC",
            &[&school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to list offer letters: {}", e)))?;

        Ok(rows.iter().map(|r| Self::row_to_offer_letter(r)).collect())
    }

    pub async fn set_manually_uploaded(
        &self,
        employee_id: Uuid,
        school_id: Uuid,
        pdf_url: &str,
    ) -> ApiResult<OfferLetter> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        // Try to update existing current offer letter
        let row = client.query_opt(
            r#"UPDATE offer_letters
               SET is_manually_uploaded = TRUE,
                   manually_uploaded_pdf_url = $3,
                   status = 'approved',
                   updated_at = NOW()
               WHERE employee_id = $1 AND school_id = $2 AND is_current = TRUE
               RETURNING *"#,
            &[&employee_id, &school_id, &pdf_url],
        ).await.map_err(|e| AppError::Database(format!("Failed to update offer letter: {}", e)))?;

        if let Some(r) = row {
            let _ = client.execute(
                "UPDATE employees SET offer_status = 'approved' WHERE id = $1 AND school_id = $2",
                &[&employee_id, &school_id],
            ).await;
            return Ok(Self::row_to_offer_letter(&r));
        }

        // No existing offer letter — create one marked as manually uploaded
        let row = client.query_one(
            r#"INSERT INTO offer_letters
               (school_id, employee_id, first_name, last_name, email, status,
                is_current, is_manually_uploaded, manually_uploaded_pdf_url, created_at)
               SELECT $2, $1, u.first_name, u.last_name, u.email, 'approved',
                      TRUE, TRUE, $3, NOW()
               FROM employees e
               JOIN users u ON e.user_id = u.id
               WHERE e.id = $1 AND e.school_id = $2
               RETURNING *"#,
            &[&employee_id, &school_id, &pdf_url],
        ).await.map_err(|e| AppError::Database(format!("Failed to create manual offer letter: {}", e)))?;

        let _ = client.execute(
            "UPDATE employees SET offer_status = 'approved' WHERE id = $1 AND school_id = $2",
            &[&employee_id, &school_id],
        ).await;

        Ok(Self::row_to_offer_letter(&row))
    }

    // ─── Vendor offer letter methods ──────────────────────────────────────────

    pub async fn create_for_vendor(
        &self,
        school_id: Uuid,
        vendor_id: Uuid,
        first_name: &str,
        last_name: &str,
        email: &str,
        phone: Option<&str>,
        fillout_form_id: Option<&str>,
        custom_fields: Option<&Value>,
    ) -> ApiResult<OfferLetter> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let _ = client.execute(
            "UPDATE offer_letters SET is_current = FALSE WHERE vendor_id = $1 AND school_id = $2 AND status = 'approved'",
            &[&vendor_id, &school_id],
        ).await;

        let row = client.query_one(
            "INSERT INTO offer_letters (school_id, vendor_id, entity_type, first_name, last_name, email, phone,
                                       fillout_form_id, custom_fields, role, status, is_current, created_at)
             VALUES ($1, $2, 'vendor', $3, $4, $5, $6, $7, $8,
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

        Ok(Self::row_to_offer_letter(&row))
    }

    pub async fn get_by_vendor_id(&self, vendor_id: Uuid, school_id: Uuid) -> ApiResult<Option<OfferLetter>> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT * FROM offer_letters WHERE vendor_id = $1 AND school_id = $2 AND is_current = TRUE",
            &[&vendor_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch vendor offer letter: {}", e)))?;

        Ok(row.map(|r| Self::row_to_offer_letter(&r)))
    }

    pub async fn get_by_vendor_user_id(&self, user_id: Uuid, school_id: Uuid) -> ApiResult<Option<OfferLetter>> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT ol.* FROM offer_letters ol
             JOIN vendors v ON ol.vendor_id = v.id
             WHERE v.user_id = $1 AND ol.school_id = $2 AND ol.is_current = TRUE",
            &[&user_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch vendor offer letter by user: {}", e)))?;

        Ok(row.map(|r| Self::row_to_offer_letter(&r)))
    }

    pub async fn update_for_vendor(
        &self,
        vendor_id: Uuid,
        school_id: Uuid,
        first_name: Option<&str>,
        last_name: Option<&str>,
        phone: Option<&str>,
        fillout_form_id: Option<&str>,
        custom_fields: Option<&Value>,
    ) -> ApiResult<OfferLetter> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_one(
            "UPDATE offer_letters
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

        Ok(Self::row_to_offer_letter(&row))
    }

    pub async fn set_sent_for_vendor(&self, vendor_id: Uuid, school_id: Uuid, prefill_url: &str) -> ApiResult<OfferLetter> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_one(
            "UPDATE offer_letters SET status = 'offer_sent', prefill_url = $3, sent_at = NOW(), updated_at = NOW()
             WHERE vendor_id = $1 AND school_id = $2 AND is_current = TRUE
             RETURNING *",
            &[&vendor_id, &school_id, &prefill_url],
        ).await.map_err(|e| AppError::Database(format!("Failed to mark vendor offer letter sent: {}", e)))?;

        Ok(Self::row_to_offer_letter(&row))
    }

    pub async fn set_reopened_for_vendor(&self, vendor_id: Uuid, school_id: Uuid, prefill_url: &str) -> ApiResult<OfferLetter> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_one(
            "UPDATE offer_letters
             SET status = 'offer_sent',
                 prefill_url = $3,
                 sent_at = NOW(),
                 updated_at = NOW(),
                 fillout_pdf_link = NULL,
                 fillout_edit_link = NULL,
                 fillout_submission_id = NULL,
                 employee_responded_at = NULL,
                 admin_rejection_reason = NULL,
                 employee_rejection_reason = NULL
             WHERE vendor_id = $1 AND school_id = $2 AND is_current = TRUE
             RETURNING *",
            &[&vendor_id, &school_id, &prefill_url],
        ).await.map_err(|e| AppError::Database(format!("Failed to reopen vendor offer letter: {}", e)))?;

        Ok(Self::row_to_offer_letter(&row))
    }

    pub async fn set_admin_review_for_vendor(
        &self,
        vendor_id: Uuid,
        school_id: Uuid,
        reviewer_id: Uuid,
        approved: bool,
        rejection_reason: Option<&str>,
    ) -> ApiResult<OfferLetter> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let new_status = if approved { "approved" } else { "offer_rejected" };

        let row = client.query_one(
            "UPDATE offer_letters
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

        Ok(Self::row_to_offer_letter(&row))
    }

    pub async fn list_history_by_vendor(&self, vendor_id: Uuid, school_id: Uuid) -> ApiResult<Vec<OfferLetter>> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let rows = client.query(
            "SELECT * FROM offer_letters WHERE vendor_id = $1 AND school_id = $2 ORDER BY created_at DESC",
            &[&vendor_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch vendor offer letter history: {}", e)))?;

        Ok(rows.iter().map(|r| Self::row_to_offer_letter(r)).collect())
    }

    pub async fn set_manually_uploaded_for_vendor(
        &self,
        vendor_id: Uuid,
        school_id: Uuid,
        pdf_url: &str,
    ) -> ApiResult<OfferLetter> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            r#"UPDATE offer_letters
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
            return Ok(Self::row_to_offer_letter(&r));
        }

        let row = client.query_one(
            r#"INSERT INTO offer_letters
               (school_id, vendor_id, entity_type, first_name, last_name, email, status,
                is_current, is_manually_uploaded, manually_uploaded_pdf_url, created_at)
               SELECT $2, $1, 'vendor', u.first_name, u.last_name, u.email, 'approved',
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

        Ok(Self::row_to_offer_letter(&row))
    }
}
