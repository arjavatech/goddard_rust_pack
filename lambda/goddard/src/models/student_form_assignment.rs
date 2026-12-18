use serde::{Deserialize, Serialize};
use chrono::{DateTime, NaiveDateTime, Utc};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum StudentFormAssignmentStatus {
    Incomplete,
    InProgress,
    Completed,
    ManuallyUploaded,
    Approved,
    Rejected,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StudentFormAssignment {
    pub id: Uuid,
    pub school_id: Uuid,
    pub enrollment_id: Uuid,
    pub child_id: Uuid,
    pub form_template_id: Uuid,
    pub assignment_source: String,
    pub status: StudentFormAssignmentStatus,
    pub is_required: bool,
    pub assigned_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub submission_source: String,
    pub manual_pdf_storage_key: Option<String>,
    pub manual_pdf_file_name: Option<String>,
    pub manual_pdf_content_type: Option<String>,
    pub manual_pdf_file_size_bytes: Option<i64>,
    pub manual_pdf_uploaded_at: Option<DateTime<Utc>>,
    pub manual_pdf_uploaded_by: Option<String>,
    pub form_academic_year: Option<String>,
    pub approved_form_name: Option<String>,
    pub is_secure: bool,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct CreateStudentFormAssignmentRequest {
    pub school_id: Uuid,
    pub enrollment_id: Uuid,
    pub child_id: Uuid,
    pub form_template_id: Uuid,
    pub assignment_source: String,
    pub status: Option<StudentFormAssignmentStatus>,
    pub is_required: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct UpdateStudentFormAssignmentRequest {
    pub id: Uuid,
    pub school_id: Uuid,
    pub enrollment_id: Option<Uuid>,
    pub child_id: Option<Uuid>,
    pub form_template_id: Option<Uuid>,
    pub assignment_source: Option<String>,
    pub status: Option<StudentFormAssignmentStatus>,
    pub is_required: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct StudentFormAssignmentResponse {
    pub id: Uuid,
    pub school_id: Uuid,
    pub enrollment_id: Uuid,
    pub child_id: Uuid,
    pub form_template_id: Uuid,
    pub assignment_source: String,
    pub status: StudentFormAssignmentStatus,
    pub is_required: bool,
    pub assigned_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub submission_source: String,
    pub manual_pdf_storage_key: Option<String>,
    pub manual_pdf_file_name: Option<String>,
    pub manual_pdf_content_type: Option<String>,
    pub manual_pdf_file_size_bytes: Option<i64>,
    pub manual_pdf_uploaded_at: Option<DateTime<Utc>>,
    pub manual_pdf_uploaded_by: Option<String>,
    pub form_academic_year: Option<String>,
    pub approved_form_name: Option<String>,
    pub is_secure: bool,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct GetStudentFormAssignmentsQuery {
    pub school_id: Uuid,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct DeleteStudentFormAssignmentQuery {
    pub assignment_id: Uuid,
    pub school_id: Uuid,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct DeleteStudentFormAssignmentResponse {
    pub message: String,
    pub assignment_id: Uuid,
    pub school_id: Uuid,
}

impl From<StudentFormAssignment> for StudentFormAssignmentResponse {
    fn from(assignment: StudentFormAssignment) -> Self {
        Self {
            id: assignment.id,
            school_id: assignment.school_id,
            enrollment_id: assignment.enrollment_id,
            child_id: assignment.child_id,
            form_template_id: assignment.form_template_id,
            assignment_source: assignment.assignment_source,
            status: assignment.status,
            is_required: assignment.is_required,
            assigned_at: assignment.assigned_at,
            updated_at: assignment.updated_at,
            submission_source: assignment.submission_source,
            manual_pdf_storage_key: assignment.manual_pdf_storage_key,
            manual_pdf_file_name: assignment.manual_pdf_file_name,
            manual_pdf_content_type: assignment.manual_pdf_content_type,
            manual_pdf_file_size_bytes: assignment.manual_pdf_file_size_bytes,
            manual_pdf_uploaded_at: assignment.manual_pdf_uploaded_at,
            manual_pdf_uploaded_by: assignment.manual_pdf_uploaded_by,
            form_academic_year: assignment.form_academic_year,
            approved_form_name: assignment.approved_form_name,
            is_secure: assignment.is_secure,
        }
    }
}

// Bulk assignment DTOs
#[derive(Serialize, Deserialize, Debug)]
pub struct FormAssignment {
    pub enrollment_id: Uuid,
    pub child_id: Uuid,
    pub form_template_id: Uuid,
    #[serde(default)]
    pub is_required: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct BulkAssignFormRequest {
    pub school_id: Uuid,
    pub assignments: Vec<FormAssignment>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct FailedAssignment {
    pub child_id: Uuid,
    pub form_template_id: Uuid,
    pub error: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct BulkAssignFormResponse {
    pub successful: Vec<StudentFormAssignmentResponse>,
    pub failed: Vec<FailedAssignment>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ListByTemplateQuery {
    pub school_id: Uuid,
    pub form_template_id: Option<Uuid>,
    pub status: Option<String>,
    pub search: Option<String>,
}

#[derive(Serialize, Debug)]
pub struct FormAssignmentDetailItem {
    pub id: Uuid,
    pub child_id: Uuid,
    pub form_template_id: Uuid,
    pub form_name: String,
    pub status: Option<String>,
    pub student_name: String,
    pub parent_id: Option<Uuid>,
    pub parent_name: String,
    pub parent_email: String,
    pub classroom_name: Option<String>,
    pub assigned_at: Option<NaiveDateTime>,
    pub is_secure: bool,
}

#[derive(Deserialize, Debug)]
pub struct UpdateAssignmentSecureRequest {
    pub school_id: Uuid,
    pub is_secure: bool,
}

#[derive(Deserialize, Debug)]
pub struct BulkSecureRequest {
    pub school_id: Uuid,
    pub assignment_ids: Vec<Uuid>,
    pub is_secure: bool,
}

#[derive(Serialize, Debug)]
pub struct BulkSecureResponse {
    pub updated_count: u64,
}

// Assign form to all active students in a school
#[derive(Serialize, Deserialize, Debug)]
pub struct AssignFormToSchoolStudentsRequest {
    pub school_id: Uuid,
    pub form_template_id: Uuid,
    #[serde(default)]
    pub is_required: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct AssignFormToSchoolStudentsResponse {
    pub school_id: Uuid,
    pub form_template_id: Uuid,
    pub total_active_students: i64,
    pub students_already_assigned: i64,
    pub newly_assigned: i64,
    pub failed_assignments: i64,
    pub successful: Vec<StudentFormAssignmentResponse>,
    pub failed: Vec<FailedAssignment>,
}

// Assign form to all active students in a class
#[derive(Serialize, Deserialize, Debug)]
pub struct AssignFormToClassStudentsRequest {
    pub school_id: Uuid,
    pub class_id: Uuid,
    pub form_template_id: Uuid,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ManualPdfUploadIntentRequest {
    pub assignment_id: Uuid,
    pub school_id: Uuid,
    pub file_size_bytes: i64,
    pub content_type: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ManualPdfUploadIntentResponse {
    pub storage_key: String,
    pub upload_url: String,
    pub expires_in_seconds: u64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ManualPdfCompleteUploadRequest {
    pub storage_key: String,
    pub file_name: String,
    pub file_size_bytes: i64,
    pub uploaded_by: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct AssignFormToClassStudentsResponse {
    pub school_id: Uuid,
    pub class_id: Uuid,
    pub form_template_id: Uuid,
    pub total_active_students: i64,
    pub students_already_assigned: i64,
    pub newly_assigned: i64,
    pub failed_assignments: i64,
    pub successful: Vec<StudentFormAssignmentResponse>,
    pub failed: Vec<FailedAssignment>,
}

#[derive(Debug, Deserialize)]
pub struct HardDeleteStudentFormAssignmentRequest {
    pub school_id: Uuid,
    pub reason: String,
}