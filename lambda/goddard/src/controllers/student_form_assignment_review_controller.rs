use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    Extension,
};
use std::sync::Arc;

use crate::error::AppError;
use crate::middleware::auth::AuthContext;
use crate::models::student_form_assignment_review::{
    ReviewStudentFormAssignmentRequest, ReviewStudentFormAssignmentResponse,
    BulkReviewStudentFormAssignmentRequest, BulkDeleteStudentFormAssignmentRequest,
    BulkActionResponse,
};
use crate::services::StudentFormAssignmentService;

pub async fn review_student_form_assignment(
    State(service): State<Arc<StudentFormAssignmentService>>,
    Extension(_auth): Extension<AuthContext>,
    Json(review_request): Json<ReviewStudentFormAssignmentRequest>,
) -> Result<(StatusCode, Json<ReviewStudentFormAssignmentResponse>), AppError> {
    match service.review_student_form_assignment(review_request).await {
        Ok(assignment) => Ok((StatusCode::OK, Json(assignment))),
        Err(e) => {
            println!("[ERROR] Failed to review student form assignment: {:?}", e);
            Err(e)
        }
    }
}

pub async fn bulk_review_student_form_assignments(
    State(service): State<Arc<StudentFormAssignmentService>>,
    Extension(auth): Extension<AuthContext>,
    Json(request): Json<BulkReviewStudentFormAssignmentRequest>,
) -> Result<Json<BulkActionResponse>, AppError> {
    Ok(Json(service.bulk_review(request, &auth).await?))
}

pub async fn bulk_delete_student_form_assignments(
    State(service): State<Arc<StudentFormAssignmentService>>,
    Extension(auth): Extension<AuthContext>,
    Json(request): Json<BulkDeleteStudentFormAssignmentRequest>,
) -> Result<Json<BulkActionResponse>, AppError> {
    Ok(Json(service.bulk_delete(request, &auth).await?))
}