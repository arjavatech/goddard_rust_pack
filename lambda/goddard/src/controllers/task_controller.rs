use std::sync::Arc;
use axum::{
    extract::{Extension, Path, Query, State},
    http::StatusCode,
    response::Json,
};
use uuid::Uuid;

use crate::error::AppError;
use crate::middleware::auth::AuthContext;
use crate::models::task::*;
use crate::services::TaskService;

// ── Projects ─────────────────────────────────────────────────────────────────

pub async fn create_project(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Json(body): Json<CreateProjectRequest>,
) -> Result<Json<TaskProjectItem>, AppError> {
    Ok(Json(svc.create_project(&auth, body).await?))
}

pub async fn list_projects(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Query(query): Query<ProjectListQuery>,
) -> Result<Json<Vec<TaskProjectItem>>, AppError> {
    Ok(Json(svc.list_projects(&auth, query).await?))
}

pub async fn get_project(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path(project_id): Path<Uuid>,
) -> Result<Json<TaskProjectDetail>, AppError> {
    Ok(Json(svc.get_project(&auth, project_id).await?))
}

pub async fn update_project(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path(project_id): Path<Uuid>,
    Json(body): Json<UpdateProjectRequest>,
) -> Result<Json<TaskProjectItem>, AppError> {
    Ok(Json(svc.update_project(&auth, project_id, body).await?))
}

pub async fn delete_project(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path(project_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    svc.delete_project(&auth, project_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ── Project members ───────────────────────────────────────────────────────────

pub async fn list_members(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path(project_id): Path<Uuid>,
) -> Result<Json<Vec<ProjectMember>>, AppError> {
    Ok(Json(svc.list_members(&auth, project_id).await?))
}

pub async fn add_member(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path(project_id): Path<Uuid>,
    Json(body): Json<AddMemberRequest>,
) -> Result<Json<ProjectMember>, AppError> {
    Ok(Json(svc.add_member(&auth, project_id, body).await?))
}

pub async fn update_member(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path((project_id, user_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<UpdateMemberRequest>,
) -> Result<Json<ProjectMember>, AppError> {
    Ok(Json(svc.update_member(&auth, project_id, user_id, body).await?))
}

pub async fn remove_member(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path((project_id, user_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    svc.remove_member(&auth, project_id, user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ── Tasks ─────────────────────────────────────────────────────────────────────

pub async fn create_task(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path(project_id): Path<Uuid>,
    Json(body): Json<CreateTaskRequest>,
) -> Result<Json<TaskItem>, AppError> {
    Ok(Json(svc.create_task(&auth, project_id, body).await?))
}

pub async fn list_tasks(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path(project_id): Path<Uuid>,
    Query(query): Query<TaskListQuery>,
) -> Result<Json<Vec<TaskItem>>, AppError> {
    Ok(Json(svc.list_tasks(&auth, project_id, query).await?))
}

pub async fn get_task_full(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path(task_id): Path<Uuid>,
) -> Result<Json<TaskDetailFull>, AppError> {
    Ok(Json(svc.get_task_full(&auth, task_id).await?))
}

pub async fn update_task(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path(task_id): Path<Uuid>,
    Json(body): Json<UpdateTaskRequest>,
) -> Result<Json<TaskItem>, AppError> {
    Ok(Json(svc.update_task(&auth, task_id, body).await?))
}

pub async fn move_task(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path(task_id): Path<Uuid>,
    Json(body): Json<MoveTaskRequest>,
) -> Result<Json<TaskItem>, AppError> {
    Ok(Json(svc.move_task(&auth, task_id, body).await?))
}

pub async fn delete_task(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path(task_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    svc.delete_task(&auth, task_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ── Attachments ───────────────────────────────────────────────────────────────

pub async fn upload_attachment_intent(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path(task_id): Path<Uuid>,
    Json(body): Json<AttachmentUploadIntentRequest>,
) -> Result<Json<AttachmentUploadIntentResponse>, AppError> {
    Ok(Json(svc.upload_attachment_intent(&auth, task_id, body).await?))
}

pub async fn register_attachment(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path(task_id): Path<Uuid>,
    Json(body): Json<RegisterAttachmentRequest>,
) -> Result<Json<TaskAttachment>, AppError> {
    Ok(Json(svc.register_attachment(&auth, task_id, body).await?))
}

pub async fn delete_attachment(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path((task_id, attachment_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    svc.delete_attachment(&auth, task_id, attachment_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ── Comments ──────────────────────────────────────────────────────────────────

pub async fn add_comment(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path(task_id): Path<Uuid>,
    Json(body): Json<AddCommentRequest>,
) -> Result<Json<TaskActivity>, AppError> {
    Ok(Json(svc.add_comment(&auth, task_id, body).await?))
}

pub async fn edit_comment(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path((task_id, comment_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<EditCommentRequest>,
) -> Result<Json<TaskActivity>, AppError> {
    Ok(Json(svc.edit_comment(&auth, task_id, comment_id, body).await?))
}

pub async fn delete_comment(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path((task_id, comment_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    svc.delete_comment(&auth, task_id, comment_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ── Watchers ──────────────────────────────────────────────────────────────────

pub async fn add_watcher(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path(task_id): Path<Uuid>,
    Json(body): Json<AddWatcherRequest>,
) -> Result<StatusCode, AppError> {
    svc.add_watcher(&auth, task_id, body).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn remove_watcher(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path((task_id, user_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    svc.remove_watcher(&auth, task_id, user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ── Activity ──────────────────────────────────────────────────────────────────

pub async fn list_activity(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path(task_id): Path<Uuid>,
) -> Result<Json<Vec<TaskActivity>>, AppError> {
    Ok(Json(svc.list_activity(&auth, task_id).await?))
}

// ── My tasks (Phase 5) ────────────────────────────────────────────────────────

pub async fn get_my_tasks(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Query(query): Query<MyTasksQuery>,
) -> Result<Json<Vec<TaskItem>>, AppError> {
    Ok(Json(svc.list_my_tasks(&auth, query).await?))
}

pub async fn list_school_tasks(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Query(query): Query<SchoolTaskQuery>,
) -> Result<Json<Vec<TaskItem>>, AppError> {
    Ok(Json(svc.list_school_tasks(&auth, query.school_id, query.start_date, query.end_date).await?))
}

// ── Labels (Phase 3) ─────────────────────────────────────────────────────────

pub async fn list_labels(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
) -> Result<Json<Vec<TaskLabel>>, AppError> {
    Ok(Json(svc.list_labels(&auth).await?))
}

pub async fn create_label(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Json(body): Json<CreateLabelRequest>,
) -> Result<Json<TaskLabel>, AppError> {
    Ok(Json(svc.create_label(&auth, body).await?))
}

pub async fn update_label(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path(label_id): Path<Uuid>,
    Json(body): Json<UpdateLabelRequest>,
) -> Result<Json<TaskLabel>, AppError> {
    Ok(Json(svc.update_label(&auth, label_id, body).await?))
}

pub async fn delete_label(
    State(svc): State<Arc<TaskService>>,
    Extension(auth): Extension<AuthContext>,
    Path(label_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    svc.delete_label(&auth, label_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
