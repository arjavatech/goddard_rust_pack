use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct OfferLetter {
    pub id: Uuid,
    pub school_id: Uuid,
    pub employee_id: Option<Uuid>,
    pub vendor_id: Option<Uuid>,
    pub entity_type: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone: Option<String>,
    pub custom_fields: Option<Value>,
    pub fillout_form_id: Option<String>,
    pub fillout_submission_id: Option<String>,
    pub fillout_edit_link: Option<String>,
    pub fillout_pdf_link: Option<String>,
    pub form_data: Option<Value>,
    pub prefill_url: Option<String>,
    pub status: String,
    pub employee_responded_at: Option<NaiveDateTime>,
    pub employee_rejection_reason: Option<String>,
    pub reviewed_by: Option<Uuid>,
    pub admin_reviewed_at: Option<NaiveDateTime>,
    pub admin_rejection_reason: Option<String>,
    pub sent_at: Option<NaiveDateTime>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub is_current: bool,
    pub employee_submitted_at: Option<NaiveDateTime>,
    pub is_manually_uploaded: bool,
    pub manually_uploaded_pdf_url: Option<String>,
    pub role: String,
    pub profile_pic_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateOfferLetterRequest {
    pub school_id: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone: Option<String>,
    pub custom_fields: Option<Value>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateOfferLetterRequest {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub phone: Option<String>,
    pub custom_fields: Option<Value>,
}

#[derive(Debug, Deserialize)]
pub struct AdminReviewRequest {
    pub approved: bool,
    pub rejection_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct OfferLetterManualUploadIntentRequest {
    pub school_id: Uuid,
    pub content_type: String,
    pub file_size_bytes: i64,
}

#[derive(Debug, Serialize)]
pub struct OfferLetterManualUploadIntentResponse {
    pub storage_key: String,
    pub upload_url: String,
    pub expires_in_seconds: u32,
}

#[derive(Debug, Deserialize)]
pub struct OfferLetterManualUploadCompleteRequest {
    pub school_id: Uuid,
    pub storage_key: String,
    pub file_size_bytes: i64,
}

#[derive(Debug, Deserialize)]
pub struct OfferLetterInviteRequest {
    pub school_id: Uuid,
    pub role: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone: Option<String>,
    pub employee_type: Option<String>,
    pub joined_on: Option<NaiveDate>,
    pub permissions: Option<Vec<String>>,
    pub custom_fields: Option<Value>,
}

#[derive(Debug, Serialize)]
pub struct OfferLetterInviteResponse {
    pub employee_id: Uuid,
    pub user_id: Uuid,
    pub offer_letter_id: Uuid,
    pub offer_sent: bool,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct OfferLetterWebhookPayload {
    pub offer_letter_id: Uuid,
    pub fillout_submission_id: String,
    pub accepted: Option<bool>,
    pub form_status: Option<String>,
    pub form_data: Option<Value>,
    pub edit_link: Option<String>,
    pub pdf_link: Option<String>,
    pub rejection_reason: Option<String>,
    pub submitted_at: Option<chrono::DateTime<chrono::Utc>>,
}
