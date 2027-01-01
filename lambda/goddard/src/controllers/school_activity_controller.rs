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
use crate::models::school_activity::{
    ActivityQuery, CalendarTaskQuery, CreateActivityRequest, CreateCalendarTaskRequest,
    CreateTagRequest, UpdateActivityRequest, UpdateCalendarTaskRequest, UpdateTagRequest,
};
use crate::services::school_activity_service::SchoolActivityService;

pub async fn list_tags(
    State(svc): State<Arc<SchoolActivityService>>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let school_id: Uuid = params
        .get("school_id")
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| AppError::Validation("school_id required".into()))?;
    Ok(Json(svc.list_tags(school_id).await?))
}

pub async fn create_tag(
    State(svc): State<Arc<SchoolActivityService>>,
    Extension(auth): Extension<AuthContext>,
    Json(body): Json<CreateTagRequest>,
) -> Result<impl IntoResponse, AppError> {
    Ok((StatusCode::CREATED, Json(svc.create_tag(&auth, body).await?)))
}

pub async fn update_tag(
    State(svc): State<Arc<SchoolActivityService>>,
    Extension(auth): Extension<AuthContext>,
    Path(tag_id): Path<Uuid>,
    Json(body): Json<UpdateTagRequest>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(svc.update_tag(&auth, tag_id, body).await?))
}

pub async fn delete_tag(
    State(svc): State<Arc<SchoolActivityService>>,
    Extension(auth): Extension<AuthContext>,
    Path(tag_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    svc.delete_tag(&auth, tag_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_activities(
    State(svc): State<Arc<SchoolActivityService>>,
    Extension(auth): Extension<AuthContext>,
    Query(query): Query<ActivityQuery>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(svc.list_activities(&auth, query).await?))
}

pub async fn create_activity(
    State(svc): State<Arc<SchoolActivityService>>,
    Extension(auth): Extension<AuthContext>,
    Json(body): Json<CreateActivityRequest>,
) -> Result<impl IntoResponse, AppError> {
    Ok((StatusCode::CREATED, Json(svc.create_activity(&auth, body).await?)))
}

pub async fn update_activity(
    State(svc): State<Arc<SchoolActivityService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Query(params): Query<std::collections::HashMap<String, String>>,
    Json(body): Json<UpdateActivityRequest>,
) -> Result<impl IntoResponse, AppError> {
    let scope = params.get("scope").map(|s| s.as_str()).unwrap_or("this");
    Ok(Json(svc.update_activity(&auth, id, body, scope).await?))
}

pub async fn delete_activity(
    State(svc): State<Arc<SchoolActivityService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let scope = params.get("scope").map(|s| s.as_str()).unwrap_or("this");
    svc.delete_activity(&auth, id, scope).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ── Calendar tasks ────────────────────────────────────────────────────────────

pub async fn list_calendar_tasks(
    State(svc): State<Arc<SchoolActivityService>>,
    Query(query): Query<CalendarTaskQuery>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(svc.list_calendar_tasks(query).await?))
}

pub async fn create_calendar_task(
    State(svc): State<Arc<SchoolActivityService>>,
    Extension(auth): Extension<AuthContext>,
    Json(body): Json<CreateCalendarTaskRequest>,
) -> Result<impl IntoResponse, AppError> {
    Ok((StatusCode::CREATED, Json(svc.create_calendar_task(&auth, body).await?)))
}

pub async fn update_calendar_task(
    State(svc): State<Arc<SchoolActivityService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateCalendarTaskRequest>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(svc.update_calendar_task(&auth, id, body).await?))
}

pub async fn delete_calendar_task(
    State(svc): State<Arc<SchoolActivityService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    svc.delete_calendar_task(&auth, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
