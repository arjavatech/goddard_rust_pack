use axum::{
    extract::{Extension, Path, Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{Json, IntoResponse, Response},
};
use std::sync::Arc;
use uuid::Uuid;

use crate::error::AppError;
use crate::middleware::auth::{AuthContext, validate_parent_access, check_permission_admin_or_superadmin};
use crate::models::schema::UserRole;
use crate::models::form_review_queue::FormReviewQueueQuery;
use crate::models::student_form_assignment::{
    CreateStudentFormAssignmentRequest, UpdateStudentFormAssignmentRequest,
    StudentFormAssignmentResponse, GetStudentFormAssignmentsQuery,
    DeleteStudentFormAssignmentQuery, DeleteStudentFormAssignmentResponse,
    BulkAssignFormRequest, BulkAssignFormResponse,
    ListByTemplateQuery, FormAssignmentDetailItem,
    HardDeleteStudentFormAssignmentRequest, UpdateAssignmentSecureRequest,
    BulkSecureRequest, BulkSecureResponse,
};
use crate::models::student_form_assignment_review::UpdateApprovedMetadataRequest;
use crate::services::StudentFormAssignmentService;

// Create Student Form Assignment (Protected - Admin/SuperAdmin)
pub async fn create_student_form_assignment(
    State(service): State<Arc<StudentFormAssignmentService>>,
    headers: HeaderMap,
    Json(request): Json<CreateStudentFormAssignmentRequest>,
) -> Result<(StatusCode, Json<StudentFormAssignmentResponse>), AppError> {

    // Extract API key from X-API-Key header
    let api_key = headers
        .get("x-api-key")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| {
            println!("[ERROR] Missing X-API-Key header");
            AppError::Authentication("Missing X-API-Key header".to_string())
        })?;


    // Validate API key
    service.validate_api_key(api_key).await?;


    // Create student form assignment
    match service.create_student_form_assignment(request).await {
        Ok(assignment) => {
            Ok((StatusCode::CREATED, Json(assignment)))
        }
        Err(e) => {
            println!("[ERROR] Failed to create student form assignment: {:?}", e);
            Err(e)
        }
    }
}

// Get All Student Form Assignments by School (Protected - School Context)
pub async fn get_assignments_by_school(
    State(service): State<Arc<StudentFormAssignmentService>>,
    Extension(auth): Extension<AuthContext>,
    Query(query): Query<GetStudentFormAssignmentsQuery>,
) -> Result<Json<Vec<StudentFormAssignmentResponse>>, AppError> {
    // Auth validated by jwt_or_api_key_admin_only middleware
    let is_elevated = matches!(auth.role, UserRole::SuperAdmin);
    let assignments = service
        .get_assignments_by_school(query.school_id, is_elevated)
        .await?;

    Ok(Json(assignments))
}

pub async fn get_student_form_review_queue(
    State(service): State<Arc<StudentFormAssignmentService>>,
    Extension(auth): Extension<AuthContext>,
    Query(query): Query<FormReviewQueueQuery>,
) -> Result<Json<Vec<crate::models::form_review_queue::StudentFormReviewQueueItem>>, AppError> {
    check_permission_admin_or_superadmin(&auth, &query.school_id)?;
    let is_elevated = matches!(auth.role, UserRole::SuperAdmin);
    Ok(Json(service.get_review_queue(&query, is_elevated).await?))
}

// Update Student Form Assignment (Protected - Admin/SuperAdmin)
pub async fn update_student_form_assignment(
    State(service): State<Arc<StudentFormAssignmentService>>,
    headers: HeaderMap,
    Json(request): Json<UpdateStudentFormAssignmentRequest>,
) -> Result<Json<StudentFormAssignmentResponse>, AppError> {

    // Extract API key from X-API-Key header
    let api_key = headers
        .get("x-api-key")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| {
            println!("[ERROR] PUT Assignment: Missing X-API-Key header");
            AppError::Authentication("Missing X-API-Key header".to_string())
        })?;

    // Validate API key
    service.validate_api_key(api_key).await?;

    let assignment = service
        .update_student_form_assignment(request)
        .await?;

    Ok(Json(assignment))
}

// Delete Student Form Assignment (Protected - Admin/SuperAdmin)
pub async fn delete_student_form_assignment(
    State(service): State<Arc<StudentFormAssignmentService>>,
    headers: HeaderMap,
    Query(query): Query<DeleteStudentFormAssignmentQuery>,
) -> Result<Json<DeleteStudentFormAssignmentResponse>, AppError> {

    // Extract API key from X-API-Key header
    let api_key = headers
        .get("x-api-key")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| {
            println!("[ERROR] DELETE Assignment: Missing X-API-Key header");
            AppError::Authentication("Missing X-API-Key header".to_string())
        })?;

    // Validate API key
    service.validate_api_key(api_key).await?;

    let response = service
        .delete_student_form_assignment(query.assignment_id, query.school_id)
        .await?;

    Ok(Json(response))
}

// Bulk Assign Forms to Students (Protected - Admin/SuperAdmin)
pub async fn bulk_assign_forms_to_students(
    State(service): State<Arc<StudentFormAssignmentService>>,
    headers: HeaderMap,
    Json(request): Json<BulkAssignFormRequest>,
) -> Result<(StatusCode, Json<BulkAssignFormResponse>), AppError> {

    // Extract API key from X-API-Key header
    let api_key = headers
        .get("x-api-key")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| {
            println!("[ERROR] BULK ASSIGN: Missing X-API-Key header");
            AppError::Authentication("Missing X-API-Key header".to_string())
        })?;

    // Validate API key
    service.validate_api_key(api_key).await?;

    // Perform bulk assignment
    match service.bulk_assign_forms(request).await {
        Ok(response) => {
            Ok((StatusCode::CREATED, Json(response)))
        }
        Err(e) => {
            println!("[ERROR] BULK ASSIGN: Failed with error: {:?}", e);
            Err(e)
        }
    }
}

// Assign form to all active students in a school (Protected - Admin/SuperAdmin)
pub async fn assign_form_to_school_students(
    State(service): State<Arc<StudentFormAssignmentService>>,
    headers: HeaderMap,
    Json(request): Json<crate::models::student_form_assignment::AssignFormToSchoolStudentsRequest>,
) -> Result<(StatusCode, Json<crate::models::student_form_assignment::AssignFormToSchoolStudentsResponse>), AppError> {

    // Extract API key from X-API-Key header
    let api_key = headers
        .get("x-api-key")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| {
            println!("[ERROR] ASSIGN TO SCHOOL: Missing X-API-Key header");
            AppError::Authentication("Missing X-API-Key header".to_string())
        })?;

    // Validate API key
    service.validate_api_key(api_key).await?;

    // Perform assignment to all active students
    match service.assign_form_to_school_students(request).await {
        Ok(response) => {
            Ok((StatusCode::CREATED, Json(response)))
        }
        Err(e) => {
            println!("[ERROR] ASSIGN TO SCHOOL: Failed with error: {:?}", e);
            Err(e)
        }
    }
}

// Assign form to all active students in a class (Protected - Admin/SuperAdmin)
pub async fn assign_form_to_class_students(
    State(service): State<Arc<StudentFormAssignmentService>>,
    headers: HeaderMap,
    Json(request): Json<crate::models::student_form_assignment::AssignFormToClassStudentsRequest>,
) -> Result<(StatusCode, Json<crate::models::student_form_assignment::AssignFormToClassStudentsResponse>), AppError> {

    // Extract API key from X-API-Key header
    let api_key = headers
        .get("x-api-key")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| {
            println!("[ERROR] ASSIGN TO CLASS: Missing X-API-Key header");
            AppError::Authentication("Missing X-API-Key header".to_string())
        })?;

    // Validate API key
    service.validate_api_key(api_key).await?;

    // Perform assignment to all active students in the class
    match service.assign_form_to_class_students(request).await {
        Ok(response) => {
            Ok((StatusCode::CREATED, Json(response)))
        }
        Err(e) => {
            println!("[ERROR] ASSIGN TO CLASS: Failed with error: {:?}", e);
            Err(e)
        }
    }
}

// Download ZIP of completed enrollment form PDFs
pub async fn download_enrollment_forms_zip(
    Extension(auth): Extension<AuthContext>,
    State(service): State<Arc<StudentFormAssignmentService>>,
    Path(enrollment_id): Path<Uuid>,
) -> Result<Response, AppError> {

    // Lookup parent_id and child name for this enrollment and validate access
    let (parent_id, child_first_name, child_last_name) = service.get_enrollment_parent_id(enrollment_id).await?;
    validate_parent_access(&auth, &parent_id)?;

    // Download and create ZIP
    let (zip_bytes, filename) = service.download_enrollment_forms_zip(enrollment_id, &child_first_name, &child_last_name).await?;


    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/zip".to_string()),
            (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{}\"", filename)),
        ],
        zip_bytes,
    ).into_response())
}

pub async fn update_approved_metadata(
    State(service): State<Arc<StudentFormAssignmentService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateApprovedMetadataRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let school_uuid = Uuid::parse_str(&body.school_id)
        .map_err(|_| AppError::Validation("Invalid school_id".to_string()))?;
    check_permission_admin_or_superadmin(&auth, &school_uuid)?;
    let result = service
        .update_approved_metadata(
            id,
            &body.school_id,
            body.form_academic_year.as_deref(),
            body.approved_form_name.as_deref(),
        )
        .await?;
    Ok(Json(result))
}

pub async fn update_student_assignment_secure(
    State(service): State<Arc<StudentFormAssignmentService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateAssignmentSecureRequest>,
) -> Result<StatusCode, AppError> {
    check_permission_admin_or_superadmin(&auth, &body.school_id)?;
    let is_elevated = matches!(auth.role, UserRole::SuperAdmin);
    if !is_elevated {
        return Err(AppError::Authorization("Elevated access required to change secure flag".to_string()));
    }
    let secured_by = if body.is_secure { Some(auth.user_id) } else { None };
    let _ = service.update_assignment_secure(id, body.school_id, body.is_secure, secured_by).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_form_assignments_by_template(
    State(service): State<Arc<StudentFormAssignmentService>>,
    Extension(auth): Extension<AuthContext>,
    Query(q): Query<ListByTemplateQuery>,
) -> Result<Json<Vec<FormAssignmentDetailItem>>, AppError> {
    check_permission_admin_or_superadmin(&auth, &q.school_id)?;
    let is_elevated = matches!(auth.role, UserRole::SuperAdmin);
    Ok(Json(service.list_by_template(&q, is_elevated).await?))
}

pub async fn hard_delete_student_form_assignment(
    State(service): State<Arc<StudentFormAssignmentService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Json(body): Json<HardDeleteStudentFormAssignmentRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    service.hard_delete(id, body, &auth).await?;
    Ok((StatusCode::OK, Json(serde_json::json!({ "message": "Assignment removed successfully" }))))
}

pub async fn update_student_assignment_secure_self(
    State(service): State<Arc<StudentFormAssignmentService>>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateAssignmentSecureRequest>,
) -> Result<impl axum::response::IntoResponse, AppError> {
    let is_secure = service.update_assignment_secure_self(id, body.school_id, body.is_secure, &auth).await?;
    Ok(Json(serde_json::json!({ "is_secure": is_secure })))
}

pub async fn bulk_secure_student_assignments(
    State(service): State<Arc<StudentFormAssignmentService>>,
    Extension(auth): Extension<AuthContext>,
    Json(body): Json<BulkSecureRequest>,
) -> Result<Json<BulkSecureResponse>, AppError> {
    check_permission_admin_or_superadmin(&auth, &body.school_id)?;
    let is_elevated = matches!(auth.role, UserRole::SuperAdmin);
    if !is_elevated {
        return Err(AppError::Authorization("Elevated access required to bulk update secure flag".to_string()));
    }
    let secured_by = if body.is_secure { Some(auth.user_id) } else { None };
    let updated_count = service.bulk_update_secure(&body.assignment_ids, body.school_id, body.is_secure, secured_by).await?;
    Ok(Json(BulkSecureResponse { updated_count }))
}
