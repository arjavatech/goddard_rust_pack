use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{NaiveDateTime, NaiveDate};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FormTemplate {
    pub id: Uuid,
    pub school_id: Uuid,
    pub form_name: String,
    pub form_type: Option<String>,
    pub fillout_form_id: Option<String>, // Stores the Fillout form ID/URL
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
}

#[derive(Debug, Deserialize)]
pub struct CreateFormTemplateRequest {
    pub school_id: Uuid,
    pub form_name: String,
    pub fillout_form_id: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub status: Option<String>,
    pub is_secure: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateFormTemplateRequest {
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
pub struct DeleteFormTemplateParams {
    pub form_id: Uuid,
    pub school_id: Uuid,
}

#[derive(Debug, Serialize)]
pub struct FormTemplateResponse {
    pub id: Uuid,
    pub school_id: Uuid,
    pub form_name: String,
    pub form_type: Option<String>,
    pub fillout_form_id: Option<String>,
    pub pdf_file_name: Option<String>,
    pub pdf_content_type: Option<String>,
    pub pdf_file_size_bytes: Option<i64>,
    pub due_date: Option<NaiveDate>,
    pub status: Option<String>,
    pub is_required: Option<bool>,
    pub display_order: Option<i32>,
    pub is_secure: bool,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}

#[derive(Debug, Serialize)]
pub struct FormTemplateListResponse {
    pub id: Uuid,
    pub school_id: Uuid,
    pub form_name: String,
    pub form_type: Option<String>,
    pub fillout_form_id: Option<String>,
    pub pdf_file_name: Option<String>,
    pub pdf_content_type: Option<String>,
    pub pdf_file_size_bytes: Option<i64>,
    pub due_date: Option<NaiveDate>,
    pub status: Option<String>,
    pub is_required: Option<bool>,
    pub display_order: Option<i32>,
    pub is_secure: bool,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(serde::Serialize)]
pub struct DeleteFormTemplateResponse {
    pub message: String,
    pub form_id: Uuid,
    pub school_id: Uuid,
}

impl From<FormTemplate> for FormTemplateResponse {
    fn from(form_template: FormTemplate) -> Self {
        Self {
            id: form_template.id,
            school_id: form_template.school_id,
            form_name: form_template.form_name,
            form_type: form_template.form_type,
            fillout_form_id: form_template.fillout_form_id,
            pdf_file_name: form_template.pdf_file_name,
            pdf_content_type: form_template.pdf_content_type,
            pdf_file_size_bytes: form_template.pdf_file_size_bytes,
            due_date: form_template.due_date,
            status: form_template.status,
            is_required: form_template.is_required,
            display_order: form_template.display_order,
            is_secure: form_template.is_secure,
            created_at: form_template.created_at,
            updated_at: form_template.updated_at,
        }
    }
}

impl From<FormTemplate> for FormTemplateListResponse {
    fn from(form_template: FormTemplate) -> Self {
        Self {
            id: form_template.id,
            school_id: form_template.school_id,
            form_name: form_template.form_name,
            form_type: form_template.form_type,
            fillout_form_id: form_template.fillout_form_id,
            pdf_file_name: form_template.pdf_file_name,
            pdf_content_type: form_template.pdf_content_type,
            pdf_file_size_bytes: form_template.pdf_file_size_bytes,
            due_date: form_template.due_date,
            status: form_template.status,
            is_required: form_template.is_required,
            display_order: form_template.display_order,
            is_secure: form_template.is_secure,
            created_at: form_template.created_at,
        }
    }
}
