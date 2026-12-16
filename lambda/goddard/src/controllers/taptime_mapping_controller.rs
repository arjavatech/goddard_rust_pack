use axum::{
    body::Bytes,
    extract::{Path, Query, RawQuery, State},
    Extension, Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    error::AppError,
    middleware::auth::AuthContext,
    services::{CreateMappingRequest, TapTimeMappingService},
    services::taptime_mapping_service::{RedeemPairingCodeRequest, TapTimeAccessSyncResult, TapTimeIntegrationStatus, TapTimeReconciliationResult, TapTimeSetupStatus, TapTimeSettingsResponse, UpdateTapTimeSettingsRequest},
};

#[derive(Deserialize)]
pub struct QueryParams {
    pub school_id: Uuid,
}

#[derive(Deserialize)]
pub struct UpdateEmployeePinRequest {
    pub pin: String,
}

#[derive(Serialize)]
pub struct UpdateEmployeePinResponse {
    pub status: &'static str,
}

#[derive(Serialize)]
pub struct MappingUsersResponse {
    pub items: Vec<crate::services::taptime_mapping_service::MappingUser>,
}

#[derive(Serialize)]
pub struct AttendanceUsersResponse {
    pub items: Vec<crate::services::taptime_mapping_service::AttendanceUser>,
}

pub async fn mapping_users(
    State(service): State<Arc<TapTimeMappingService>>,
    Query(query): Query<QueryParams>,
) -> Result<Json<MappingUsersResponse>, AppError> {
    Ok(Json(MappingUsersResponse {
        items: service.users(query.school_id).await?,
    }))
}

pub async fn attendance_users(
    State(service): State<Arc<TapTimeMappingService>>,
    Query(query): Query<QueryParams>,
) -> Result<Json<AttendanceUsersResponse>, AppError> {
    Ok(Json(AttendanceUsersResponse {
        items: service.attendance_users(query.school_id).await?,
    }))
}

#[derive(Serialize)]
pub struct AvailableUsersResponse {
    pub items: Vec<serde_json::Value>,
}

pub async fn available_taptime_users(
    State(service): State<Arc<TapTimeMappingService>>,
    Query(query): Query<QueryParams>,
) -> Result<Json<AvailableUsersResponse>, AppError> {
    Ok(Json(AvailableUsersResponse {
        items: service.available_taptime_users(query.school_id).await?,
    }))
}

pub async fn setup_status(
    State(service): State<Arc<TapTimeMappingService>>,
    Query(query): Query<QueryParams>,
) -> Result<Json<TapTimeSetupStatus>, AppError> {
    Ok(Json(service.setup_status(query.school_id).await?))
}

pub async fn integration_status(
    State(service): State<Arc<TapTimeMappingService>>,
    Query(query): Query<QueryParams>,
) -> Result<Json<TapTimeIntegrationStatus>, AppError> {
    Ok(Json(service.integration_status(query.school_id).await?))
}

pub async fn redeem_pairing_code(
    State(service): State<Arc<TapTimeMappingService>>,
    Json(request): Json<RedeemPairingCodeRequest>,
) -> Result<Json<TapTimeSetupStatus>, AppError> {
    Ok(Json(service.redeem_pairing_code(request).await?))
}

pub async fn sync_access(
    State(service): State<Arc<TapTimeMappingService>>,
    Query(query): Query<QueryParams>,
) -> Result<Json<TapTimeAccessSyncResult>, AppError> {
    Ok(Json(service.sync_access(query.school_id).await?))
}

pub async fn reconcile_users(
    State(service): State<Arc<TapTimeMappingService>>,
    Query(query): Query<QueryParams>,
) -> Result<Json<TapTimeReconciliationResult>, AppError> {
    Ok(Json(service.reconcile_with_summary(query.school_id).await?))
}

pub async fn taptime_settings(
    State(service): State<Arc<TapTimeMappingService>>,
    Query(query): Query<QueryParams>,
) -> Result<Json<TapTimeSettingsResponse>, AppError> {
    Ok(Json(service.settings(query.school_id).await?))
}

pub async fn update_taptime_settings(
    State(service): State<Arc<TapTimeMappingService>>,
    Query(query): Query<QueryParams>,
    Json(request): Json<UpdateTapTimeSettingsRequest>,
) -> Result<Json<TapTimeSettingsResponse>, AppError> {
    Ok(Json(service.update_settings(query.school_id, request).await?))
}

/// TEMPORARY: SuperAdmin-only live database identity check. Remove after the
/// development connection mismatch has been resolved.
pub async fn database_diagnostics(
    State(service): State<Arc<TapTimeMappingService>>,
) -> Result<Json<crate::dao::TapTimeDatabaseDiagnostics>, AppError> {
    let diagnostics = service.database_diagnostics().await?;
    tracing::info!(
        database = %diagnostics.current_database,
        user = %diagnostics.current_user,
        schema = %diagnostics.current_schema,
        server = %diagnostics.server_address,
        relation = ?diagnostics.resolved_relation,
        has_goddard_user_id = diagnostics.has_goddard_user_id,
        "TapTime mapping database diagnostics"
    );
    Ok(Json(diagnostics))
}

#[derive(Serialize)]
pub struct MappingCreatedResponse {
    pub status: &'static str,
}

pub async fn create_mapping(
    State(service): State<Arc<TapTimeMappingService>>,
    actor: Option<Extension<AuthContext>>,
    Json(request): Json<CreateMappingRequest>,
) -> Result<Json<MappingCreatedResponse>, AppError> {
    // API-key use is retained for trusted operational tooling. Browser requests
    // carry the SuperAdmin context installed by route middleware.
    let mapped_by = actor
        .map(|Extension(context)| context.user_id)
        .unwrap_or_else(Uuid::nil);
    service.create_mapping(request, mapped_by).await?;
    Ok(Json(MappingCreatedResponse { status: "mapped" }))
}

pub async fn update_employee_pin(
    State(service): State<Arc<TapTimeMappingService>>,
    Path(goddard_user_id): Path<Uuid>,
    Query(query): Query<QueryParams>,
    Extension(actor): Extension<AuthContext>,
    Json(request): Json<UpdateEmployeePinRequest>,
) -> Result<Json<UpdateEmployeePinResponse>, AppError> {
    service.update_employee_pin(&actor, query.school_id, goddard_user_id, &request.pin).await?;
    Ok(Json(UpdateEmployeePinResponse { status: "updated" }))
}

/// Proxy a TapTime `/me/*` endpoint through the backend using service credentials.
/// Used during impersonation when the caller holds a Goddard JWT instead of a Supabase JWT.
pub async fn proxy_taptime_me(
    State(service): State<Arc<TapTimeMappingService>>,
    Extension(actor): Extension<AuthContext>,
    Path(rest): Path<String>,
    RawQuery(raw_query): RawQuery,
) -> Result<Json<serde_json::Value>, AppError> {
    let me_path = format!("/{}", rest);
    let result = service.proxy_me_data(&actor, &me_path, raw_query.as_deref()).await?;
    Ok(Json(result))
}

pub async fn proxy_taptime_school(
    State(service): State<Arc<TapTimeMappingService>>,
    Extension(actor): Extension<AuthContext>,
    method: axum::http::Method,
    Path(rest): Path<String>,
    RawQuery(raw_query): RawQuery,
    body: Bytes,
) -> Result<Json<serde_json::Value>, AppError> {
    let path = match raw_query.as_deref() {
        Some(q) if !q.is_empty() => format!("/v1/integrations/{}?{}", rest, q),
        _ => format!("/v1/integrations/{}", rest),
    };
    let taptime_method = match method.as_str() {
        "GET" => reqwest::Method::GET,
        "POST" => reqwest::Method::POST,
        "PATCH" => reqwest::Method::PATCH,
        "DELETE" => reqwest::Method::DELETE,
        _ => return Err(AppError::Validation(format!("Unsupported HTTP method: {}", method))),
    };
    let payload = if body.is_empty() {
        None
    } else {
        Some(serde_json::from_slice::<serde_json::Value>(&body)
            .map_err(|e| AppError::Validation(format!("Invalid JSON body: {e}")))?)
    };
    let idempotency = if method != axum::http::Method::GET { Some(Uuid::new_v4()) } else { None };
    let result = service.proxy_school_data(&actor, taptime_method, &path, payload, idempotency).await?;
    Ok(Json(result))
}

#[derive(Serialize)]
pub struct ActivateAccessResponse {
    pub status: &'static str,
}

pub async fn activate_taptime_access(
    State(service): State<Arc<TapTimeMappingService>>,
    Extension(actor): Extension<AuthContext>,
) -> Result<Json<ActivateAccessResponse>, AppError> {
    service.activate_taptime_access(&actor).await?;
    Ok(Json(ActivateAccessResponse { status: "ok" }))
}

/// Stores the local PIN mirror after the browser has received a successful
/// response from TapTime's self-only `/v1/integrations/me/pin` endpoint.
pub async fn mirror_own_pin(
    State(service): State<Arc<TapTimeMappingService>>,
    Extension(actor): Extension<AuthContext>,
    Json(request): Json<UpdateEmployeePinRequest>,
) -> Result<Json<UpdateEmployeePinResponse>, AppError> {
    service.mirror_own_pin(&actor, &request.pin).await?;
    Ok(Json(UpdateEmployeePinResponse { status: "updated" }))
}
