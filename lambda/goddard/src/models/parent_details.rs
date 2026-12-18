use serde::Serialize;
use chrono::NaiveDate;
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct ParentDetailsResponse {
    pub parent_id: Uuid,
    pub parent_email: String,
    pub parent_first_name: String,
    pub parent_last_name: String,
    pub parent_phone_number: Option<String>,
    pub parent_address: Option<String>,
    pub parent_relation_type: Option<String>,
    pub signed_status: String,
    pub children: Vec<ParentChild>,
}

#[derive(Debug, Serialize)]
pub struct ParentChild {
    pub child_id: Uuid,
    pub child_full_name: String,
    pub child_dob: Option<NaiveDate>,
    pub child_status: Option<String>,
    pub gender: Option<String>,
    pub enrollment_id: Uuid,
    pub classroom_id: Uuid,
    pub classroom_name: String,
    pub parent_type: String,  // "primary_parent" or "secondary_parent"
    pub forms: Vec<ParentChildForm>,
}

#[derive(Debug, Serialize)]
pub struct ParentChildForm {
    pub form_id: String, // Format: "form_{uuid}"
    pub student_form_assignment_id: Uuid,
    pub fillout_form_id: Option<String>,
    pub due_date: Option<String>, // Format: DD-MM-YYYY
    pub form_name: String,
    pub status: String,
    pub is_required: bool,
    pub is_secure: bool,
    pub recent_edit_link: Option<String>,
    pub recent_pdf_link: Option<String>,
    pub approved_by: Option<Uuid>,
    pub approved_on: Option<chrono::NaiveDateTime>,
    pub assigned_at: Option<String>, // Format: DD-MM-YYYY
    pub manual_pdf_uploaded_at: Option<chrono::NaiveDateTime>,
    pub approved_form_name: Option<String>,
    pub form_academic_year: Option<String>,
}

// Database row structure for query results
#[derive(Debug)]
pub struct ParentDetailsRow {
    pub parent_id: Uuid,
    pub parent_email: String,
    pub parent_first_name: String,
    pub parent_last_name: String,
    pub parent_phone_number: Option<String>,
    pub parent_address: Option<String>,
    pub parent_relation_type: Option<String>,
    pub signed_status: String,
    pub child_id: Option<Uuid>,
    pub child_first_name: Option<String>,
    pub child_last_name: Option<String>,
    pub child_dob: Option<NaiveDate>,
    pub child_status: Option<String>,
    pub child_gender: Option<String>,
    pub child_parent_id: Option<Uuid>,           // Child's primary parent_id
    pub child_secondary_parent_id: Option<Uuid>, // Child's secondary_parent_id
    pub enrollment_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub classroom_name: Option<String>,
    pub student_form_assignment_id: Option<Uuid>,
    pub form_template_id: Option<Uuid>,
    pub form_name: Option<String>,
    pub fillout_form_id: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub status: Option<String>,
    pub is_required: Option<bool>,
    pub is_secure: Option<bool>,
    pub recent_edit_link: Option<String>,
    pub recent_pdf_link: Option<String>,
    pub approved_by: Option<Uuid>,
    pub approved_on: Option<chrono::NaiveDateTime>,
    pub assigned_at: Option<chrono::NaiveDateTime>,
    pub submission_source: Option<String>,
    pub manual_pdf_storage_key: Option<String>,
    pub manual_pdf_uploaded_at: Option<chrono::NaiveDateTime>,
    pub approved_form_name: Option<String>,
    pub form_academic_year: Option<String>,
}