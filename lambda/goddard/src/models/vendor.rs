use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

// ─── Core DB structs ─────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Vendor {
    pub id: Uuid,
    pub user_id: Uuid,
    pub school_id: Uuid,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub vendor_type: Option<String>,
    pub joined_on: Option<NaiveDate>,
    pub is_active: Option<bool>,
    pub offer_status: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VendorWithUser {
    pub id: Uuid,
    pub user_id: Uuid,
    pub school_id: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub vendor_type: Option<String>,
    pub joined_on: Option<NaiveDate>,
    pub is_active: Option<bool>,
    pub is_verified: Option<bool>,
    pub offer_status: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub offer_letter_custom_fields: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VendorFormTemplate {
    pub id: Uuid,
    pub school_id: Uuid,
    pub form_name: String,
    pub form_type: Option<String>,
    pub fillout_form_id: Option<String>,
    pub pdf_storage_key: Option<String>,
    pub pdf_file_name: Option<String>,
    pub pdf_content_type: Option<String>,
    pub pdf_file_size_bytes: Option<i64>,
    pub pdf_uploaded_at: Option<DateTime<Utc>>,
    pub due_date: Option<NaiveDate>,
    pub status: Option<String>,
    pub is_required: Option<bool>,
    pub display_order: Option<i32>,
    pub is_active: Option<bool>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VendorFormAssignment {
    pub id: Uuid,
    pub school_id: Uuid,
    pub vendor_id: Option<Uuid>,
    pub user_id: Uuid,
    pub vendor_form_template_id: Uuid,
    pub assignment_source: Option<String>,
    pub status: Option<String>,
    pub is_required: Option<bool>,
    pub assigned_by: Option<Uuid>,
    pub assigned_at: Option<DateTime<Utc>>,
    pub approved_by: Option<Uuid>,
    pub approved_on: Option<DateTime<Utc>>,
    pub notes: Option<String>,
    pub recent_edit_link: Option<String>,
    pub recent_pdf_link: Option<String>,
    pub is_active: Option<bool>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub submission_source: Option<String>,
    pub manual_pdf_storage_key: Option<String>,
    pub manual_pdf_file_name: Option<String>,
    pub manual_pdf_content_type: Option<String>,
    pub manual_pdf_file_size_bytes: Option<i64>,
    pub manual_pdf_uploaded_at: Option<DateTime<Utc>>,
    pub manual_pdf_uploaded_by: Option<String>,
    pub approved_form_name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VendorFormAssignmentWithTemplate {
    pub id: Uuid,
    pub school_id: Uuid,
    pub vendor_id: Option<Uuid>,
    pub user_id: Uuid,
    pub vendor_form_template_id: Uuid,
    pub form_name: String,
    pub fillout_form_id: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub assignment_source: Option<String>,
    pub status: Option<String>,
    pub is_required: Option<bool>,
    pub assigned_by: Option<Uuid>,
    pub assigned_at: Option<DateTime<Utc>>,
    pub approved_by: Option<Uuid>,
    pub approved_on: Option<DateTime<Utc>>,
    pub notes: Option<String>,
    pub recent_edit_link: Option<String>,
    pub recent_pdf_link: Option<String>,
    pub vendor_first_name: Option<String>,
    pub vendor_last_name: Option<String>,
    pub vendor_email: Option<String>,
    pub submission_source: Option<String>,
    pub manual_pdf_storage_key: Option<String>,
    pub manual_pdf_file_name: Option<String>,
    pub manual_pdf_content_type: Option<String>,
    pub manual_pdf_file_size_bytes: Option<i64>,
    pub manual_pdf_uploaded_at: Option<DateTime<Utc>>,
    pub manual_pdf_uploaded_by: Option<String>,
    pub approved_form_name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VendorFormSubmission {
    pub id: Uuid,
    pub school_id: Uuid,
    pub vendor_id: Option<Uuid>,
    pub vendor_form_assignment_id: Uuid,
    pub vendor_form_template_id: Uuid,
    pub fillout_submission_id: String,
    pub form_data: Option<serde_json::Value>,
    pub metadata: Option<serde_json::Value>,
    pub status: Option<String>,
    pub revision_number: Option<i32>,
    pub edit_link: Option<String>,
    pub pdf_link: Option<String>,
    pub submitted_at: Option<NaiveDateTime>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VendorOfferLetter {
    pub id: Uuid,
    pub school_id: Uuid,
    pub vendor_id: Uuid,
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
    pub vendor_responded_at: Option<DateTime<Utc>>,
    pub vendor_rejection_reason: Option<String>,
    pub reviewed_by: Option<Uuid>,
    pub admin_reviewed_at: Option<DateTime<Utc>>,
    pub admin_rejection_reason: Option<String>,
    pub sent_at: Option<DateTime<Utc>>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub is_current: bool,
    pub vendor_submitted_at: Option<NaiveDateTime>,
    pub is_manually_uploaded: bool,
    pub manually_uploaded_pdf_url: Option<String>,
    pub role: String,
}

// ─── Review queue item ────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Clone)]
pub struct VendorFormReviewQueueItem {
    pub assignment_id: Uuid,
    pub school_id: Uuid,
    pub vendor_id: Option<Uuid>,
    pub form_template_id: Uuid,
    pub form_name: String,
    pub fillout_form_id: Option<String>,
    pub status: String,
    pub submitted_at: DateTime<Utc>,
    pub recent_edit_link: Option<String>,
    pub recent_pdf_link: Option<String>,
    pub vendor_first_name: String,
    pub vendor_last_name: String,
    pub vendor_email: String,
    pub submission_source: Option<String>,
    pub manual_pdf_uploaded_at: Option<DateTime<Utc>>,
    pub assignee_type: String,
}

// ─── Request / Response types ─────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct VendorInviteRequest {
    pub school_id: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub vendor_type: Option<String>,
    pub joined_on: Option<NaiveDate>,
    pub custom_fields: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct VendorInviteResponse {
    pub vendor_id: Uuid,
    pub user_id: Uuid,
    pub invite_id: Uuid,
    pub email_sent: bool,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offer_letter_required: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offer_letter_sent: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct ResendVendorInviteRequest {
    pub school_id: Uuid,
}

#[derive(Debug, Serialize)]
pub struct ResendVendorInviteResponse {
    pub vendor_id: Uuid,
    pub email_sent: bool,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct BulkCreateVendorsRequest {
    pub school_id: Uuid,
    pub vendors: Vec<BulkVendorInput>,
}

#[derive(Debug, Deserialize)]
pub struct BulkVendorInput {
    pub first_name: String,
    pub last_name: String,
    pub phone_number: Option<String>,
    pub email: String,
}

#[derive(Debug, Serialize)]
pub struct BulkCreatedVendor {
    pub vendor_id: Uuid,
    pub user_id: Uuid,
    pub email: String,
}

#[derive(Debug, Serialize)]
pub struct BulkCreateVendorsResponse {
    pub school_id: Uuid,
    pub created_count: usize,
    pub vendors: Vec<BulkCreatedVendor>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateVendorRequest {
    pub phone: Option<String>,
    pub address: Option<String>,
    pub vendor_type: Option<String>,
    pub joined_on: Option<NaiveDate>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateVendorFormTemplateRequest {
    pub school_id: Uuid,
    pub form_name: String,
    pub form_type: Option<String>,
    pub fillout_form_id: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub status: Option<String>,
    pub is_required: Option<bool>,
    pub display_order: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateVendorFormTemplateRequest {
    pub id: Uuid,
    pub school_id: Uuid,
    pub form_name: String,
    pub form_type: Option<String>,
    pub fillout_form_id: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub status: Option<String>,
    pub is_required: Option<bool>,
    pub display_order: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct DeleteVendorFormTemplateParams {
    pub form_id: Uuid,
    pub school_id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct AssignVendorFormRequest {
    pub vendor_id: Uuid,
    pub vendor_form_template_id: Uuid,
    pub school_id: Uuid,
    pub is_required: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct MyVendorFormAssignmentsQuery {
    pub school_id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct AssignVendorFormToSchoolRequest {
    pub school_id: Uuid,
    pub vendor_form_template_id: Uuid,
    pub is_required: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct AssignVendorFormToSchoolResponse {
    pub school_id: Uuid,
    pub vendor_form_template_id: Uuid,
    pub total_active_staff: i64,
    pub already_assigned: i64,
    pub newly_assigned: i64,
}

#[derive(Debug, Deserialize)]
pub struct ReviewVendorFormRequest {
    pub assignment_id: Uuid,
    pub school_id: Uuid,
    pub status: String,
    pub notes: Option<String>,
    pub approved_form_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct BulkReviewVendorFormAssignmentRequest {
    pub assignment_ids: Vec<Uuid>,
    pub school_id: Uuid,
    pub status: String,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RevokeVendorFormAssignmentRequest {
    pub assignment_id: Uuid,
    pub notes: String,
    pub revoked_by: Uuid,
    pub target_status: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateVendorFormMetadataRequest {
    pub school_id: Uuid,
    pub approved_form_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct VendorFormAssignmentQueryParams {
    pub school_id: Option<Uuid>,
    pub vendor_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct VendorQueryParams {
    pub school_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct DeleteVendorFormAssignmentParams {
    pub assignment_id: Uuid,
    pub school_id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct BulkDeleteVendorFormAssignmentRequest {
    pub school_id: Uuid,
    pub assignment_ids: Vec<Uuid>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct BulkVendorFormReminderRequest {
    pub school_id: Uuid,
    pub reminders: Vec<VendorFormReminder>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct VendorFormReminder {
    pub vendor_email: String,
    pub vendor_name: String,
    pub form_name: String,
    pub due_date: String,
}

#[derive(Debug, Serialize)]
pub struct BulkVendorReminderResponse {
    pub total_sent: i32,
    pub total_failed: i32,
    pub failed_emails: Vec<String>,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct VendorManualPdfUploadIntentRequest {
    pub assignment_id: Uuid,
    pub school_id: Uuid,
    pub file_size_bytes: i64,
    pub content_type: String,
}

#[derive(Debug, Serialize)]
pub struct VendorManualPdfUploadIntentResponse {
    pub storage_key: String,
    pub upload_url: String,
    pub expires_in_seconds: u64,
}

#[derive(Debug, Deserialize)]
pub struct VendorManualPdfCompleteUploadRequest {
    pub storage_key: String,
    pub file_name: String,
    pub file_size_bytes: i64,
    pub uploaded_by: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ListVendorFormsByTemplateQuery {
    pub school_id: Uuid,
    pub form_template_id: Option<Uuid>,
    pub status: Option<String>,
    pub search: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct VendorFormAssignmentDetailItem {
    pub id: Uuid,
    pub vendor_id: Option<Uuid>,
    pub vendor_form_template_id: Uuid,
    pub form_name: String,
    pub status: Option<String>,
    pub vendor_name: String,
    pub vendor_email: Option<String>,
    pub assigned_at: Option<DateTime<Utc>>,
    pub assignee_type: String,
}

#[derive(Debug, Serialize)]
pub struct VendorSchoolMember {
    pub id: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub email: Option<String>,
    pub member_type: String,
}

#[derive(Debug, Deserialize)]
pub struct VendorSchoolMembersQuery {
    pub school_id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct HardDeleteVendorFormAssignmentRequest {
    pub school_id: Uuid,
    pub reason: String,
}

#[derive(Debug, Deserialize)]
pub struct FormReviewQueueVendorQuery {
    pub school_id: Uuid,
    pub vendor_id: Option<Uuid>,
}

// ─── Offer letter request/response types ─────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct CreateVendorOfferLetterRequest {
    pub school_id: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone: Option<String>,
    pub custom_fields: Option<Value>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateVendorOfferLetterRequest {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub phone: Option<String>,
    pub custom_fields: Option<Value>,
}

#[derive(Debug, Deserialize)]
pub struct VendorOfferLetterInviteRequest {
    pub school_id: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone: Option<String>,
    pub vendor_type: Option<String>,
    pub joined_on: Option<NaiveDate>,
    pub custom_fields: Option<Value>,
}

#[derive(Debug, Serialize)]
pub struct VendorOfferLetterInviteResponse {
    pub vendor_id: Uuid,
    pub user_id: Uuid,
    pub offer_letter_id: Uuid,
    pub offer_sent: bool,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct VendorOfferLetterManualUploadIntentRequest {
    pub school_id: Uuid,
    pub content_type: String,
    pub file_size_bytes: i64,
}

#[derive(Debug, Serialize)]
pub struct VendorOfferLetterManualUploadIntentResponse {
    pub storage_key: String,
    pub upload_url: String,
    pub expires_in_seconds: u32,
}

#[derive(Debug, Deserialize)]
pub struct VendorOfferLetterManualUploadCompleteRequest {
    pub school_id: Uuid,
    pub storage_key: String,
    pub file_size_bytes: i64,
}

#[derive(Debug, Deserialize)]
pub struct VendorOfferLetterWebhookPayload {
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
