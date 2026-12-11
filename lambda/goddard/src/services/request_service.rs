use std::sync::Arc;
use uuid::Uuid;
use crate::dao::{request_dao::RequestDao, SchoolDao};
use crate::models::school::SchoolFeature;
use crate::middleware::auth::AuthContext;
use crate::models::schema::UserRole;
use crate::models::requests::{
    CreateRequestBody, UpdateRequestStatusBody, UpdateExpectedCompletionDateBody, UpdateRequestBody, PayRequestBody, CreateExpenseBody, UpdateExpenseBody,
    BillImageUpload, ListRequestsParams, ListExpensesParams,
    RequestsListResponse, RequestStatusCounts, ExpensesListResponse, Request,
};
use crate::services::upload_service::UploadService;
use crate::error::error_types::AppError;

#[derive(Clone)]
pub struct RequestService {
    dao: RequestDao,
    upload_service: Arc<UploadService>,
    schools: SchoolDao,
}

impl RequestService {
    pub fn new(dao: RequestDao, upload_service: Arc<UploadService>, schools: SchoolDao) -> Self {
        Self { dao, upload_service, schools }
    }

    async fn ensure_enabled(&self, school_id: Uuid) -> Result<(), AppError> {
        self.schools.ensure_feature_enabled(school_id, SchoolFeature::ExpenseManagement).await
    }

    // ── Requests ──────────────────────────────────────────────────────────────

    pub async fn list_requests(
        &self,
        auth: &AuthContext,
        mut params: ListRequestsParams,
    ) -> Result<RequestsListResponse, AppError> {
        let page = params.page.unwrap_or(1).max(1);
        let limit = params.limit.unwrap_or(20).min(100);

        match auth.role {
            UserRole::SuperAdmin => {
                // Optional school filter from params; sees everything otherwise
            }
            UserRole::Admin | UserRole::Owner => {
                params.school_id = Some(auth.school_id);
            }
            _ => {
                // Teacher / employee / parent: own school, own requests only
                params.school_id = Some(auth.school_id);
                params.user_id = Some(auth.user_id);
            }
        }

        // A global SuperAdmin view is not associated with one school. Individual
        // records are still filtered by the feature at their school in the UI;
        // school-scoped requests are always checked here.
        if let Some(school_id) = params.school_id { self.ensure_enabled(school_id).await?; }

        let (data, total, pending, in_progress, completed) = self.dao
            .list_requests(
                params.school_id,
                params.user_id,
                params.status.as_deref(),
                params.requester_role.as_deref(),
                page,
                limit,
            )
            .await?;

        Ok(RequestsListResponse {
            data,
            total,
            page,
            limit,
            counts: RequestStatusCounts { pending, in_progress, completed },
        })
    }

    pub async fn create_request(
        &self,
        auth: &AuthContext,
        mut body: CreateRequestBody,
    ) -> Result<Request, AppError> {
        self.ensure_enabled(body.school_id).await?;
        match auth.role {
            UserRole::SuperAdmin => {}
            _ => {
                if body.school_id != auth.school_id {
                    return Err(AppError::Authorization(
                        "Cannot create request for a different school".to_string(),
                    ));
                }
            }
        }
        body.requester_id = auth.user_id;
        body.requester_role = match auth.role {
            UserRole::SuperAdmin => "superadmin".to_string(),
            UserRole::Owner      => "owner".to_string(),
            UserRole::Admin      => "admin".to_string(),
            UserRole::Teacher    => "employee".to_string(),
            UserRole::Vendor     => "vendor".to_string(),
            UserRole::Parent     => "parent".to_string(),
        };
        let resolved_name = self.dao.get_user_display_name(auth.user_id).await
            .unwrap_or_else(|| body.requester_name.clone());
        body.requester_name = resolved_name;
        if body.item.trim().is_empty() {
            return Err(AppError::Validation("Item name cannot be empty".to_string()));
        }
        if body.quantity < 1 {
            return Err(AppError::Validation("Quantity must be at least 1".to_string()));
        }
        if !matches!(auth.role, UserRole::SuperAdmin | UserRole::Owner | UserRole::Admin) {
            self.dao.validate_request_settings(
                body.school_id,
                body.category.as_deref(),
                body.location.as_deref(),
                body.scope == "school",
            ).await?;
        }

        // If frontend sent image as base64, decode and upload to S3
        if let (Some(b64), Some(name), Some(ct)) = (
            body.image_base64.take(),
            body.image_name.take(),
            body.image_content_type.take(),
        ) {
            use base64::{engine::general_purpose::STANDARD, Engine};
            let bytes = STANDARD.decode(&b64)
                .map_err(|e| AppError::Validation(format!("Invalid base64 image: {}", e)))?;
            let resp = self.upload_service.upload_image(&name, &ct, bytes).await?;
            body.product_image = Some(resp.s3_url);
        }

        self.dao.create_request(&body).await
    }

    pub async fn update_request_status(
        &self,
        auth: &AuthContext,
        id: Uuid,
        body: UpdateRequestStatusBody,
    ) -> Result<Request, AppError> {
        let valid = ["Pending", "In Progress", "Completed"];
        if !valid.contains(&body.status.as_str()) {
            return Err(AppError::Validation(format!(
                "Invalid status '{}'. Must be one of: Pending, In Progress, Completed",
                body.status
            )));
        }

        let req = self.dao.get_request_by_id(id).await?
            .ok_or_else(|| AppError::NotFound("Request not found".to_string()))?;
        self.ensure_enabled(req.school_id).await?;

        match auth.role {
            UserRole::SuperAdmin => {}
            UserRole::Admin | UserRole::Owner => {
                if req.school_id != auth.school_id {
                    return Err(AppError::Authorization(
                        "Cannot update a request from a different school".to_string(),
                    ));
                }
            }
            _ => {
                return Err(AppError::Authorization(
                    "Only admin or superadmin can update request status".to_string(),
                ));
            }
        }

        let expected_completion_date = if body.status == "In Progress" {
            Some(body.expected_completion_date.ok_or_else(|| AppError::Validation(
                "expectedCompletionDate is required when moving a request to In Progress".to_string()
            ))?)
        } else {
            None
        };

        self.dao.update_request_status(id, &body.status, expected_completion_date).await
    }

    pub async fn update_expected_completion_date(
        &self,
        auth: &AuthContext,
        id: Uuid,
        body: UpdateExpectedCompletionDateBody,
    ) -> Result<Request, AppError> {
        let req = self.authorize_admin_request(auth, id).await?;
        self.ensure_enabled(req.school_id).await?;
        if req.status != "In Progress" {
            return Err(AppError::Validation("Expected completion date can only be updated for an In Progress request".to_string()));
        }
        self.dao.update_expected_completion_date(id, body.expected_completion_date).await
    }

    pub async fn update_request(
        &self,
        auth: &AuthContext,
        id: Uuid,
        mut body: UpdateRequestBody,
    ) -> Result<Request, AppError> {
        let existing = self.authorize_request_editor(auth, id).await?;
        self.ensure_enabled(existing.school_id).await?;
        if let Some(item) = &body.item {
            if item.trim().is_empty() {
                return Err(AppError::Validation("Item name cannot be empty".to_string()));
            }
        }
        if let Some(quantity) = body.quantity {
            if quantity < 1 {
                return Err(AppError::Validation("Quantity must be at least 1".to_string()));
            }
        }
        let effective_scope = body.scope.as_deref()
            .or(existing.scope.as_deref())
            .unwrap_or("school");
        if !matches!(auth.role, UserRole::SuperAdmin | UserRole::Owner | UserRole::Admin) {
            self.dao.validate_request_settings(
                existing.school_id,
                body.category.as_deref().or(existing.category.as_deref()),
                body.location.as_deref().or(existing.location.as_deref()),
                effective_scope == "school",
            ).await?;
        }
        if let (Some(base64), Some(name), Some(content_type)) = (
            body.image_base64.take(),
            body.image_name.take(),
            body.image_content_type.take(),
        ) {
            use base64::{engine::general_purpose::STANDARD, Engine};
            let bytes = STANDARD.decode(&base64)
                .map_err(|error| AppError::Validation(format!("Invalid product image: {}", error)))?;
            let uploaded = self.upload_service.upload_image(&name, &content_type, bytes).await?;
            body.product_image = Some(uploaded.s3_url);
            body.delete_product_image = None;
        }
        let updated = self.dao.update_request(id, &body).await?;

        // Hard-delete removed product image from S3 (best-effort)
        if body.delete_product_image == Some(true) || body.product_image.is_some() {
            if let Some(old_url) = &existing.product_image {
                // Only delete if the URL actually changed or image was cleared
                let replaced = body.product_image.as_deref().is_some_and(|new| new != old_url);
                let cleared = body.delete_product_image == Some(true);
                if replaced || cleared {
                    self.upload_service.delete_object_by_url(old_url).await;
                }
            }
        }

        // Hard-delete removed bill images from S3 (best-effort)
        if let Some(ref remaining) = body.bill_image_urls {
            for old_url in &existing.bill_images {
                if !remaining.contains(old_url) {
                    self.upload_service.delete_object_by_url(old_url).await;
                }
            }
        }

        Ok(updated)
    }

    async fn upload_bill_images(&self, uploads: Vec<BillImageUpload>) -> Result<Vec<String>, AppError> {
        use base64::{engine::general_purpose::STANDARD, Engine};
        let mut urls = Vec::new();
        for item in uploads {
            let bytes = STANDARD.decode(&item.base64)
                .map_err(|e| AppError::Validation(format!("Invalid base64: {}", e)))?;
            let resp = self.upload_service.upload_bill_image(&item.name, &item.content_type, bytes).await?;
            urls.push(resp.s3_url);
        }
        Ok(urls)
    }

    pub async fn pay_request(&self, auth: &AuthContext, id: Uuid, mut body: PayRequestBody) -> Result<Request, AppError> {
        let request = self.dao.get_request_by_id(id).await?
            .ok_or_else(|| AppError::NotFound("Request not found".to_string()))?;
        self.ensure_enabled(request.school_id).await?;

        // Admin can only pay requests in their own school
        if let UserRole::Admin = auth.role {
            if request.school_id != auth.school_id {
                return Err(AppError::Authorization("Cannot pay a request from a different school".to_string()));
            }
        }

        if body.amount_spent <= 0.0 {
            return Err(AppError::Validation("Amount must be greater than 0".to_string()));
        }

        let bill_urls = self.upload_bill_images(std::mem::take(&mut body.bill_images)).await?;

        let paid_by_name = self.dao.get_user_display_name(auth.user_id).await
            .unwrap_or_else(|| auth.email.clone());

        self.dao.pay_request(
            id,
            body.amount_spent,
            &body.payment_method,
            body.purchase_date,
            body.payment_notes.as_deref(),
            bill_urls,
            auth.user_id,
            &paid_by_name,
        ).await
    }

    pub async fn delete_request(&self, auth: &AuthContext, id: Uuid) -> Result<(), AppError> {
        let request = self.authorize_request_editor(auth, id).await?;
        self.ensure_enabled(request.school_id).await?;
        self.dao.delete_request(id).await?;

        // Hard-delete product image and bill images from S3 (best-effort)
        if let Some(url) = &request.product_image {
            self.upload_service.delete_object_by_url(url).await;
        }
        for url in &request.bill_images {
            self.upload_service.delete_object_by_url(url).await;
        }

        Ok(())
    }

    async fn authorize_request_editor(&self, auth: &AuthContext, id: Uuid) -> Result<Request, AppError> {
        let req = self.dao.get_request_by_id(id).await?
            .ok_or_else(|| AppError::NotFound("Request not found".to_string()))?;
        match auth.role {
            UserRole::SuperAdmin => Ok(req),
            UserRole::Admin | UserRole::Owner if req.school_id == auth.school_id => Ok(req),
            UserRole::Admin | UserRole::Owner => Err(AppError::Authorization("Cannot modify a request from a different school".to_string())),
            UserRole::Teacher if req.school_id == auth.school_id && req.requester_id == Some(auth.user_id) => {
                if req.status != "Pending" {
                    return Err(AppError::Validation("Employees can only edit or delete Pending requests".to_string()));
                }
                Ok(req)
            }
            UserRole::Teacher => Err(AppError::Authorization("Employees can only modify their own requests".to_string())),
            _ => Err(AppError::Authorization("Only authorized request owners can modify requests".to_string())),
        }
    }

    async fn authorize_admin_request(&self, auth: &AuthContext, id: Uuid) -> Result<Request, AppError> {
        let req = self.dao.get_request_by_id(id).await?
            .ok_or_else(|| AppError::NotFound("Request not found".to_string()))?;
        match auth.role {
            UserRole::SuperAdmin => Ok(req),
            UserRole::Admin | UserRole::Owner if req.school_id == auth.school_id => Ok(req),
            UserRole::Admin | UserRole::Owner => Err(AppError::Authorization("Cannot update a request from a different school".to_string())),
            _ => Err(AppError::Authorization("Only admin or superadmin can update requests".to_string())),
        }
    }

    pub async fn update_expense(
        &self,
        auth: &AuthContext,
        id: Uuid,
        mut body: UpdateExpenseBody,
    ) -> Result<Request, AppError> {
        let existing = self.authorize_admin_request(auth, id).await?;
        self.ensure_enabled(existing.school_id).await?;
        if existing.status != "Completed" {
            return Err(AppError::Validation("Can only edit completed expense records".to_string()));
        }
        let new_bill_urls = self.upload_bill_images(std::mem::take(&mut body.bill_images)).await?;
        let remaining_urls = body.bill_image_urls.clone();
        let merged_bills: Option<serde_json::Value> = if remaining_urls.is_some() || !new_bill_urls.is_empty() {
            let mut all = remaining_urls.clone().unwrap_or_default();
            all.extend(new_bill_urls);
            Some(serde_json::to_value(&all).unwrap_or(serde_json::json!([])))
        } else {
            None
        };
        let updated = self.dao.update_expense(id, &body, merged_bills).await?;
        if let Some(remaining) = &remaining_urls {
            for old_url in &existing.bill_images {
                if !remaining.contains(old_url) {
                    self.upload_service.delete_object_by_url(old_url).await;
                }
            }
        }
        Ok(updated)
    }

    pub async fn delete_expense(&self, auth: &AuthContext, id: Uuid) -> Result<(), AppError> {
        self.delete_request(auth, id).await
    }

    // ── Expenses ──────────────────────────────────────────────────────────────

    pub async fn list_expenses(&self, params: ListExpensesParams) -> Result<ExpensesListResponse, AppError> {
        let school_id = params.school_id.ok_or_else(|| AppError::Validation("school_id is required".into()))?;
        self.ensure_enabled(school_id).await?;
        let page = params.page.unwrap_or(1).max(1);
        let limit = params.limit.unwrap_or(20).min(100);
        let include_summary = params.include.as_deref() == Some("summary");

        let (data, total) = self.dao
            .list_expenses(params.school_id, params.search.as_deref(), page, limit)
            .await?;

        let summary = if include_summary {
            Some(self.dao.get_expense_summary(params.school_id).await?)
        } else {
            None
        };

        Ok(ExpensesListResponse { data, total, page, limit, summary })
    }

    pub async fn create_manual_expense(&self, auth: &AuthContext, mut body: CreateExpenseBody) -> Result<Request, AppError> {
        self.ensure_enabled(body.school_id).await?;
        if body.item.trim().is_empty() {
            return Err(AppError::Validation("Item name cannot be empty".to_string()));
        }
        if body.amount_spent <= 0.0 {
            return Err(AppError::Validation("Amount must be greater than 0".to_string()));
        }

        // Set requester_id from auth if not provided
        if body.requester_id.is_none() {
            body.requester_id = Some(auth.user_id);
        }

        // Set paid_by_user_id from auth if not provided
        if body.paid_by_user_id.is_none() {
            body.paid_by_user_id = Some(auth.user_id);
        }

        // Set paid_by_name from requester_name if not provided
        if body.paid_by_name.is_none() {
            body.paid_by_name = Some(body.requester_name.clone());
        }

        let bill_urls = self.upload_bill_images(std::mem::take(&mut body.bill_images)).await?;

        self.dao.create_manual_expense(&body, bill_urls).await
    }
}
