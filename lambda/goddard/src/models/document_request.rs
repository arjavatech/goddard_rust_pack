use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct CreateDocumentRequest {
    pub school_id: Uuid,
    pub audience: String,
    pub document_name: String,
    pub instructions: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub validity_period_value: Option<i32>,
    pub validity_period_unit: Option<String>,
    pub expiry_reminder_days: Option<i32>,
    pub target: String,
    pub child_ids: Option<Vec<Uuid>>,
    pub employee_ids: Option<Vec<Uuid>>,
    pub admin_user_ids: Option<Vec<Uuid>>,
    pub vendor_ids: Option<Vec<Uuid>>,
    pub is_secure: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentRequestQuery {
    pub school_id: Uuid,
    pub audience: Option<String>,
    pub status: Option<String>,
    pub search: Option<String>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentAssignmentQuery {
    pub school_id: Uuid,
    pub audience: Option<String>,
    pub request_id: Option<Uuid>,
    pub assignment_id: Option<Uuid>,
    pub status: Option<String>,
    pub search: Option<String>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub is_secure: Option<bool>,
    pub vendor_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentReminderRequest {
    pub school_id: Uuid,
    pub assignment_ids: Vec<Uuid>,
}

#[derive(Debug, Clone)]
pub struct DocumentReminder {
    pub assignment_id: Uuid,
    pub audience: String,
    pub recipient_email: String,
    pub recipient_name: String,
    pub subject_name: String,
    pub classroom_name: Option<String>,
    pub document_name: String,
    pub due_date: Option<NaiveDate>,
    pub rejection_reason: Option<String>,
    pub is_overdue: bool,
    pub expires_on: Option<NaiveDate>,
    pub is_expiry_reminder: bool,
}

#[derive(Debug, Serialize)]
pub struct DocumentRecipient {
    pub id: Uuid,
    pub name: String,
    pub email: Option<String>,
    pub classroom_name: Option<String>,
    #[serde(default)]
    pub is_assigned: bool,
    pub recipient_type: String,
    pub role: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateDocumentRequestBody {
    pub school_id: Uuid,
    pub document_name: String,
    pub instructions: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub validity_period_value: Option<i32>,
    pub validity_period_unit: Option<String>,
    pub expiry_reminder_days: Option<i32>,
    pub is_secure: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct AssignRecipientsRequest {
    pub school_id: Uuid,
    pub target: String,
    pub child_ids: Option<Vec<Uuid>>,
    pub employee_ids: Option<Vec<Uuid>>,
    pub admin_user_ids: Option<Vec<Uuid>>,
    pub vendor_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Serialize)]
pub struct AssignRecipientsResponse {
    pub newly_assigned: u64,
}

#[derive(Debug, Deserialize)]
pub struct UploadIntentRequest {
    pub file_name: String,
    pub content_type: String,
    pub file_size_bytes: i64,
}

#[derive(Debug, Deserialize)]
pub struct CompleteUploadRequest {
    pub storage_key: String,
    pub file_name: String,
    pub content_type: String,
    pub file_size_bytes: i64,
    pub checksum_sha256: Option<String>,
    pub auto_approve: Option<bool>,
    pub approved_form_name: Option<String>,
    pub form_academic_year: Option<String>,
    pub document_issued_on: Option<NaiveDate>,
}

#[derive(Debug, Deserialize)]
pub struct ReviewDocumentAssignmentRequest {
    pub status: String,
    pub reason: Option<String>,
    pub form_academic_year: Option<String>,
    pub approved_form_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateDocumentMetadataRequest {
    pub school_id: Uuid,
    pub form_academic_year: Option<String>,
    pub approved_form_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ChangeDocumentStatusRequest {
    pub status: String,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DocumentRequestSummary {
    pub id: Uuid,
    pub school_id: Uuid,
    pub audience: String,
    pub document_name: String,
    pub instructions: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub validity_period_value: Option<i32>,
    pub validity_period_unit: Option<String>,
    pub expiry_reminder_days: Option<i32>,
    pub status: String,
    pub published_at: Option<NaiveDateTime>,
    pub submitted: i64,
    pub pending: i64,
    pub approved: i64,
    pub rejected: i64,
    pub total: i64,
    pub is_secure: bool,
}

#[derive(Debug, Serialize)]
pub struct DocumentAssignmentItem {
    pub id: Uuid,
    pub request_id: Uuid,
    pub school_id: Uuid,
    pub audience: String,
    pub document_name: String,
    pub instructions: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub request_status: String,
    pub status: String,
    pub derived_status: String,
    pub subject_name: String,
    pub parent_name: Option<String>,
    pub parent_email: Option<String>,
    pub classroom_name: Option<String>,
    pub employee_email: Option<String>,
    pub submitted_at: Option<NaiveDateTime>,
    pub reviewed_at: Option<NaiveDateTime>,
    pub rejection_reason: Option<String>,
    pub latest_submission_id: Option<Uuid>,
    pub latest_file_name: Option<String>,
    pub latest_content_type: Option<String>,
    pub latest_file_size_bytes: Option<i64>,
    pub version_count: i64,
    pub form_academic_year: Option<String>,
    pub approved_form_name: Option<String>,
    pub child_id: Option<Uuid>,
    pub employee_id: Option<Uuid>,
    pub admin_user_id: Option<Uuid>,
    pub vendor_id: Option<Uuid>,
    pub assignee_type: Option<String>,
    pub parent_id: Option<Uuid>,
    pub validity_period_value: Option<i32>,
    pub validity_period_unit: Option<String>,
    pub document_issued_on: Option<NaiveDate>,
    pub document_expires_on: Option<NaiveDate>,
    pub expiry_status: Option<String>,
    pub is_secure: bool,
    pub secured_by_name: Option<String>,
    pub profile_pic_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct PagedDocumentAssignments {
    pub items: Vec<DocumentAssignmentItem>,
    pub total: i64,
    pub page: i64,
    pub limit: i64,
}

#[derive(Debug, Serialize)]
pub struct UploadIntentResponse {
    pub storage_key: String,
    pub upload_url: String,
    pub expires_in_seconds: u64,
}

#[derive(Debug, Serialize)]
pub struct FileAccessResponse { pub url: String, pub expires_in_seconds: u64 }

#[derive(Debug, Serialize)]
pub struct DocumentAuditEvent {
    pub id: Uuid,
    pub event_type: String,
    pub actor_name: Option<String>,
    pub reason: Option<String>,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Deserialize)]
pub struct RevokeDocumentAssignmentRequest {
    pub reason: String,
}

#[derive(Debug, Deserialize)]
pub struct SetDocumentExpiryRequest {
    pub school_id: Uuid,
    pub issued_on: NaiveDate,
    pub expires_on: Option<NaiveDate>,
}

#[derive(Debug, Serialize)]
pub struct ExpiringAssignmentsResponse {
    pub expired: Vec<DocumentAssignmentItem>,
    pub expiring_today: Vec<DocumentAssignmentItem>,
    pub expiring_tomorrow: Vec<DocumentAssignmentItem>,
    pub expiring_in_2_days: Vec<DocumentAssignmentItem>,
    pub expiring_soon: Vec<DocumentAssignmentItem>,
}

#[derive(Debug, Deserialize)]
pub struct ExpiringAssignmentsQuery {
    pub school_id: Uuid,
    pub audience: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct BulkReviewDocumentAssignmentRequest {
    pub assignment_ids: Vec<Uuid>,
    pub school_id: Uuid,
    pub status: String,
    pub reason: Option<String>,
    pub form_academic_year: Option<String>,
    pub approved_form_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct BulkDeleteDocumentAssignmentRequest {
    pub assignment_ids: Vec<Uuid>,
    pub school_id: Uuid,
}

#[derive(Debug, Serialize)]
pub struct BulkActionResponse {
    pub updated_count: u64,
}

#[derive(Debug, Deserialize)]
pub struct UpdateDocumentAssignmentSecureRequest {
    pub school_id: Uuid,
    pub is_secure: bool,
}

#[derive(Debug, Deserialize)]
pub struct BulkSecureDocumentAssignmentRequest {
    pub assignment_ids: Vec<Uuid>,
    pub school_id: Uuid,
    pub is_secure: bool,
}
