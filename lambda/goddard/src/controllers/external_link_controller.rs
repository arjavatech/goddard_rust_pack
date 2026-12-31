use std::sync::Arc;
use axum::{
    extract::{Extension, Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use uuid::Uuid;

use crate::error::AppError;
use crate::middleware::auth::AuthContext;
use crate::models::external_link::{
    CreateCategoryRequest, CreateLinkRequest, ExternalLinkQuery, ReorderRequest,
};
use crate::services::external_link_service::ExternalLinkService;

// ── Categories ────────────────────────────────────────────────────────────────

pub async fn list_categories(
    State(svc): State<Arc<ExternalLinkService>>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let school_id: Uuid = params
        .get("school_id")
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| AppError::Validation("school_id required".into()))?;
    Ok(Json(svc.list_categories(school_id).await?))
}

pub async fn create_category(
    State(svc): State<Arc<ExternalLinkService>>,
    Extension(auth): Extension<AuthContext>,
    Json(body): Json<CreateCategoryRequest>,
) -> Result<impl IntoResponse, AppError> {
    Ok((StatusCode::CREATED, Json(svc.create_category(&auth, body).await?)))
}

pub async fn delete_category(
    State(svc): State<Arc<ExternalLinkService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    svc.delete_category(&auth, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn reorder_categories(
    State(svc): State<Arc<ExternalLinkService>>,
    Extension(auth): Extension<AuthContext>,
    Json(body): Json<ReorderRequest>,
) -> Result<impl IntoResponse, AppError> {
    svc.reorder_categories(&auth, body.school_id, body.items).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ── Links ─────────────────────────────────────────────────────────────────────

pub async fn list_links(
    State(svc): State<Arc<ExternalLinkService>>,
    Query(query): Query<ExternalLinkQuery>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(svc.list_links(query.school_id, query.category_id).await?))
}

pub async fn create_link(
    State(svc): State<Arc<ExternalLinkService>>,
    Extension(auth): Extension<AuthContext>,
    Json(body): Json<CreateLinkRequest>,
) -> Result<impl IntoResponse, AppError> {
    Ok((StatusCode::CREATED, Json(svc.create_link(&auth, body).await?)))
}

pub async fn delete_link(
    State(svc): State<Arc<ExternalLinkService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    svc.delete_link(&auth, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn reorder_links(
    State(svc): State<Arc<ExternalLinkService>>,
    Extension(auth): Extension<AuthContext>,
    Json(body): Json<ReorderRequest>,
) -> Result<impl IntoResponse, AppError> {
    svc.reorder_links(&auth, body.school_id, body.items).await?;
    Ok(StatusCode::NO_CONTENT)
}
