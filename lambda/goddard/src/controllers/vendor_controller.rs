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
use crate::middleware::auth::{
    check_permission_admin_or_superadmin, check_permission_school_access, AuthContext,
};
use crate::utils::ValidationUtils;
use crate::models::document_request::{
    CompleteUploadRequest, FileAccessResponse, UploadIntentRequest, UploadIntentResponse,
};
use crate::models::vendor::{
    AssignVendorFormRequest, AssignVendorFormToSchoolRequest,
    BulkCreateVendorsRequest, BulkDeleteVendorFormAssignmentRequest,
    BulkReviewVendorFormAssignmentRequest, BulkVendorFormReminderRequest,
    BulkVendorInput, CreateVendorFormTemplateRequest,
    DeleteVendorFormAssignmentParams, DeleteVendorFormTemplateParams,
    HardDeleteVendorFormAssignmentRequest, ListVendorFormsByTemplateQuery,
    MyVendorFormAssignmentsQuery, ResendVendorInviteRequest,
    ReviewVendorFormRequest, RevokeVendorFormAssignmentRequest,
    UpdateVendorFormMetadataRequest, UpdateVendorFormTemplateRequest,
    UpdateVendorRequest, VendorFormAssignment, VendorFormAssignmentDetailItem,
    VendorFormAssignmentQueryParams, VendorFormReviewQueueItem, VendorFormTemplate,
    VendorInviteRequest, VendorManualPdfCompleteUploadRequest,
    VendorManualPdfUploadIntentRequest, VendorManualPdfUploadIntentResponse,
    UpdateVendorOfferLetterRequest, VendorOfferLetterInviteRequest,
    VendorOfferLetterManualUploadCompleteRequest, VendorOfferLetterManualUploadIntentRequest,
    VendorQueryParams, VendorSchoolMembersQuery,
};
use crate::models::form_review_queue::FormReviewQueueQuery;
use crate::models::offer_letter::AdminReviewRequest;
use crate::services::vendor_service::VendorService;

#[derive(Deserialize)]
pub struct VendorSchoolQuery {
    pub school_id: Uuid,
}

#[derive(Deserialize)]
pub struct VendorSchoolIdQuery {
    pub school_id: Option<Uuid>,
}

#[derive(Deserialize)]
pub struct VendorTemplatePdfQuery {
    pub school_id: Option<Uuid>,
    pub download: Option<bool>,
}

#[derive(Serialize)]
pub struct VendorMessageResponse {
    pub message: String,
}

// ─── Vendor CRUD ─────────────────────────────────────────────────────────────

pub async fn invite_vendor(
    State(svc): State<Arc<VendorService>>,
    Json(payload): Json<VendorInviteRequest>,
) -> Result<impl IntoResponse, AppError> {
    let resp = svc.invite_vendor(payload).await?;
    Ok((StatusCode::CREATED, Json(resp)))
}

pub async fn invite_vendor_with_offer_letter(
    State(svc): State<Arc<VendorService>>,
    Json(payload): Json<VendorOfferLetterInviteRequest>,
) -> Result<impl IntoResponse, AppError> {
    let resp = svc.invite_with_offer_letter(payload).await?;
    Ok((StatusCode::CREATED, Json(resp)))
}

pub async fn bulk_create_vendors(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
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
                        .map_err(|e| AppError::Validation(format!("Failed to read CSV: {}", e)))?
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

    check_permission_admin_or_superadmin(&auth, &school_id)?;

    let mut reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .trim(csv::Trim::All)
        .from_reader(csv_bytes.as_slice());
    let mut vendors = Vec::new();
    for (index, row) in reader.deserialize::<BulkVendorInput>().enumerate() {
        vendors.push(row.map_err(|e| {
            AppError::Validation(format!("CSV row {} is invalid: {}", index + 2, e))
        })?);
    }

    let payload = BulkCreateVendorsRequest { school_id, vendors };
    let response = svc.bulk_create_vendors(payload).await?;
    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn resend_vendor_invite(
    State(svc): State<Arc<VendorService>>,
    Path(vendor_id): Path<Uuid>,
    Extension(auth): Extension<AuthContext>,
    Json(payload): Json<ResendVendorInviteRequest>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_admin_or_superadmin(&auth, &payload.school_id)?;
    let resp = svc.resend_vendor_invite(vendor_id, payload.school_id).await?;
    Ok((StatusCode::OK, Json(resp)))
}

pub async fn get_vendors(
    State(svc): State<Arc<VendorService>>,
    Query(params): Query<VendorQueryParams>,
) -> Result<impl IntoResponse, AppError> {
    let school_id = params
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".to_string()))?;
    let vendors = svc.get_vendors(school_id).await?;
    Ok((StatusCode::OK, Json(vendors)))
}

pub async fn get_vendor_by_id(
    State(svc): State<Arc<VendorService>>,
    Path(vendor_id): Path<Uuid>,
    Query(params): Query<VendorSchoolIdQuery>,
) -> Result<impl IntoResponse, AppError> {
    let school_id = params
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".to_string()))?;
    let vendor = svc.get_vendor_by_id(vendor_id, school_id).await?;
    Ok((StatusCode::OK, Json(vendor)))
}

pub async fn update_vendor(
    State(svc): State<Arc<VendorService>>,
    Path(vendor_id): Path<Uuid>,
    Query(params): Query<VendorSchoolIdQuery>,
    Json(payload): Json<UpdateVendorRequest>,
) -> Result<impl IntoResponse, AppError> {
    let school_id = params
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".to_string()))?;
    let vendor = svc.update_vendor(vendor_id, school_id, payload).await?;
    Ok((StatusCode::OK, Json(vendor)))
}

pub async fn deactivate_vendor(
    State(svc): State<Arc<VendorService>>,
    Path(vendor_id): Path<Uuid>,
    Query(params): Query<VendorSchoolIdQuery>,
) -> Result<impl IntoResponse, AppError> {
    let school_id = params
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".to_string()))?;
    svc.deactivate_vendor(vendor_id, school_id).await?;
    Ok((
        StatusCode::OK,
        Json(VendorMessageResponse {
            message: "Vendor deactivated successfully".to_string(),
        }),
    ))
}

pub async fn activate_vendor(
    State(svc): State<Arc<VendorService>>,
    Path(vendor_id): Path<Uuid>,
    Query(params): Query<VendorSchoolIdQuery>,
) -> Result<impl IntoResponse, AppError> {
    let school_id = params
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".to_string()))?;
    svc.activate_vendor(vendor_id, school_id).await?;
    Ok((
        StatusCode::OK,
        Json(VendorMessageResponse {
            message: "Vendor activated successfully".to_string(),
        }),
    ))
}

pub async fn get_current_vendor(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Query(params): Query<VendorSchoolIdQuery>,
) -> Result<impl IntoResponse, AppError> {
    let school_id = params
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".to_string()))?;
    let vendor = svc.get_current_vendor(auth.user_id, school_id).await?;
    Ok((StatusCode::OK, Json(vendor)))
}

pub async fn get_vendor_forms(
    State(svc): State<Arc<VendorService>>,
    Path(vendor_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let assignments = svc.get_assignments_by_vendor(vendor_id).await?;
    Ok((StatusCode::OK, Json(assignments)))
}

// ─── Vendor Form Templates ───────────────────────────────────────────────────

pub async fn create_vendor_form_template(
    State(svc): State<Arc<VendorService>>,
    Json(payload): Json<CreateVendorFormTemplateRequest>,
) -> Result<impl IntoResponse, AppError> {
    let template = svc.create_form_template(payload).await?;
    Ok((StatusCode::CREATED, Json(template)))
}

pub async fn get_vendor_form_templates(
    State(svc): State<Arc<VendorService>>,
    Query(params): Query<VendorSchoolIdQuery>,
) -> Result<impl IntoResponse, AppError> {
    let school_id = params
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".to_string()))?;
    let templates = svc.get_form_templates(school_id).await?;
    Ok((StatusCode::OK, Json(templates)))
}

pub async fn update_vendor_form_template(
    State(svc): State<Arc<VendorService>>,
    Json(payload): Json<UpdateVendorFormTemplateRequest>,
) -> Result<impl IntoResponse, AppError> {
    let template = svc.update_form_template(payload).await?;
    Ok((StatusCode::OK, Json(template)))
}

pub async fn delete_vendor_form_template(
    State(svc): State<Arc<VendorService>>,
    Query(params): Query<DeleteVendorFormTemplateParams>,
) -> Result<impl IntoResponse, AppError> {
    svc.delete_form_template(params.form_id, params.school_id)
        .await?;
    Ok((
        StatusCode::OK,
        Json(VendorMessageResponse {
            message: "Vendor form template deleted successfully".to_string(),
        }),
    ))
}

pub async fn vendor_template_pdf_upload_intent(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Query(query): Query<VendorTemplatePdfQuery>,
    Json(body): Json<UploadIntentRequest>,
) -> Result<Json<UploadIntentResponse>, AppError> {
    let school_id = query
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".into()))?;
    check_permission_admin_or_superadmin(&auth, &school_id)?;
    Ok(Json(
        svc.vendor_template_pdf_upload_intent(id, school_id, &body)
            .await?,
    ))
}

pub async fn complete_vendor_template_pdf_upload(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Query(query): Query<VendorTemplatePdfQuery>,
    Json(body): Json<CompleteUploadRequest>,
) -> Result<Json<VendorFormTemplate>, AppError> {
    let school_id = query
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".into()))?;
    check_permission_admin_or_superadmin(&auth, &school_id)?;
    Ok(Json(
        svc.complete_vendor_template_pdf_upload(id, school_id, &body)
            .await?,
    ))
}

pub async fn vendor_template_pdf_url(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Query(query): Query<VendorTemplatePdfQuery>,
) -> Result<Json<FileAccessResponse>, AppError> {
    let school_id = query
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".into()))?;
    check_permission_admin_or_superadmin(&auth, &school_id)?;
    Ok(Json(
        svc.vendor_template_pdf_access_url(id, school_id, query.download.unwrap_or(false))
            .await?,
    ))
}

pub async fn remove_vendor_template_pdf(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Query(query): Query<VendorTemplatePdfQuery>,
) -> Result<impl IntoResponse, AppError> {
    let school_id = query
        .school_id
        .ok_or_else(|| AppError::Validation("school_id is required".into()))?;
    check_permission_admin_or_superadmin(&auth, &school_id)?;
    svc.remove_vendor_template_pdf(id, school_id).await?;
    Ok((
        StatusCode::OK,
        Json(VendorMessageResponse {
            message: "PDF template removed".into(),
        }),
    ))
}

// ─── Vendor Form Assignments ─────────────────────────────────────────────────

pub async fn assign_vendor_form(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Json(payload): Json<AssignVendorFormRequest>,
) -> Result<impl IntoResponse, AppError> {
    let assignment = svc.assign_form(payload, auth.user_id).await?;
    Ok((StatusCode::CREATED, Json(assignment)))
}

pub async fn assign_vendor_form_to_school(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Json(payload): Json<AssignVendorFormToSchoolRequest>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_admin_or_superadmin(&auth, &payload.school_id)?;
    let response = svc
        .assign_form_to_all_vendors(payload, auth.user_id)
        .await?;
    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn get_my_vendor_form_assignments(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Query(_params): Query<MyVendorFormAssignmentsQuery>,
) -> Result<impl IntoResponse, AppError> {
    let assignments = svc.get_my_form_assignments(auth.user_id).await?;
    Ok((StatusCode::OK, Json(assignments)))
}

pub async fn get_vendor_form_assignments(
    State(svc): State<Arc<VendorService>>,
    Query(params): Query<VendorFormAssignmentQueryParams>,
) -> Result<impl IntoResponse, AppError> {
    if let Some(user_id) = params.user_id {
        let assignments = svc.get_my_form_assignments(user_id).await?;
        return Ok((
            StatusCode::OK,
            Json(serde_json::to_value(assignments).unwrap_or_default()),
        ));
    }
    if let Some(vendor_id) = params.vendor_id {
        let assignments = svc.get_assignments_by_vendor(vendor_id).await?;
        return Ok((
            StatusCode::OK,
            Json(serde_json::to_value(assignments).unwrap_or_default()),
        ));
    }
    if let Some(school_id) = params.school_id {
        let assignments = svc.get_assignments_by_school(school_id).await?;
        return Ok((
            StatusCode::OK,
            Json(serde_json::to_value(assignments).unwrap_or_default()),
        ));
    }
    Err(AppError::Validation(
        "Either school_id or vendor_id is required".to_string(),
    ))
}

pub async fn get_vendor_form_review_queue(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Query(query): Query<FormReviewQueueQuery>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_admin_or_superadmin(&auth, &query.school_id)?;
    let items: Vec<VendorFormReviewQueueItem> = svc.get_review_queue(&query).await?;
    Ok((StatusCode::OK, Json(items)))
}

pub async fn review_vendor_form_assignment(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Json(payload): Json<ReviewVendorFormRequest>,
) -> Result<impl IntoResponse, AppError> {
    let assignment = svc.review_assignment(payload, auth.user_id).await?;
    Ok((StatusCode::OK, Json(assignment)))
}

pub async fn bulk_review_vendor_form_assignments(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Json(request): Json<BulkReviewVendorFormAssignmentRequest>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_admin_or_superadmin(&auth, &request.school_id)?;
    let result = svc
        .bulk_review_vendor_form_assignments(request, auth.user_id)
        .await?;
    Ok((StatusCode::OK, Json(result)))
}

pub async fn delete_vendor_form_assignment(
    State(svc): State<Arc<VendorService>>,
    Query(params): Query<DeleteVendorFormAssignmentParams>,
) -> Result<impl IntoResponse, AppError> {
    svc.delete_assignment(params.assignment_id, params.school_id)
        .await?;
    Ok((
        StatusCode::OK,
        Json(VendorMessageResponse {
            message: "Vendor form assignment deleted successfully".to_string(),
        }),
    ))
}

pub async fn bulk_delete_vendor_form_assignments(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Json(request): Json<BulkDeleteVendorFormAssignmentRequest>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_admin_or_superadmin(&auth, &request.school_id)?;
    let result = svc.bulk_delete_vendor_form_assignments(request).await?;
    Ok((StatusCode::OK, Json(result)))
}

pub async fn revoke_vendor_form_assignment(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Json(req): Json<RevokeVendorFormAssignmentRequest>,
) -> Result<impl IntoResponse, AppError> {
    let (school_id, _, _) = svc.get_assignment_details(req.assignment_id).await?;
    check_permission_admin_or_superadmin(&auth, &school_id)?;
    let result = svc.revoke_assignment(req).await?;
    Ok((StatusCode::OK, Json(result)))
}

pub async fn update_vendor_form_metadata(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateVendorFormMetadataRequest>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_admin_or_superadmin(&auth, &body.school_id)?;
    let result = svc.update_form_metadata(id, body.school_id, body).await?;
    Ok((StatusCode::OK, Json(result)))
}

// ─── Vendor Offer Letter portal routes ───────────────────────────────────────

pub async fn get_vendor_offer_letter_history(
    State(svc): State<Arc<VendorService>>,
    Path(vendor_id): Path<Uuid>,
    Query(params): Query<VendorSchoolQuery>,
) -> Result<impl IntoResponse, AppError> {
    let history = svc.get_vendor_offer_letter_history(vendor_id, params.school_id).await?;
    Ok((StatusCode::OK, Json(history)))
}

pub async fn get_vendor_offer_letter_my_manual_pdf_url(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Query(params): Query<VendorSchoolQuery>,
) -> Result<impl IntoResponse, AppError> {
    let url = svc.get_vendor_offer_letter_manual_pdf_url_for_self(auth.user_id, params.school_id).await?;
    Ok((StatusCode::OK, Json(serde_json::json!({ "url": url }))))
}

pub async fn get_vendor_offer_letter(
    State(svc): State<Arc<VendorService>>,
    Path(vendor_id): Path<Uuid>,
    Query(params): Query<VendorSchoolQuery>,
) -> Result<impl IntoResponse, AppError> {
    let offer = svc.get_vendor_offer_letter(vendor_id, params.school_id).await?;
    Ok((StatusCode::OK, Json(offer)))
}

pub async fn update_vendor_offer_letter(
    State(svc): State<Arc<VendorService>>,
    Path(vendor_id): Path<Uuid>,
    Query(params): Query<VendorSchoolQuery>,
    Json(body): Json<UpdateVendorOfferLetterRequest>,
) -> Result<impl IntoResponse, AppError> {
    let offer = svc.update_vendor_offer_letter(vendor_id, params.school_id, body).await?;
    Ok((StatusCode::OK, Json(offer)))
}

pub async fn send_vendor_offer_letter(
    State(svc): State<Arc<VendorService>>,
    Path(vendor_id): Path<Uuid>,
    Query(params): Query<VendorSchoolQuery>,
) -> Result<impl IntoResponse, AppError> {
    let offer = svc.send_vendor_offer_letter(vendor_id, params.school_id).await?;
    Ok((StatusCode::OK, Json(offer)))
}

pub async fn resend_vendor_offer_letter(
    State(svc): State<Arc<VendorService>>,
    Path(vendor_id): Path<Uuid>,
    Query(params): Query<VendorSchoolQuery>,
) -> Result<impl IntoResponse, AppError> {
    let offer = svc.resend_vendor_offer_letter(vendor_id, params.school_id).await?;
    Ok((StatusCode::OK, Json(offer)))
}

pub async fn review_vendor_offer_letter(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Path(vendor_id): Path<Uuid>,
    Query(params): Query<VendorSchoolQuery>,
    Json(payload): Json<AdminReviewRequest>,
) -> Result<impl IntoResponse, AppError> {
    let offer = svc.review_vendor_offer_letter(vendor_id, params.school_id, payload, auth.user_id).await?;
    Ok((StatusCode::OK, Json(offer)))
}

pub async fn mark_vendor_offer_letter_viewed(
    State(svc): State<Arc<VendorService>>,
    Path(vendor_id): Path<Uuid>,
    Query(params): Query<VendorSchoolQuery>,
) -> Result<impl IntoResponse, AppError> {
    svc.mark_vendor_offer_letter_viewed(vendor_id, params.school_id).await?;
    Ok((StatusCode::OK, Json(serde_json::json!({ "message": "marked as viewed" }))))
}

pub async fn vendor_offer_letter_manual_upload_intent(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Path(vendor_id): Path<Uuid>,
    Json(body): Json<VendorOfferLetterManualUploadIntentRequest>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_school_access(&auth, &body.school_id)?;
    let _ = vendor_id;
    let resp = svc.create_vendor_offer_letter_upload_intent(vendor_id, body).await?;
    Ok((StatusCode::OK, Json(resp)))
}

pub async fn vendor_offer_letter_manual_upload_complete(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Path(vendor_id): Path<Uuid>,
    Json(body): Json<VendorOfferLetterManualUploadCompleteRequest>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_school_access(&auth, &body.school_id)?;
    let offer = svc.complete_vendor_offer_letter_upload(vendor_id, body).await?;
    Ok((StatusCode::OK, Json(offer)))
}

pub async fn vendor_offer_letter_manual_pdf_url(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Path(vendor_id): Path<Uuid>,
    Query(params): Query<VendorSchoolQuery>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_school_access(&auth, &params.school_id)?;
    let url = svc.get_vendor_offer_letter_manual_pdf_url(vendor_id, params.school_id).await?;
    Ok((StatusCode::OK, Json(serde_json::json!({ "url": url }))))
}

// ─── Vendor Form Submission webhook ─────────────────────────────────────────

#[derive(Deserialize)]
pub struct VendorFormWebhookQuery {
    pub vendor_form_assignment_id: Option<Uuid>,
}

#[derive(Deserialize)]
pub struct VendorFormWebhookPayload {
    pub vendor_form_assignment_id: Option<Uuid>,
    pub fillout_submission_id: Option<String>,
    pub form_data: Option<serde_json::Value>,
    pub metadata: Option<serde_json::Value>,
    pub edit_link: Option<String>,
    pub pdf_link: Option<String>,
    pub submitted_at: Option<chrono::DateTime<chrono::Utc>>,
}

pub async fn vendor_form_submission_webhook(
    State(svc): State<Arc<VendorService>>,
    headers: HeaderMap,
    Query(query): Query<VendorFormWebhookQuery>,
    Json(payload): Json<VendorFormWebhookPayload>,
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

    let assignment_id = query
        .vendor_form_assignment_id
        .or(payload.vendor_form_assignment_id)
        .ok_or_else(|| {
            AppError::Validation("vendor_form_assignment_id is required".to_string())
        })?;

    let submission_id = payload
        .fillout_submission_id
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

pub async fn send_bulk_vendor_form_reminders(
    State(svc): State<Arc<VendorService>>,
    Json(payload): Json<BulkVendorFormReminderRequest>,
) -> Result<impl IntoResponse, AppError> {
    let result = svc.send_bulk_reminders(payload).await?;
    Ok((StatusCode::OK, Json(result)))
}

// ─── Vendor manual PDF ───────────────────────────────────────────────────────

pub async fn vendor_manual_pdf_upload_intent(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id_str): Path<String>,
    Json(body): Json<VendorManualPdfUploadIntentRequest>,
) -> Result<Json<VendorManualPdfUploadIntentResponse>, AppError> {
    let _id = ValidationUtils::validate_uuid(&id_str)?;
    check_permission_school_access(&auth, &body.school_id)?;
    Ok(Json(svc.create_vendor_manual_pdf_upload_intent(body).await?))
}

pub async fn vendor_manual_pdf_complete_upload(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id_str): Path<String>,
    Json(body): Json<VendorManualPdfCompleteUploadRequest>,
) -> Result<Json<VendorFormAssignment>, AppError> {
    let id = ValidationUtils::validate_uuid(&id_str)?;
    let school_id =
        Uuid::parse_str(body.storage_key.split('/').nth(3).unwrap_or(""))
            .map_err(|_| AppError::Validation("Invalid storage key format".to_string()))?;
    check_permission_school_access(&auth, &school_id)?;
    Ok(Json(
        svc.complete_vendor_manual_pdf_upload(id, school_id, body, auth.user_id, None)
            .await?,
    ))
}

pub async fn get_vendor_manual_pdf_url(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id_str): Path<String>,
    Query(q): Query<VendorSchoolQuery>,
) -> Result<Json<FileAccessResponse>, AppError> {
    let id = ValidationUtils::validate_uuid(&id_str)?;
    check_permission_school_access(&auth, &q.school_id)?;
    let url = svc.get_vendor_manual_pdf_access_url(id, q.school_id).await?;
    Ok(Json(FileAccessResponse {
        url,
        expires_in_seconds: 300,
    }))
}

pub async fn delete_vendor_manual_pdf(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id_str): Path<String>,
    Query(q): Query<VendorSchoolQuery>,
) -> Result<Json<VendorFormAssignment>, AppError> {
    let id = ValidationUtils::validate_uuid(&id_str)?;
    check_permission_school_access(&auth, &q.school_id)?;
    Ok(Json(svc.remove_vendor_manual_pdf(id, q.school_id).await?))
}

pub async fn upload_vendor_manual_pdf(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id_str): Path<String>,
    Query(q): Query<VendorSchoolQuery>,
    mut multipart: Multipart,
) -> Result<Json<VendorFormAssignment>, AppError> {
    let id = ValidationUtils::validate_uuid(&id_str)?;
    check_permission_school_access(&auth, &q.school_id)?;

    let mut file_bytes = Vec::new();
    let mut file_name = String::new();
    let mut uploaded_by = String::new();
    let mut approved_form_name: Option<String> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::Validation("Invalid multipart data".to_string()))?
    {
        match field.name().unwrap_or("") {
            "file" => {
                file_name = field.file_name().unwrap_or("document.pdf").to_string();
                file_bytes = field
                    .bytes()
                    .await
                    .map_err(|_| AppError::Validation("Failed to read file".to_string()))?
                    .to_vec();
            }
            "uploaded_by" => {
                uploaded_by = String::from_utf8(
                    field
                        .bytes()
                        .await
                        .map_err(|_| {
                            AppError::Validation("Failed to read uploaded_by".to_string())
                        })?
                        .to_vec(),
                )
                .unwrap_or_else(|_| auth.email.clone());
            }
            "approved_form_name" => {
                let val = String::from_utf8(
                    field
                        .bytes()
                        .await
                        .map_err(|_| {
                            AppError::Validation(
                                "Failed to read approved_form_name".to_string(),
                            )
                        })?
                        .to_vec(),
                )
                .unwrap_or_default();
                if !val.is_empty() {
                    approved_form_name = Some(val);
                }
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

    Ok(Json(
        svc.upload_vendor_manual_pdf(
            id,
            q.school_id,
            file_bytes,
            file_name,
            uploaded_by,
            auth.user_id,
            approved_form_name,
        )
        .await?,
    ))
}

// ─── Misc ────────────────────────────────────────────────────────────────────

pub async fn list_vendor_form_assignments_by_template(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Query(q): Query<ListVendorFormsByTemplateQuery>,
) -> Result<Json<Vec<VendorFormAssignmentDetailItem>>, AppError> {
    check_permission_admin_or_superadmin(&auth, &q.school_id)?;
    Ok(Json(svc.list_form_assignments_by_template(&q).await?))
}

pub async fn get_school_vendor_members(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Query(q): Query<VendorSchoolMembersQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    check_permission_admin_or_superadmin(&auth, &q.school_id)?;
    let members = svc.get_school_members(q.school_id).await?;
    Ok(Json(serde_json::json!(members)))
}

pub async fn hard_delete_vendor_form_assignment(
    State(svc): State<Arc<VendorService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Json(body): Json<HardDeleteVendorFormAssignmentRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    svc.hard_delete_form_assignment(id, body, &auth).await?;
    Ok((
        StatusCode::OK,
        Json(serde_json::json!({ "message": "Assignment removed successfully" })),
    ))
}
