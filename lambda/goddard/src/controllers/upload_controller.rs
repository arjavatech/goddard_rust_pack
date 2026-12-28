use axum::{
    extract::{Multipart, Query, State},
    response::IntoResponse,
    Extension,
};
use serde::Deserialize;
use std::sync::Arc;
use crate::services::upload_service::UploadService;
use crate::utils::response::ResponseUtils;
use crate::error::error_types::AppError;
use crate::middleware::auth::AuthContext;
use crate::models::schema::UserRole;

#[derive(Debug, Deserialize)]
pub struct UploadProfilePicQuery {
    pub target_user_id: Option<uuid::Uuid>,
}

pub async fn upload_image(
    State(service): State<Arc<UploadService>>,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, AppError> {
    let mut file_name = String::from("image.jpg");
    let mut content_type = String::from("image/jpeg");
    let mut bytes: Vec<u8> = Vec::new();

    while let Some(field) = multipart.next_field().await
        .map_err(|e| AppError::Validation(format!("Multipart error: {}", e)))?
    {
        if field.name() == Some("file") {
            if let Some(name) = field.file_name() {
                file_name = name.to_string();
            }
            if let Some(ct) = field.content_type() {
                content_type = ct.to_string();
            }
            bytes = field.bytes().await
                .map_err(|e| AppError::Validation(format!("Failed to read file: {}", e)))?
                .to_vec();
        }
    }

    if bytes.is_empty() {
        return Err(AppError::Validation("No file provided in request".to_string()));
    }

    let result = service.upload_image(&file_name, &content_type, bytes).await?;
    Ok(ResponseUtils::success(result))
}

pub async fn upload_profile_picture(
    State(service): State<Arc<UploadService>>,
    Extension(auth): Extension<AuthContext>,
    Query(query): Query<UploadProfilePicQuery>,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, AppError> {
    let mut content_type = String::from("image/jpeg");
    let mut bytes: Vec<u8> = Vec::new();

    while let Some(field) = multipart.next_field().await
        .map_err(|e| AppError::Validation(format!("Multipart error: {}", e)))?
    {
        if field.name() == Some("file") {
            if let Some(ct) = field.content_type() {
                content_type = ct.to_string();
            }
            bytes = field.bytes().await
                .map_err(|e| AppError::Validation(format!("Failed to read file: {}", e)))?
                .to_vec();
        }
    }

    if bytes.is_empty() {
        return Err(AppError::Validation("No file provided in request".to_string()));
    }

    let is_elevated = matches!(auth.role, UserRole::Admin | UserRole::SuperAdmin);
    let target_user_id = match query.target_user_id {
        Some(id) if is_elevated => id,
        Some(_) => return Err(AppError::Authorization("Admin or SuperAdmin role required to upload for another user".to_string())),
        None => auth.user_id,
    };

    let result = service.upload_profile_picture(target_user_id, bytes, &content_type).await?;
    Ok(ResponseUtils::success(result))
}
