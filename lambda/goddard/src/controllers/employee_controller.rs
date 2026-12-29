#[allow(unused_imports)]
use axum::Extension;
use axum::{
    extract::{Multipart, Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

use crate::error::error_types::AppError;
use crate::middleware::auth::{check_permission_admin_or_superadmin, AuthContext};
use crate::models::schema::UserRole;
use crate::utils::ValidationUtils;
use crate::models::document_request::{
    CompleteUploadRequest, FileAccessResponse, UploadIntentRequest, UploadIntentResponse,
};
use crate::models::employee::{
    AssignAdminFormRequest, AssignEmployeeFormRequest, AssignEmployeeFormToSchoolRequest, AssignVendorFormRequest,
    BulkCreateEmployeesRequest, BulkEmployeeFormReminderRequest, BulkEmployeeInput,
    CreateEmployeeFormTemplateRequest, DeleteEmployeeFormAssignmentParams,
    DeleteEmployeeFormTemplateParams, EmployeeFormAssignment, EmployeeFormAssignmentQueryParams,
    EmployeeFormTemplate, EmployeeInviteRequest, EmployeeManualPdfUploadIntentRequest,
    EmployeeManualPdfUploadIntentResponse, EmployeeManualPdfCompleteUploadRequest,
    EmployeeQueryParams, MyFormAssignmentsQuery, ResendEmployeeInviteRequest,
    BulkReviewEmployeeFormAssignmentRequest, ReviewEmployeeFormRequest,
    RevokeEmployeeFormAssignmentRequest, UpdateEmployeeFormMetadataRequest,
    UpdateEmployeeFormTemplateRequest, UpdateEmployeeRequest,
    ListEmployeeFormsByTemplateQuery, EmployeeFormAssignmentDetailItem, SchoolMembersQuery,
    HardDeleteEmployeeFormAssignmentRequest,
    BulkDeleteEmployeeFormAssignmentRequest,
    UpdateEmployeeAssignmentSecureRequest,
    BulkEmployeeSecureRequest, BulkEmployeeSecureResponse,
};
use crate::models::offer_letter::OfferLetterInviteRequest;
use crate::models::form_review_queue::{EmployeeFormReviewQueueItem, FormReviewQueueQuery};
use crate::services::employee_service::EmployeeService;
use crate::services::upload_service::UploadService;
use crate::middleware::auth::check_permission_school_access;

#[derive(Deserialize)]
pub struct SchoolQuery {
    pub school_id: Uuid,
}

// ─── Query params ─────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct SchoolIdQuery {
    pub school_id: Option<Uuid>,
}

#[derive(Deserialize)]
pub struct TemplatePdfQuery {
    pub school_id: Option<Uuid>,
    pub download: Option<bool>,
}

// ─── Simple response shapes ──────────────────────────────────────────────────

#[derive(Serialize)]
pub struct MessageResponse {
    pub message: String,
}

// ─── Employee handlers ───────────────────────────────────────────────────────

pub async fn invite_employee(
    State(svc): State<Arc<EmployeeService>>,
    Extension(upload_svc): Extension<Arc<UploadService>>,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, AppError> {
    let mut data_str = String::new();
    let mut pic_bytes: Option<Vec<u8>> = None;
    let mut pic_content_type = String::from("image/jpeg");

    while let Some(field) = multipart.next_field().await
        .map_err(|e| AppError::Validation(format!("Multipart error: {}", e)))?
    {
        match field.name() {
            Some("data") => {
                data_str = field.text().await
                    .map_err(|e| AppError::Validation(format!("Failed to read data: {}", e)))?;
            }
            Some("profile_pic") => {
                if let Some(ct) = field.content_type() { pic_content_type = ct.to_string(); }
                pic_bytes = Some(field.bytes().await
                    .map_err(|e| AppError::Validation(format!("Failed to read file: {}", e)))?
                    .to_vec());
            }
            _ => {}
        }
    }

    if data_str.is_empty() {
        return Err(AppError::Validation("Missing required field: data".to_string()));
    }
    let payload: EmployeeInviteRequest = serde_json::from_str(&data_str)
        .map_err(|e| AppError::Validation(format!("Invalid JSON in data field: {}", e)))?;

    let resp = svc.invite_employee(payload).await?;

    if let Some(bytes) = pic_bytes {
        if !bytes.is_empty() {
            if let Ok(upload_result) = upload_svc.upload_profile_picture(resp.user_id, bytes, &pic_content_type).await {
                let _ = svc.update_profile_pic_url(resp.user_id, &upload_result.s3_url).await;
            }
        }
    }

    Ok((StatusCode::CREATED, Json(resp)))
}

pub async fn invite_with_offer_letter(
    State(svc): State<Arc<EmployeeService>>,
    Extension(upload_svc): Extension<Arc<UploadService>>,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, AppError> {
    let mut data_str = String::new();
    let mut pic_bytes: Option<Vec<u8>> = None;
    let mut pic_content_type = String::from("image/jpeg");

    while let Some(field) = multipart.next_field().await
        .map_err(|e| AppError::Validation(format!("Multipart error: {}", e)))?
    {
        match field.name() {
            Some("data") => {
                data_str = field.text().await
                    .map_err(|e| AppError::Validation(format!("Failed to read data: {}", e)))?;
            }
            Some("profile_pic") => {
                if let Some(ct) = field.content_type() { pic_content_type = ct.to_string(); }
                pic_bytes = Some(field.bytes().await
                    .map_err(|e| AppError::Validation(format!("Failed to read file: {}", e)))?
                    .to_vec());
            }
            _ => {}
        }
    }

    if data_str.is_empty() {
        return Err(AppError::Validation("Missing required field: data".to_string()));
    }
    let payload: OfferLetterInviteRequest = serde_json::from_str(&data_str)
        .map_err(|e| AppError::Validation(format!("Invalid JSON in data field: {}", e)))?;

    let resp = svc.invite_with_offer_letter(payload).await?;

    if let Some(bytes) = pic_bytes {
        if !bytes.is_empty() {
            if let Ok(upload_result) = upload_svc.upload_profile_picture(resp.user_id, bytes, &pic_content_type).await {
                let _ = svc.update_profile_pic_url(resp.user_id, &upload_result.s3_url).await;
            }
        }
    }

    Ok((StatusCode::CREATED, Json(resp)))
}

pub async fn bulk_create_employees(
    State(svc): State<Arc<EmployeeService>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, AppError> {
    let mut school_id = None;
    let mut csv_bytes = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::Validation(format!("Failed to read multipart field: {}", e)))?
    {
        match field.name() {
            Some("school_id") => {
                let value = field.text().await.map_err(|e| {
                    AppError::Validation(format!("Failed to read school_id: {}", e))
                })?;
                school_id = Some(Uuid::parse_str(value.trim()).map_err(|_| {
                    AppError::Validation("school_id must be a valid UUID".to_string())
                })?);
            }
            Some("file") => {
                csv_bytes = Some(
                    field
                        .bytes()
                        .await
                        .map_err(|e| {
                            AppError::Validation(format!("Failed to read CSV file: {}", e))
                        })?
                        .to_vec(),
                );
            }
            _ => {}
        }
    }

    let school_id = school_id
        .ok_or_else(|| AppError::Validation("Missing required field: school_id".to_string()))?;
    let csv_bytes = csv_bytes
        .ok_or_else(|| AppError::Validation("Missing required field: file".to_string()))?;

    let mut reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .trim(csv::Trim::All)
        .from_reader(csv_bytes.as_slice());
    let mut employees = Vec::new();
    for (index, row) in reader.deserialize::<BulkEmployeeInput>().enumerate() {
        employees.push(row.map_err(|e| {
            AppError::Validation(format!("CSV row {} is invalid: {}", index + 2, e))
        })?);
    }

    let payload = BulkCreateEmployeesRequest {
        school_id,
        employees,
    };
    check_permission_admin_or_superadmin(&auth, &payload.school_id)?;
    let response = svc.bulk_create_employees(payload).await?;
    Ok((StatusCode::CREATED, Json(response)))
}
pub async fn resend_employee_invite(
    State(svc): State<Arc<EmployeeService>>,
    Path(employee_id): Path<Uuid>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    Json(payload): Json<ResendEmployeeInviteRequest>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_admin_or_superadmin(&auth, &payload.school_id)?;
    Ok((
        StatusCode::OK,
        Json(
            svc.resend_employee_invite(employee_id, payload.school_id)
                .await?,
        ),
    ))
}

pub async fn get_employees(
    State(svc): State<Arc<EmployeeService>>,
    Query(params): Query<EmployeeQueryParams>,
) -> Result<impl IntoResponse, AppError> {
    let school_id = params
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".to_string()))?;
    let employees = svc.get_employees(school_id).await?;
    Ok((StatusCode::OK, Json(employees)))
}

pub async fn get_employee_by_id(
    State(svc): State<Arc<EmployeeService>>,
    Path(employee_id): Path<Uuid>,
    Query(params): Query<SchoolIdQuery>,
) -> Result<impl IntoResponse, AppError> {
    let school_id = params
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".to_string()))?;
    let employee = svc.get_employee_by_id(employee_id, school_id).await?;
    Ok((StatusCode::OK, Json(employee)))
}

pub async fn update_employee(
    State(svc): State<Arc<EmployeeService>>,
    Path(employee_id): Path<Uuid>,
    Query(params): Query<SchoolIdQuery>,
    Json(payload): Json<UpdateEmployeeRequest>,
) -> Result<impl IntoResponse, AppError> {
    let school_id = params
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".to_string()))?;
    let employee = svc.update_employee(employee_id, school_id, payload).await?;
    Ok((StatusCode::OK, Json(employee)))
}

pub async fn deactivate_employee(
    State(svc): State<Arc<EmployeeService>>,
    Path(employee_id): Path<Uuid>,
    Query(params): Query<SchoolIdQuery>,
) -> Result<impl IntoResponse, AppError> {
    let school_id = params
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".to_string()))?;
    svc.deactivate_employee(employee_id, school_id).await?;
    Ok((
        StatusCode::OK,
        Json(MessageResponse {
            message: "Employee deactivated successfully".to_string(),
        }),
    ))
}

pub async fn activate_employee(
    State(svc): State<Arc<EmployeeService>>,
    Path(employee_id): Path<Uuid>,
    Query(params): Query<SchoolIdQuery>,
) -> Result<impl IntoResponse, AppError> {
    let school_id = params
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".to_string()))?;
    svc.activate_employee(employee_id, school_id).await?;
    Ok((
        StatusCode::OK,
        Json(MessageResponse {
            message: "Employee activated successfully".to_string(),
        }),
    ))
}

pub async fn get_current_employee(
    State(svc): State<Arc<EmployeeService>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    Query(params): Query<SchoolIdQuery>,
) -> Result<impl IntoResponse, AppError> {
    let school_id = params
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".to_string()))?;
    if auth.user_id != Uuid::nil() && auth.school_id != school_id {
        return Err(AppError::Authorization("Access denied to school".to_string()));
    }
    let employee = svc.get_current_employee(auth.user_id, school_id).await?;
    Ok((StatusCode::OK, Json(employee)))
}

pub async fn get_employee_forms(
    State(svc): State<Arc<EmployeeService>>,
    Path(employee_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let assignments = svc.get_assignments_by_employee(employee_id).await?;
    Ok((StatusCode::OK, Json(assignments)))
}

// ─── Employee Form Template handlers ────────────────────────────────────────

pub async fn create_employee_form_template(
    State(svc): State<Arc<EmployeeService>>,
    Json(payload): Json<CreateEmployeeFormTemplateRequest>,
) -> Result<impl IntoResponse, AppError> {
    let template = svc.create_form_template(payload).await?;
    Ok((StatusCode::CREATED, Json(template)))
}

pub async fn get_employee_form_templates(
    State(svc): State<Arc<EmployeeService>>,
    Query(params): Query<SchoolIdQuery>,
) -> Result<impl IntoResponse, AppError> {
    let school_id = params
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".to_string()))?;
    let templates = svc.get_form_templates(school_id).await?;
    Ok((StatusCode::OK, Json(templates)))
}

pub async fn update_employee_form_template(
    State(svc): State<Arc<EmployeeService>>,
    Json(payload): Json<UpdateEmployeeFormTemplateRequest>,
) -> Result<impl IntoResponse, AppError> {
    let template = svc.update_form_template(payload).await?;
    Ok((StatusCode::OK, Json(template)))
}

pub async fn delete_employee_form_template(
    State(svc): State<Arc<EmployeeService>>,
    Query(params): Query<DeleteEmployeeFormTemplateParams>,
) -> Result<impl IntoResponse, AppError> {
    svc.delete_form_template(params.form_id, params.school_id)
        .await?;
    Ok((
        StatusCode::OK,
        Json(MessageResponse {
            message: "Employee form template deleted successfully".to_string(),
        }),
    ))
}

pub async fn employee_template_pdf_upload_intent(
    State(svc): State<Arc<EmployeeService>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Query(query): Query<TemplatePdfQuery>,
    Json(body): Json<UploadIntentRequest>,
) -> Result<Json<UploadIntentResponse>, AppError> {
    let school_id = query
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".into()))?;
    check_permission_admin_or_superadmin(&auth, &school_id)?;
    Ok(Json(
        svc.employee_template_pdf_upload_intent(id, school_id, &body)
            .await?,
    ))
}

pub async fn complete_employee_template_pdf_upload(
    State(svc): State<Arc<EmployeeService>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Query(query): Query<TemplatePdfQuery>,
    Json(body): Json<CompleteUploadRequest>,
) -> Result<Json<EmployeeFormTemplate>, AppError> {
    let school_id = query
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".into()))?;
    check_permission_admin_or_superadmin(&auth, &school_id)?;
    Ok(Json(
        svc.complete_employee_template_pdf_upload(id, school_id, &body)
            .await?,
    ))
}

pub async fn employee_template_pdf_url(
    State(svc): State<Arc<EmployeeService>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Query(query): Query<TemplatePdfQuery>,
) -> Result<Json<FileAccessResponse>, AppError> {
    let school_id = query
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".into()))?;
    check_permission_admin_or_superadmin(&auth, &school_id)?;
    Ok(Json(
        svc.employee_template_pdf_access_url(id, school_id, query.download.unwrap_or(false))
            .await?,
    ))
}

pub async fn remove_employee_template_pdf(
    State(svc): State<Arc<EmployeeService>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Query(query): Query<TemplatePdfQuery>,
) -> Result<impl IntoResponse, AppError> {
    let school_id = query
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".into()))?;
    check_permission_admin_or_superadmin(&auth, &school_id)?;
    svc.remove_employee_template_pdf(id, school_id).await?;
    Ok((
        StatusCode::OK,
        Json(MessageResponse {
            message: "PDF template removed".into(),
        }),
    ))
}

// ─── Employee Form Assignment handlers ──────────────────────────────────────

pub async fn assign_employee_form(
    State(svc): State<Arc<EmployeeService>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    Json(payload): Json<AssignEmployeeFormRequest>,
) -> Result<impl IntoResponse, AppError> {
    let assigned_by = auth.user_id;
    let assignment = svc.assign_form(payload, assigned_by).await?;
    Ok((StatusCode::CREATED, Json(assignment)))
}

pub async fn assign_employee_form_to_school(
    State(svc): State<Arc<EmployeeService>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    Json(payload): Json<AssignEmployeeFormToSchoolRequest>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_admin_or_superadmin(&auth, &payload.school_id)?;
    let response = svc
        .assign_form_to_all_employees(payload, auth.user_id)
        .await?;
    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn assign_staff_form_to_school(
    State(svc): State<Arc<EmployeeService>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    Json(payload): Json<AssignEmployeeFormToSchoolRequest>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_admin_or_superadmin(&auth, &payload.school_id)?;
    let response = svc.assign_form_to_all_staff(payload, auth.user_id).await?;
    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn assign_admin_form(
    State(svc): State<Arc<EmployeeService>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    Json(payload): Json<AssignAdminFormRequest>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_admin_or_superadmin(&auth, &payload.school_id)?;
    let assignment = svc.assign_admin_form(payload, auth.user_id).await?;
    Ok((StatusCode::CREATED, Json(assignment)))
}

pub async fn assign_vendor_employee_form(
    State(svc): State<Arc<EmployeeService>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    Json(payload): Json<AssignVendorFormRequest>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_admin_or_superadmin(&auth, &payload.school_id)?;
    let assignment = svc.assign_vendor_form(payload, auth.user_id).await?;
    Ok((StatusCode::CREATED, Json(assignment)))
}

pub async fn get_my_form_assignments(
    State(svc): State<Arc<EmployeeService>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    Query(_params): Query<MyFormAssignmentsQuery>,
) -> Result<impl IntoResponse, AppError> {
    let assignments = svc.get_my_form_assignments(auth.user_id).await?;
    Ok((StatusCode::OK, Json(assignments)))
}

pub async fn get_employee_form_assignments(
    State(svc): State<Arc<EmployeeService>>,
    Extension(_auth): Extension<AuthContext>,
    Query(params): Query<EmployeeFormAssignmentQueryParams>,
) -> Result<impl IntoResponse, AppError> {
    if let Some(user_id) = params.user_id {
        let assignments = svc.get_my_form_assignments(user_id).await?;
        return Ok((
            StatusCode::OK,
            Json(serde_json::to_value(assignments).unwrap_or_default()),
        ));
    }
    if let Some(employee_id) = params.employee_id {
        let assignments = svc.get_assignments_by_employee(employee_id).await?;
        return Ok((
            StatusCode::OK,
            Json(serde_json::to_value(assignments).unwrap_or_default()),
        ));
    }
    if let Some(school_id) = params.school_id {
        // Admin-only endpoint; always show all assignments including secure
        let assignments = svc.get_assignments_by_school(school_id, true).await?;
        return Ok((
            StatusCode::OK,
            Json(serde_json::to_value(assignments).unwrap_or_default()),
        ));
    }
    Err(AppError::Validation(
        "Either school_id or employee_id is required".to_string(),
    ))
}

pub async fn get_employee_form_review_queue(
    State(svc): State<Arc<EmployeeService>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    Query(query): Query<FormReviewQueueQuery>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_admin_or_superadmin(&auth, &query.school_id)?;
    let items: Vec<EmployeeFormReviewQueueItem> = svc.get_review_queue(&query).await?;
    Ok((StatusCode::OK, Json(items)))
}

pub async fn review_employee_form_assignment(
    State(svc): State<Arc<EmployeeService>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    Json(payload): Json<ReviewEmployeeFormRequest>,
) -> Result<impl IntoResponse, AppError> {
    let reviewer_id = auth.user_id;
    let assignment = svc.review_assignment(payload, reviewer_id).await?;
    Ok((StatusCode::OK, Json(assignment)))
}

pub async fn bulk_review_employee_form_assignments(
    State(svc): State<Arc<EmployeeService>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    Json(request): Json<BulkReviewEmployeeFormAssignmentRequest>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_admin_or_superadmin(&auth, &request.school_id)?;
    let is_elevated = matches!(auth.role, UserRole::SuperAdmin);
    let result = svc.bulk_review_employee_form_assignments(request, auth.user_id, is_elevated).await?;
    Ok((StatusCode::OK, Json(result)))
}

pub async fn delete_employee_form_assignment(
    State(svc): State<Arc<EmployeeService>>,
    Query(params): Query<DeleteEmployeeFormAssignmentParams>,
) -> Result<impl IntoResponse, AppError> {
    svc.delete_assignment(params.assignment_id, params.school_id)
        .await?;
    Ok((
        StatusCode::OK,
        Json(MessageResponse {
            message: "Employee form assignment deleted successfully".to_string(),
        }),
    ))
}

pub async fn bulk_delete_employee_form_assignments(
    State(svc): State<Arc<EmployeeService>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    Json(request): Json<BulkDeleteEmployeeFormAssignmentRequest>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_admin_or_superadmin(&auth, &request.school_id)?;
    let is_elevated = matches!(auth.role, UserRole::SuperAdmin);
    let result = svc.bulk_delete_employee_form_assignments(request, is_elevated).await?;
    Ok((StatusCode::OK, Json(result)))
}

pub async fn revoke_employee_form_assignment(
    State(svc): State<Arc<EmployeeService>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    Json(req): Json<RevokeEmployeeFormAssignmentRequest>,
) -> Result<impl IntoResponse, AppError> {
    let (school_id, _, _, _) = svc.get_assignment_details(req.assignment_id).await?;
    check_permission_admin_or_superadmin(&auth, &school_id)?;
    let result = svc.revoke_assignment(req).await?;
    Ok((StatusCode::OK, Json(result)))
}

pub async fn update_employee_form_metadata(
    State(svc): State<Arc<EmployeeService>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateEmployeeFormMetadataRequest>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_admin_or_superadmin(&auth, &body.school_id)?;
    let result = svc.update_form_metadata(id, body.school_id, body).await?;
    Ok((StatusCode::OK, Json(result)))
}

// ─── Employee Form Submission webhook ───────────────────────────────────────

#[derive(Deserialize)]
pub struct EmployeeFormWebhookQuery {
    // May be absent when Advanced mode sends it in the JSON body instead
    pub employee_form_assignment_id: Option<Uuid>,
}

#[derive(Deserialize)]
pub struct EmployeeFormWebhookPayload {
    // Advanced webhook mode sends this in the body; Simple mode puts it in URL params
    pub employee_form_assignment_id: Option<Uuid>,
    // Fillout's simple/flat webhook mode doesn't include this — generated as fallback
    pub fillout_submission_id: Option<String>,
    pub form_data: Option<serde_json::Value>,
    pub metadata: Option<serde_json::Value>,
    pub edit_link: Option<String>,
    pub pdf_link: Option<String>,
    /// Fillout's original submission instant. The backend converts this to the
    /// owning school's configured local wall-clock time before persisting it.
    pub submitted_at: Option<chrono::DateTime<chrono::Utc>>,
}

pub async fn employee_form_submission_webhook(
    State(svc): State<Arc<EmployeeService>>,
    headers: HeaderMap,
    Query(query): Query<EmployeeFormWebhookQuery>,
    Json(payload): Json<EmployeeFormWebhookPayload>,
) -> Result<impl IntoResponse, AppError> {
    let api_key = headers
        .get("x-api-key")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| AppError::Authentication("Missing X-API-Key header".to_string()))?;

    let expected = std::env::var("OWNER_API_KEY")
        .map_err(|_| AppError::Internal("OWNER_API_KEY not configured".to_string()))?;

    if api_key != expected {
        return Err(AppError::Authentication("Invalid API key".to_string()));
    }

    let assignment_id = query.employee_form_assignment_id
        .or(payload.employee_form_assignment_id)
        .ok_or_else(|| AppError::Validation("employee_form_assignment_id is required".to_string()))?;

    let submission_id = payload.fillout_submission_id
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    let submission = svc
        .handle_form_webhook(
            assignment_id,
            &submission_id,
            payload.form_data.as_ref(),
            payload.metadata.as_ref(),
            payload.edit_link.as_deref(),
            payload.pdf_link.as_deref(),
            payload.submitted_at,
        )
        .await?;
    Ok((StatusCode::OK, Json(submission)))
}

// ─── Bulk reminders ─────────────────────────────────────────────────────────

pub async fn send_bulk_employee_form_reminders(
    State(svc): State<Arc<EmployeeService>>,
    Json(payload): Json<BulkEmployeeFormReminderRequest>,
) -> Result<impl IntoResponse, AppError> {
    let result = svc.send_bulk_reminders(payload).await?;
    Ok((StatusCode::OK, Json(result)))
}

pub async fn employee_manual_pdf_upload_intent(
    State(svc): State<Arc<EmployeeService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id_str): Path<String>,
    Json(body): Json<EmployeeManualPdfUploadIntentRequest>,
) -> Result<Json<EmployeeManualPdfUploadIntentResponse>, AppError> {
    let _id = ValidationUtils::validate_uuid(&id_str)?;
    check_permission_school_access(&auth, &body.school_id)?;
    Ok(Json(svc.create_employee_manual_pdf_upload_intent(body).await?))
}

pub async fn employee_manual_pdf_complete_upload(
    State(svc): State<Arc<EmployeeService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id_str): Path<String>,
    Json(body): Json<EmployeeManualPdfCompleteUploadRequest>,
) -> Result<Json<EmployeeFormAssignment>, AppError> {
    let id = ValidationUtils::validate_uuid(&id_str)?;
    let school_id = Uuid::parse_str(&body.storage_key.split('/').nth(3).unwrap_or(""))
        .map_err(|_| AppError::Validation("Invalid storage key format".to_string()))?;
    check_permission_school_access(&auth, &school_id)?;
    Ok(Json(svc.complete_employee_manual_pdf_upload(id, school_id, body, auth.user_id, None).await?))
}

pub async fn get_employee_manual_pdf_url(
    State(svc): State<Arc<EmployeeService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id_str): Path<String>,
    Query(q): Query<SchoolQuery>,
) -> Result<Json<FileAccessResponse>, AppError> {
    let id = ValidationUtils::validate_uuid(&id_str)?;
    check_permission_school_access(&auth, &q.school_id)?;
    let is_elevated = matches!(auth.role, UserRole::SuperAdmin);
    if !is_elevated && svc.get_assignment_is_secure(id, q.school_id).await? {
        return Err(AppError::Authorization("Access to this secure assignment is restricted".to_string()));
    }
    let url = svc.get_employee_manual_pdf_access_url(id, q.school_id).await?;
    Ok(Json(FileAccessResponse { url, expires_in_seconds: 300 }))
}

pub async fn delete_employee_manual_pdf(
    State(svc): State<Arc<EmployeeService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id_str): Path<String>,
    Query(q): Query<SchoolQuery>,
) -> Result<Json<EmployeeFormAssignment>, AppError> {
    let id = ValidationUtils::validate_uuid(&id_str)?;
    check_permission_school_access(&auth, &q.school_id)?;
    Ok(Json(svc.remove_employee_manual_pdf(id, q.school_id).await?))
}

pub async fn upload_employee_manual_pdf(
    State(svc): State<Arc<EmployeeService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id_str): Path<String>,
    Query(q): Query<SchoolQuery>,
    mut multipart: Multipart,
) -> Result<Json<EmployeeFormAssignment>, AppError> {
    let id = ValidationUtils::validate_uuid(&id_str)?;
    check_permission_school_access(&auth, &q.school_id)?;

    let mut file_bytes = Vec::new();
    let mut file_name = String::new();
    let mut uploaded_by = String::new();
    let mut approved_form_name: Option<String> = None;

    while let Some(field) = multipart.next_field().await.map_err(|_| AppError::Validation("Invalid multipart data".to_string()))? {
        let name = field.name().unwrap_or("").to_string();

        match name.as_str() {
            "file" => {
                file_name = field.file_name().unwrap_or("document.pdf").to_string();
                file_bytes = field.bytes().await.map_err(|_| AppError::Validation("Failed to read file".to_string()))?.to_vec();
            }
            "uploaded_by" => {
                uploaded_by = String::from_utf8(field.bytes().await.map_err(|_| AppError::Validation("Failed to read uploaded_by".to_string()))?.to_vec())
                    .unwrap_or_else(|_| auth.email.clone());
            }
            "approved_form_name" => {
                let val = String::from_utf8(field.bytes().await.map_err(|_| AppError::Validation("Failed to read approved_form_name".to_string()))?.to_vec())
                    .unwrap_or_default();
                if !val.is_empty() { approved_form_name = Some(val); }
            }
            _ => {}
        }
    }

    if file_bytes.is_empty() {
        return Err(AppError::Validation("No file provided".to_string()));
    }

    if uploaded_by.is_empty() {
        uploaded_by = auth.email.clone();
    }

    Ok(Json(svc.upload_employee_manual_pdf(id, q.school_id, file_bytes, file_name, uploaded_by, auth.user_id, approved_form_name).await?))
}

pub async fn list_employee_form_assignments_by_template(
    State(svc): State<Arc<EmployeeService>>,
    Extension(auth): Extension<AuthContext>,
    Query(q): Query<ListEmployeeFormsByTemplateQuery>,
) -> Result<Json<Vec<EmployeeFormAssignmentDetailItem>>, AppError> {
    check_permission_admin_or_superadmin(&auth, &q.school_id)?;
    Ok(Json(svc.list_form_assignments_by_template(&q).await?))
}

pub async fn get_school_members(
    State(svc): State<Arc<EmployeeService>>,
    Extension(auth): Extension<AuthContext>,
    Query(q): Query<SchoolMembersQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    check_permission_admin_or_superadmin(&auth, &q.school_id)?;
    let members = svc.get_school_members(q.school_id).await?;
    Ok(Json(serde_json::json!(members)))
}

pub async fn hard_delete_employee_form_assignment(
    State(svc): State<Arc<EmployeeService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Json(body): Json<HardDeleteEmployeeFormAssignmentRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    svc.hard_delete_form_assignment(id, body, &auth).await?;
    Ok((StatusCode::OK, Json(serde_json::json!({ "message": "Assignment removed successfully" }))))
}

pub async fn update_teacher_assignment_secure(
    State(svc): State<Arc<EmployeeService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateEmployeeAssignmentSecureRequest>,
) -> Result<StatusCode, AppError> {
    check_permission_admin_or_superadmin(&auth, &body.school_id)?;
    let is_elevated = matches!(auth.role, UserRole::SuperAdmin);
    if !is_elevated {
        return Err(AppError::Authorization("Elevated access required to change secure flag".to_string()));
    }
    let secured_by = if body.is_secure { Some(auth.user_id) } else { None };
    svc.update_assignment_secure(id, body.school_id, body.is_secure, secured_by).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn update_teacher_assignment_secure_self(
    State(svc): State<Arc<EmployeeService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateEmployeeAssignmentSecureRequest>,
) -> Result<StatusCode, AppError> {
    svc.update_assignment_secure_self(id, body.school_id, body.is_secure, &auth).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn bulk_secure_teacher_assignments(
    State(svc): State<Arc<EmployeeService>>,
    Extension(auth): Extension<AuthContext>,
    Json(body): Json<BulkEmployeeSecureRequest>,
) -> Result<Json<BulkEmployeeSecureResponse>, AppError> {
    check_permission_admin_or_superadmin(&auth, &body.school_id)?;
    let is_elevated = matches!(auth.role, UserRole::SuperAdmin);
    if !is_elevated {
        return Err(AppError::Authorization("Elevated access required to bulk update secure flag".to_string()));
    }
    let secured_by = if body.is_secure { Some(auth.user_id) } else { None };
    let updated_count = svc.bulk_update_secure(&body.assignment_ids, body.school_id, body.is_secure, secured_by).await?;
    Ok(Json(BulkEmployeeSecureResponse { updated_count }))
}
