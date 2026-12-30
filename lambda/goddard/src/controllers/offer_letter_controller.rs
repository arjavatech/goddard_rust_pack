use axum::{
    extract::{Extension, Multipart, Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use std::sync::Arc;
use uuid::Uuid;

use crate::error::error_types::AppError;
use crate::middleware::auth::{check_permission_school_access, AuthContext};
use crate::models::offer_letter::{
    AdminReviewRequest, CreateOfferLetterRequest, OfferLetterManualUploadCompleteRequest,
    OfferLetterManualUploadIntentRequest, OfferLetterWebhookPayload, UpdateOfferLetterRequest,
};
use crate::services::offer_letter_service::OfferLetterService;

#[derive(Deserialize)]
pub struct SchoolIdQuery {
    pub school_id: Uuid,
}

// ─── Admin: Create offer letter ───────────────────────────────────────────────

pub async fn create_offer_letter(
    State(svc): State<Arc<OfferLetterService>>,
    Path(employee_id): Path<Uuid>,
    Json(payload): Json<CreateOfferLetterRequest>,
) -> Result<impl IntoResponse, AppError> {
    let offer = svc.create_offer_letter(employee_id, payload).await?;
    Ok((StatusCode::CREATED, Json(offer)))
}

// ─── Admin: Get offer letter ──────────────────────────────────────────────────

pub async fn get_offer_letter(
    State(svc): State<Arc<OfferLetterService>>,
    Path(employee_id): Path<Uuid>,
    Query(params): Query<SchoolIdQuery>,
) -> Result<impl IntoResponse, AppError> {
    let offer = svc.get_offer_letter(employee_id, params.school_id).await?;
    Ok((StatusCode::OK, Json(offer)))
}

// ─── Admin: Update offer letter (draft only) ─────────────────────────────────

pub async fn update_offer_letter(
    State(svc): State<Arc<OfferLetterService>>,
    Path(employee_id): Path<Uuid>,
    Query(params): Query<SchoolIdQuery>,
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
    let payload: UpdateOfferLetterRequest = serde_json::from_str(&data_str)
        .map_err(|e| AppError::Validation(format!("Invalid JSON: {}", e)))?;

    let offer = svc.update_offer_letter(employee_id, params.school_id, payload, pic_bytes, pic_content_type).await?;
    Ok((StatusCode::OK, Json(offer)))
}

// ─── Admin: Send offer letter ─────────────────────────────────────────────────

pub async fn send_offer_letter(
    State(svc): State<Arc<OfferLetterService>>,
    Path(employee_id): Path<Uuid>,
    Query(params): Query<SchoolIdQuery>,
) -> Result<impl IntoResponse, AppError> {
    let offer = svc.send_offer_letter(employee_id, params.school_id).await?;
    Ok((StatusCode::OK, Json(offer)))
}

// ─── Admin: Resend offer letter ───────────────────────────────────────────────

pub async fn resend_offer_letter(
    State(svc): State<Arc<OfferLetterService>>,
    Path(employee_id): Path<Uuid>,
    Query(params): Query<SchoolIdQuery>,
) -> Result<impl IntoResponse, AppError> {
    let offer = svc.resend_offer_letter(employee_id, params.school_id).await?;
    Ok((StatusCode::OK, Json(offer)))
}

// ─── Admin: Review / approve offer letter ────────────────────────────────────

pub async fn review_offer_letter(
    State(svc): State<Arc<OfferLetterService>>,
    Path(employee_id): Path<Uuid>,
    Query(params): Query<SchoolIdQuery>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    Json(payload): Json<AdminReviewRequest>,
) -> Result<impl IntoResponse, AppError> {
    let offer = svc.admin_review(employee_id, params.school_id, payload, auth.user_id).await?;
    Ok((StatusCode::OK, Json(offer)))
}

// ─── Get offer letter history for employee ────────────────────────────────────

pub async fn get_offer_letter_history(
    State(svc): State<Arc<OfferLetterService>>,
    Path(employee_id): Path<Uuid>,
    Query(params): Query<SchoolIdQuery>,
) -> Result<impl IntoResponse, AppError> {
    let history = svc.get_offer_letter_history(employee_id, params.school_id).await?;
    Ok((StatusCode::OK, Json(history)))
}

// ─── Admin: List offer letters for school ─────────────────────────────────────

pub async fn list_offer_letters(
    State(svc): State<Arc<OfferLetterService>>,
    Query(params): Query<SchoolIdQuery>,
) -> Result<impl IntoResponse, AppError> {
    let letters = svc.list_for_school(params.school_id).await?;
    Ok((StatusCode::OK, Json(letters)))
}

// ─── Public: mark offer letter as viewed by ID (no auth — called from email link) ──

pub async fn mark_offer_viewed_public(
    State(svc): State<Arc<OfferLetterService>>,
    Path(offer_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let prefill_url = svc.mark_viewed_by_id(offer_id).await?;
    Ok((StatusCode::OK, Json(serde_json::json!({ "prefill_url": prefill_url }))))
}

// ─── Employee: mark offer letter as viewed ───────────────────────────────────

pub async fn mark_offer_letter_viewed(
    State(svc): State<Arc<OfferLetterService>>,
    Path(employee_id): Path<Uuid>,
    Query(params): Query<SchoolIdQuery>,
) -> Result<impl IntoResponse, AppError> {
    let offer = svc.mark_viewed(employee_id, params.school_id).await?;
    Ok((StatusCode::OK, Json(offer)))
}

// ─── Fillout webhook (unauthenticated — API key validation in handler) ────────

pub async fn offer_letter_webhook(
    State(svc): State<Arc<OfferLetterService>>,
    headers: HeaderMap,
    Json(payload): Json<OfferLetterWebhookPayload>,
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

    let offer = svc.handle_fillout_webhook(payload).await?;
    Ok((StatusCode::OK, Json(offer)))
}

// ─── Manual PDF upload ────────────────────────────────────────────────────────

pub async fn offer_letter_manual_upload_intent(
    State(svc): State<Arc<OfferLetterService>>,
    Extension(auth): Extension<AuthContext>,
    Path(employee_id): Path<Uuid>,
    Json(body): Json<OfferLetterManualUploadIntentRequest>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_school_access(&auth, &body.school_id)?;
    let resp = svc.create_manual_pdf_upload_intent(employee_id, body).await?;
    Ok((StatusCode::OK, Json(resp)))
}

pub async fn offer_letter_manual_upload_complete(
    State(svc): State<Arc<OfferLetterService>>,
    Extension(auth): Extension<AuthContext>,
    Path(employee_id): Path<Uuid>,
    Json(body): Json<OfferLetterManualUploadCompleteRequest>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_school_access(&auth, &body.school_id)?;
    let offer = svc.complete_manual_pdf_upload(employee_id, body).await?;
    Ok((StatusCode::OK, Json(offer)))
}

pub async fn offer_letter_manual_pdf_url(
    State(svc): State<Arc<OfferLetterService>>,
    Extension(auth): Extension<AuthContext>,
    Path(employee_id): Path<Uuid>,
    Query(params): Query<SchoolIdQuery>,
) -> Result<impl IntoResponse, AppError> {
    check_permission_school_access(&auth, &params.school_id)?;
    let url = svc.get_manual_pdf_access_url(employee_id, params.school_id).await?;
    Ok((StatusCode::OK, Json(serde_json::json!({ "url": url }))))
}

pub async fn offer_letter_my_manual_pdf_url(
    State(svc): State<Arc<OfferLetterService>>,
    Extension(auth): Extension<AuthContext>,
    Query(params): Query<SchoolIdQuery>,
) -> Result<impl IntoResponse, AppError> {
    let url = svc.get_manual_pdf_access_url_for_self(auth.user_id, params.school_id).await?;
    Ok((StatusCode::OK, Json(serde_json::json!({ "url": url }))))
}
