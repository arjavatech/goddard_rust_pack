use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ─── Core DB structs ─────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Employee {
    pub id: Uuid,
    pub user_id: Uuid,
    pub school_id: Uuid,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub employee_type: Option<String>,
    pub joined_on: Option<NaiveDate>,
    pub is_active: Option<bool>,
    pub offer_status: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EmployeeWithUser {
    pub id: Uuid,
    pub user_id: Uuid,
    pub school_id: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub employee_type: Option<String>,
    pub joined_on: Option<NaiveDate>,
    pub is_active: Option<bool>,
    pub is_verified: Option<bool>,
    pub offer_status: Option<String>,
    /// TapTime's employee identity is retained locally to route updates through
    /// the trusted server-to-server integration; it is never supplied by the browser.
    pub taptime_employee_id: Option<Uuid>,
    /// Mirror of the PIN confirmed by TapTime. TapTime remains authoritative.
    pub taptime_pin: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub offer_letter_custom_fields: Option<serde_json::Value>,
    pub profile_pic_url: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EmployeeFormTemplate {
    pub id: Uuid,
    pub school_id: Uuid,
    pub form_name: String,
    pub form_type: Option<String>,
    pub fillout_form_id: Option<String>,
    pub pdf_storage_key: Option<String>,
    pub pdf_file_name: Option<String>,
    pub pdf_content_type: Option<String>,
    pub pdf_file_size_bytes: Option<i64>,
    pub pdf_uploaded_at: Option<NaiveDateTime>,
    pub due_date: Option<NaiveDate>,
    pub status: Option<String>,
    pub is_required: Option<bool>,
    pub display_order: Option<i32>,
    pub is_active: Option<bool>,
    pub is_secure: bool,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub applicable_roles: Option<Vec<String>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EmployeeFormAssignment {
    pub id: Uuid,
    pub school_id: Uuid,
    pub employee_id: Option<Uuid>,
    pub vendor_id: Option<Uuid>,
    pub user_id: Uuid,
    pub employee_form_template_id: Uuid,
    pub assignment_source: Option<String>,
    pub status: Option<String>,
    pub is_required: Option<bool>,
    pub assigned_by: Option<Uuid>,
    pub assigned_at: Option<NaiveDateTime>,
    pub approved_by: Option<Uuid>,
    pub approved_on: Option<NaiveDateTime>,
    pub notes: Option<String>,
    pub recent_edit_link: Option<String>,
    pub recent_pdf_link: Option<String>,
    pub is_active: Option<bool>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub submission_source: Option<String>,
    pub manual_pdf_storage_key: Option<String>,
    pub manual_pdf_file_name: Option<String>,
    pub manual_pdf_content_type: Option<String>,
    pub manual_pdf_file_size_bytes: Option<i64>,
    pub manual_pdf_uploaded_at: Option<NaiveDateTime>,
    pub manual_pdf_uploaded_by: Option<String>,
    pub approved_form_name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EmployeeFormAssignmentWithTemplate {
    pub id: Uuid,
    pub school_id: Uuid,
    pub employee_id: Option<Uuid>,
    pub vendor_id: Option<Uuid>,
    pub user_id: Uuid,
    pub employee_form_template_id: Uuid,
    pub form_name: String,
    pub fillout_form_id: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub assignment_source: Option<String>,
    pub status: Option<String>,
    pub is_required: Option<bool>,
    pub assigned_by: Option<Uuid>,
    pub assigned_at: Option<NaiveDateTime>,
    pub approved_by: Option<Uuid>,
    pub approved_on: Option<NaiveDateTime>,
    pub notes: Option<String>,
    pub recent_edit_link: Option<String>,
    pub recent_pdf_link: Option<String>,
    pub employee_first_name: Option<String>,
    pub employee_last_name: Option<String>,
    pub employee_email: Option<String>,
    pub submission_source: Option<String>,
    pub manual_pdf_storage_key: Option<String>,
    pub manual_pdf_file_name: Option<String>,
    pub manual_pdf_content_type: Option<String>,
    pub manual_pdf_file_size_bytes: Option<i64>,
    pub manual_pdf_uploaded_at: Option<NaiveDateTime>,
    pub manual_pdf_uploaded_by: Option<String>,
    pub approved_form_name: Option<String>,
    pub user_role: Option<String>,
    pub is_secure: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EmployeeFormSubmission {
    pub id: Uuid,
    pub school_id: Uuid,
    pub employee_id: Option<Uuid>,
    pub vendor_id: Option<Uuid>,
    pub employee_form_assignment_id: Uuid,
    pub employee_form_template_id: Uuid,
    pub fillout_submission_id: String,
    pub form_data: Option<serde_json::Value>,
    pub metadata: Option<serde_json::Value>,
    pub status: Option<String>,
    pub revision_number: Option<i32>,
    pub edit_link: Option<String>,
    pub pdf_link: Option<String>,
    pub submitted_at: Option<NaiveDateTime>,
    pub created_at: Option<NaiveDateTime>,
}

// ─── Request / Response types ─────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct EmployeeInviteRequest {
    pub school_id: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub employee_type: Option<String>,
    pub joined_on: Option<NaiveDate>,
    pub custom_fields: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct EmployeeInviteResponse {
    pub employee_id: Uuid,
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
pub struct ResendEmployeeInviteRequest {
    pub school_id: Uuid,
}
#[derive(Debug, Serialize)]
pub struct ResendEmployeeInviteResponse {
    pub employee_id: Uuid,
    pub email_sent: bool,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct BulkCreateEmployeesRequest {
    pub school_id: Uuid,
    pub employees: Vec<BulkEmployeeInput>,
}

#[derive(Debug, Deserialize)]
pub struct BulkEmployeeInput {
    pub first_name: String,
    pub last_name: String,
    pub phone_number: Option<String>,
    pub email: String,
}

#[derive(Debug, Serialize)]
pub struct BulkCreatedEmployee {
    pub employee_id: Uuid,
    pub user_id: Uuid,
    pub email: String,
}

#[derive(Debug, Serialize)]
pub struct BulkCreateEmployeesResponse {
    pub school_id: Uuid,
    pub created_count: usize,
    pub employees: Vec<BulkCreatedEmployee>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateEmployeeRequest {
    pub phone: Option<String>,
    pub address: Option<String>,
    pub employee_type: Option<String>,
    pub joined_on: Option<NaiveDate>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateEmployeeFormTemplateRequest {
    pub school_id: Uuid,
    pub form_name: String,
    pub form_type: Option<String>,
    pub fillout_form_id: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub status: Option<String>,
    pub is_required: Option<bool>,
    pub display_order: Option<i32>,
    pub is_secure: Option<bool>,
    #[serde(skip_deserializing)]
    pub applicable_roles: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateEmployeeFormTemplateRequest {
    pub id: Uuid,
    pub school_id: Uuid,
    pub form_name: String,
    pub form_type: Option<String>,
    pub fillout_form_id: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub status: Option<String>,
    pub is_required: Option<bool>,
    pub display_order: Option<i32>,
    pub is_secure: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct DeleteEmployeeFormTemplateParams {
    pub form_id: Uuid,
    pub school_id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct AssignEmployeeFormRequest {
    pub employee_id: Uuid,
    pub employee_form_template_id: Uuid,
    pub school_id: Uuid,
    pub is_required: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct AssignAdminFormRequest {
    pub admin_user_id: Uuid,
    pub employee_form_template_id: Uuid,
    pub school_id: Uuid,
    pub is_required: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct AssignVendorFormRequest {
    pub vendor_id: Uuid,
    pub employee_form_template_id: Uuid,
    pub school_id: Uuid,
    pub is_required: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct MyFormAssignmentsQuery {
    pub school_id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct AssignEmployeeFormToSchoolRequest {
    pub school_id: Uuid,
    pub employee_form_template_id: Uuid,
    pub is_required: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct AssignEmployeeFormToSchoolResponse {
    pub school_id: Uuid,
    pub employee_form_template_id: Uuid,
    pub total_active_staff: i64,
    pub already_assigned: i64,
    pub newly_assigned: i64,
}

#[derive(Debug, Serialize)]
pub struct AssignStaffFormToSchoolResponse {
    pub school_id: Uuid,
    pub employee_form_template_id: Uuid,
    pub total_active_staff: i64,
    pub already_assigned: i64,
    pub newly_assigned: i64,
}

#[derive(Debug, Deserialize)]
pub struct ReviewEmployeeFormRequest {
    pub assignment_id: Uuid,
    pub school_id: Uuid,
    pub status: String,
    pub notes: Option<String>,
    pub approved_form_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct BulkReviewEmployeeFormAssignmentRequest {
    pub assignment_ids: Vec<Uuid>,
    pub school_id: Uuid,
    pub status: String,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RevokeEmployeeFormAssignmentRequest {
    pub assignment_id: Uuid,
    pub notes: String,
    pub revoked_by: Uuid,
    pub target_status: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateEmployeeFormMetadataRequest {
    pub school_id: Uuid,
    pub approved_form_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct EmployeeFormAssignmentQueryParams {
    pub school_id: Option<Uuid>,
    pub employee_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct EmployeeQueryParams {
    pub school_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct DeleteEmployeeFormAssignmentParams {
    pub assignment_id: Uuid,
    pub school_id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct BulkDeleteEmployeeFormAssignmentRequest {
    pub school_id: Uuid,
    pub assignment_ids: Vec<Uuid>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct BulkEmployeeFormReminderRequest {
    pub school_id: Uuid,
    pub reminders: Vec<EmployeeFormReminder>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct EmployeeFormReminder {
    pub employee_email: String,
    pub employee_name: String,
    pub form_name: String,
    pub due_date: String,
}

#[derive(Debug, Serialize)]
pub struct BulkEmployeeReminderResponse {
    pub total_sent: i32,
    pub total_failed: i32,
    pub failed_emails: Vec<String>,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct EmployeeManualPdfUploadIntentRequest {
    pub assignment_id: Uuid,
    pub school_id: Uuid,
    pub file_size_bytes: i64,
    pub content_type: String,
}

#[derive(Debug, Serialize)]
pub struct EmployeeManualPdfUploadIntentResponse {
    pub storage_key: String,
    pub upload_url: String,
    pub expires_in_seconds: u64,
}

#[derive(Debug, Deserialize)]
pub struct EmployeeManualPdfCompleteUploadRequest {
    pub storage_key: String,
    pub file_name: String,
    pub file_size_bytes: i64,
    pub uploaded_by: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ListEmployeeFormsByTemplateQuery {
    pub school_id: Uuid,
    pub form_template_id: Option<Uuid>,
    pub status: Option<String>,
    pub search: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct EmployeeFormAssignmentDetailItem {
    pub id: Uuid,
    pub employee_id: Option<Uuid>,
    pub vendor_id: Option<Uuid>,
    pub employee_form_template_id: Uuid,
    pub form_name: String,
    pub status: Option<String>,
    pub employee_name: String,
    pub employee_email: Option<String>,
    pub assigned_at: Option<NaiveDateTime>,
    pub assignee_type: String, // "employee", "admin", or "vendor"
    pub is_secure: bool,
    pub profile_pic_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateEmployeeAssignmentSecureRequest {
    pub school_id: Uuid,
    pub is_secure: bool,
}

#[derive(Debug, Deserialize)]
pub struct BulkEmployeeSecureRequest {
    pub school_id: Uuid,
    pub assignment_ids: Vec<Uuid>,
    pub is_secure: bool,
}

#[derive(Debug, Serialize)]
pub struct BulkEmployeeSecureResponse {
    pub updated_count: u64,
}

#[derive(Debug, Serialize)]
pub struct SchoolMember {
    pub id: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub email: Option<String>,
    pub role: String,
    pub member_type: String,
    pub profile_pic_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SchoolMembersQuery {
    pub school_id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct HardDeleteEmployeeFormAssignmentRequest {
    pub school_id: Uuid,
    pub reason: String,
}
