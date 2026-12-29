use std::sync::Arc;
use axum::{
    extract::{Extension, Multipart, Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use uuid::Uuid;

use crate::error::AppError;
use crate::middleware::auth::AuthContext;
use crate::services::superadmin_service::{
    InviteSuperAdminRequest, ResendSuperAdminInviteRequest, UpdateSuperAdminRequest, SuperAdminService,
};
use crate::services::upload_service::UploadService;

pub async fn invite_superadmin(
    State(svc): State<Arc<SuperAdminService>>,
    Extension(auth): Extension<AuthContext>,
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
    let payload: InviteSuperAdminRequest = serde_json::from_str(&data_str)
        .map_err(|e| AppError::Validation(format!("Invalid JSON in data field: {}", e)))?;

    let result = svc.invite_superadmin(payload, &auth).await?;

    if let Some(bytes) = pic_bytes {
        if !bytes.is_empty() {
            if let Ok(uid) = Uuid::parse_str(&result.user_id) {
                if let Ok(upload_result) = upload_svc.upload_profile_picture(uid, bytes, &pic_content_type).await {
                    let _ = svc.update_profile_pic_url(uid, &upload_result.s3_url).await;
                }
            }
        }
    }

    Ok((StatusCode::CREATED, Json(result)))
}

pub async fn list_superadmins(
    State(svc): State<Arc<SuperAdminService>>,
    Extension(auth): Extension<AuthContext>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(svc.list_superadmins(&auth).await?))
}

pub async fn update_superadmin(
    State(svc): State<Arc<SuperAdminService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateSuperAdminRequest>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(svc.update_superadmin(id, payload, &auth).await?))
}

pub async fn delete_superadmin(
    State(svc): State<Arc<SuperAdminService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    svc.delete_superadmin(id, &auth).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn resend_superadmin_invite(
    State(svc): State<Arc<SuperAdminService>>,
    Extension(auth): Extension<AuthContext>,
    Json(payload): Json<ResendSuperAdminInviteRequest>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(svc.resend_invite(payload, &auth).await?))
}
