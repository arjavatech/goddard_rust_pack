use std::sync::Arc;
use axum::{
    extract::{Extension, Path, State},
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

pub async fn invite_superadmin(
    State(svc): State<Arc<SuperAdminService>>,
    Extension(auth): Extension<AuthContext>,
    Json(payload): Json<InviteSuperAdminRequest>,
) -> Result<impl IntoResponse, AppError> {
    let result = svc.invite_superadmin(payload, &auth).await?;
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
