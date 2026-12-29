use std::collections::HashSet;
use std::env;
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    dao::school_dao::SchoolDao,
    dao::{
        AdminPermissionDao, AuthDao, EmployeeDao, EmployeeFormAssignmentDao, EmployeeFormSubmissionDao,
        EmployeeFormTemplateDao, OfferLetterDao,
    },
    error::{ApiResult, AppError},
    models::document_request::{
        CompleteUploadRequest, FileAccessResponse, UploadIntentRequest, UploadIntentResponse,
    },
    models::employee::{
        AssignAdminFormRequest, AssignEmployeeFormRequest, AssignEmployeeFormToSchoolRequest, AssignVendorFormRequest,
        AssignEmployeeFormToSchoolResponse, AssignStaffFormToSchoolResponse, BulkCreateEmployeesRequest,
        BulkCreateEmployeesResponse, BulkCreatedEmployee, BulkEmployeeFormReminderRequest,
        BulkEmployeeReminderResponse, CreateEmployeeFormTemplateRequest, Employee,
        EmployeeFormAssignment, EmployeeFormAssignmentWithTemplate, EmployeeFormSubmission,
        EmployeeFormTemplate, EmployeeInviteRequest, EmployeeInviteResponse, EmployeeWithUser,
        EmployeeManualPdfUploadIntentRequest, EmployeeManualPdfUploadIntentResponse,
        EmployeeManualPdfCompleteUploadRequest, ResendEmployeeInviteResponse, ReviewEmployeeFormRequest,
        RevokeEmployeeFormAssignmentRequest, UpdateEmployeeFormMetadataRequest,
        UpdateEmployeeFormTemplateRequest, UpdateEmployeeRequest,
        ListEmployeeFormsByTemplateQuery, EmployeeFormAssignmentDetailItem, SchoolMember,
        HardDeleteEmployeeFormAssignmentRequest,
    },
    models::form_review_queue::{EmployeeFormReviewQueueItem, FormReviewQueueQuery},
    models::notification::{notification_type, CreateNotification},
    models::offer_letter::{OfferLetterInviteRequest, OfferLetterInviteResponse},
    models::school::SchoolFeature,
    services::{offer_letter_service::build_prefill_url, supabase_client::UserMetadata, EmailService, NotificationService, SupabaseClient, TapTimeMappingService, UploadService},
};

pub struct EmployeeService {
    employee_dao: EmployeeDao,
    employee_form_template_dao: EmployeeFormTemplateDao,
    employee_form_assignment_dao: EmployeeFormAssignmentDao,
    employee_form_submission_dao: EmployeeFormSubmissionDao,
    auth_dao: AuthDao,
    school_dao: SchoolDao,
    supabase_client: SupabaseClient,
    email_service: Arc<EmailService>,
    upload_service: Arc<UploadService>,
    taptime_mapping_service: Arc<TapTimeMappingService>,
    offer_letter_dao: OfferLetterDao,
    notification_service: Arc<NotificationService>,
    admin_permissions: AdminPermissionDao,
}

impl EmployeeService {
    async fn ensure_enabled(&self, school_id: Uuid) -> ApiResult<()> {
        self.school_dao.ensure_feature_enabled(school_id, SchoolFeature::EmployeeManagement).await
    }
    pub fn new(
        employee_dao: EmployeeDao,
        employee_form_template_dao: EmployeeFormTemplateDao,
        employee_form_assignment_dao: EmployeeFormAssignmentDao,
        employee_form_submission_dao: EmployeeFormSubmissionDao,
        auth_dao: AuthDao,
        school_dao: SchoolDao,
        supabase_client: SupabaseClient,
        email_service: Arc<EmailService>,
        upload_service: Arc<UploadService>,
        taptime_mapping_service: Arc<TapTimeMappingService>,
        offer_letter_dao: OfferLetterDao,
        notification_service: Arc<NotificationService>,
        admin_permissions: AdminPermissionDao,
    ) -> Self {
        Self {
            employee_dao,
            employee_form_template_dao,
            employee_form_assignment_dao,
            employee_form_submission_dao,
            auth_dao,
            school_dao,
            supabase_client,
            email_service,
            upload_service,
            taptime_mapping_service,
            offer_letter_dao,
            notification_service,
            admin_permissions,
        }
    }

    fn api_base_url() -> String {
        env::var("API_BASE_URL").unwrap_or_else(|_| "https://api.goddard-app.com".to_string())
    }

    fn employee_dashboard_url() -> String {
        let base = env::var("FRONTEND_URL")
            .unwrap_or_else(|_| "https://goddardschool.org".to_string());
        format!("{}/teacher/dashboard", base)
    }

    // ─── Employee CRUD ─────────────────────────────────────────────────────────

    pub async fn invite_employee(
        &self,
        req: EmployeeInviteRequest,
    ) -> ApiResult<EmployeeInviteResponse> {
        self.ensure_enabled(req.school_id).await?;
        // Validate email basic format
        if req.email.trim().is_empty() || !req.email.contains('@') {
            return Err(AppError::Validation("Invalid email address".to_string()));
        }
        if req.phone.as_deref().map(str::trim).filter(|value| !value.is_empty()).is_none() {
            return Err(AppError::Validation("A phone number is required for a TapTime employee".into()));
        }

        let school_name = self
            .school_dao
            .get_school_name(&req.school_id)
            .await
            .map_err(|_| AppError::NotFound("School not found".to_string()))?;

        // Create user in Supabase (no email sent at this stage)
        let metadata = UserMetadata::new(
            Some(req.school_id),
            Some(req.first_name.clone()),
            Some(req.last_name.clone()),
            Some("Teacher".to_string()),
            req.phone.clone(),
            Some(true),
        )
        .with_school_name(school_name.clone());

        let user_id = match self
            .supabase_client
            .create_user_only_in_supabase(&req.email, metadata)
            .await
        {
            Ok(id_str) => Uuid::parse_str(&id_str)
                .map_err(|_| AppError::Internal("Invalid user ID from Supabase".to_string()))?,
            Err(AppError::Conflict(_)) => {
                // User already exists in Supabase/public.users.
                // Check if the employee record was also created (full success on a prior attempt).
                if self
                    .employee_dao
                    .get_employee_by_email_and_school(&req.email, req.school_id)
                    .await?
                    .is_some()
                {
                    return Err(AppError::Conflict(format!(
                        "Employee with email {} already exists in this school",
                        req.email
                    )));
                }
                // Partial failure recovery: user row exists but employee row was never committed.
                // Look up the existing user_id and fall through to create the employee record.
                self.auth_dao.get_user_id_by_email(&req.email).await?
            }
            Err(e) => return Err(e),
        };

        // Create employee record
        let employee = self
            .employee_dao
            .create_employee(
                user_id,
                req.school_id,
                req.phone.as_deref(),
                req.address.as_deref(),
                req.employee_type.as_deref(),
                req.joined_on,
            )
            .await?;

        // Create 7-day invite token
        let invite_token = self
            .auth_dao
            .create_invite_token(&req.email, "Teacher", req.school_id)
            .await
            .unwrap_or_else(|e| {
                tracing::warn!("Failed to store invite token for {}: {}", req.email, e);
                Uuid::nil()
            });

        let invite_id = invite_token;

        // Send invite email (non-fatal)
        let invite_link = format!(
            "{}/enrollments/activate/{}",
            Self::api_base_url(),
            invite_token
        );
        let email_sent = if invite_token != Uuid::nil() {
            self.email_service
                .send_employee_invite_email(
                    &req.email,
                    &req.first_name,
                    &req.last_name,
                    &invite_link,
                    &school_name,
                )
                .await
                .map(|_| true)
                .unwrap_or_else(|e| {
                    tracing::warn!("Employee invite email failed for {}: {}", req.email, e);
                    false
                })
        } else {
            false
        };

        self.reconcile_taptime_user(req.school_id, user_id).await;
        self.auto_assign_default_forms(req.school_id, employee.id, user_id).await;

        Ok(EmployeeInviteResponse {
            employee_id: employee.id,
            user_id,
            invite_id,
            email_sent,
            offer_letter_required: None,
            offer_letter_sent: None,
            message: if email_sent {
                "Employee invited successfully. Invitation email sent.".to_string()
            } else {
                "Employee record created. Invitation email could not be sent — please resend manually.".to_string()
            },
        })
    }

    pub async fn invite_with_offer_letter(
        &self,
        req: OfferLetterInviteRequest,
    ) -> ApiResult<OfferLetterInviteResponse> {
        let role_str = req.role.as_str();
        if role_str != "employee" && role_str != "admin" {
            return Err(AppError::Validation("role must be 'employee' or 'admin'".to_string()));
        }

        if req.email.trim().is_empty() || !req.email.contains('@') {
            return Err(AppError::Validation("Invalid email address".to_string()));
        }

        let school_name = self.school_dao.get_school_name(&req.school_id).await
            .map_err(|_| AppError::NotFound("School not found".to_string()))?;

        let display_role = if role_str == "admin" { "Admin" } else { "Teacher" };

        let metadata = UserMetadata::new(
            Some(req.school_id),
            Some(req.first_name.clone()),
            Some(req.last_name.clone()),
            Some(display_role.to_string()),
            req.phone.clone(),
            Some(true),
        )
        .with_school_name(school_name.clone());

        let user_id = match self.supabase_client
            .create_user_only_in_supabase(&req.email, metadata)
            .await
        {
            Ok(id_str) => Uuid::parse_str(&id_str)
                .map_err(|_| AppError::Internal("Invalid user ID from Supabase".to_string()))?,
            Err(AppError::Conflict(_)) => {
                if self.employee_dao
                    .get_employee_by_email_and_school(&req.email, req.school_id)
                    .await?
                    .is_some()
                {
                    return Err(AppError::Conflict(format!(
                        "Employee with email {} already exists in this school", req.email
                    )));
                }
                self.auth_dao.get_user_id_by_email(&req.email).await?
            }
            Err(e) => return Err(e),
        };

        let employee = self.employee_dao
            .create_employee_pending_offer(
                user_id,
                req.school_id,
                req.phone.as_deref(),
                None,
                req.employee_type.as_deref(),
                req.joined_on,
            )
            .await?;

        // For admin role, set permissions
        if role_str == "admin" {
            if let Some(perms) = req.permissions.clone() {
                let _ = self.auth_dao.update_admin_user(user_id, None, None, None, Some(perms)).await;
            }
        }

        self.reconcile_taptime_user(req.school_id, user_id).await;
        self.auto_assign_default_forms(req.school_id, employee.id, user_id).await;

        let invite_token = self.auth_dao
            .create_invite_token(&req.email, display_role, req.school_id)
            .await
            .unwrap_or(Uuid::nil());

        let school = self.school_dao.get_school_by_id(&req.school_id).await?
            .ok_or_else(|| AppError::NotFound("School not found".to_string()))?;
        let fillout_form_id = school.offer_letter_fillout_form_id;

        let offer = self.offer_letter_dao.create(
            req.school_id,
            employee.id,
            &req.first_name,
            &req.last_name,
            &req.email,
            req.phone.as_deref(),
            fillout_form_id.as_deref(),
            req.custom_fields.as_ref(),
        ).await?;
        self.employee_dao.set_offer_status(employee.id, req.school_id, "draft").await?;

        let offer_sent = if fillout_form_id.is_some() && invite_token != Uuid::nil() {
            let prefill_url = build_prefill_url(&offer, invite_token);
            let account_setup_url = format!(
                "{}/enrollments/activate/{}",
                Self::api_base_url(),
                invite_token
            );
            self.offer_letter_dao.set_sent(employee.id, req.school_id, &prefill_url).await?;
            self.employee_dao.set_offer_status(employee.id, req.school_id, "offer_sent").await?;
            let app_base = env::var("FRONTEND_URL").unwrap_or_else(|_| "https://goddardschool.org".to_string());
            let _ = self.email_service.send_offer_letter_email(
                &req.email, &req.first_name, &req.last_name,
                &school_name, display_role, &offer.id.to_string(), &app_base, &account_setup_url,
            ).await;
            let body = format!("Your offer letter from {} is ready to review and sign.", school_name);
            self.notification_service.notify_user(user_id, CreateNotification {
                school_id: req.school_id,
                notification_type: notification_type::OFFER_LETTER_SENT.to_string(),
                title: "Your Offer Letter is Ready".to_string(),
                body,
                related_entity_id: Some(offer.id),
                related_entity_type: Some("offer_letter".to_string()),
                action_url: Some("/teacher/offer-letter".to_string()),
            }).await;
            true
        } else {
            false
        };

        Ok(OfferLetterInviteResponse {
            employee_id: employee.id,
            user_id,
            offer_letter_id: offer.id,
            offer_sent,
            message: if offer_sent {
                "Offer letter sent successfully.".to_string()
            } else {
                "Employee created. Configure a Fillout Form URL to send the offer letter.".to_string()
            },
        })
    }

    pub async fn resend_employee_invite(
        &self,
        employee_id: Uuid,
        school_id: Uuid,
    ) -> ApiResult<ResendEmployeeInviteResponse> {
        let employee = self
            .employee_dao
            .get_employee_by_id(employee_id, school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Employee not found".to_string()))?;
        if employee.is_verified == Some(true) {
            return Err(AppError::Conflict(
                "Employee has already completed password setup".to_string(),
            ));
        }
        let school_name = self
            .school_dao
            .get_school_name(&school_id)
            .await
            .map_err(|_| AppError::NotFound("School not found".to_string()))?;
        let token = self
            .auth_dao
            .create_invite_token(&employee.email, "Teacher", school_id)
            .await?;
        let link = format!("{}/enrollments/activate/{}", Self::api_base_url(), token);
        let email_sent = match self
            .email_service
            .send_employee_invite_email(
                &employee.email,
                &employee.first_name,
                &employee.last_name,
                &link,
                &school_name,
            )
            .await
        {
            Ok(_) => true,
            Err(error) => {
                tracing::error!(
                    "Employee resend invite email failed for {}: {}",
                    employee.email,
                    error
                );
                false
            }
        };
        Ok(ResendEmployeeInviteResponse {
            employee_id,
            email_sent,
            message: if email_sent {
                "Employee invitation resent".to_string()
            } else {
                "Employee invitation was created but email delivery failed".to_string()
            },
        })
    }

    pub async fn bulk_create_employees(
        &self,
        req: BulkCreateEmployeesRequest,
    ) -> ApiResult<BulkCreateEmployeesResponse> {
        const DEFAULT_EMPLOYEE_PASSWORD: &str = "Keller@2026";

        if req.employees.is_empty() {
            return Err(AppError::Validation(
                "employees must contain at least one employee".to_string(),
            ));
        }

        self.school_dao
            .get_school_name(&req.school_id)
            .await
            .map_err(|_| AppError::NotFound("School not found".to_string()))?;

        let mut submitted_emails = HashSet::new();
        for (index, employee) in req.employees.iter().enumerate() {
            let row = index + 1;
            if employee.first_name.trim().is_empty() {
                return Err(AppError::Validation(format!(
                    "employees[{}].first_name is required",
                    row
                )));
            }
            if employee.last_name.trim().is_empty() {
                return Err(AppError::Validation(format!(
                    "employees[{}].last_name is required",
                    row
                )));
            }
            if employee.phone_number.as_deref().map(str::trim).filter(|value| !value.is_empty()).is_none() {
                return Err(AppError::Validation(format!(
                    "employees[{}].phone_number is required for TapTime",
                    row
                )));
            }
            let email = employee.email.trim();
            if email.is_empty() || !email.contains('@') || !email.contains('.') {
                return Err(AppError::Validation(format!(
                    "employees[{}].email is invalid",
                    row
                )));
            }

            let normalized_email = email.to_lowercase();
            if !submitted_emails.insert(normalized_email) {
                return Err(AppError::Conflict(format!(
                    "Duplicate email in request: {}",
                    email
                )));
            }
            if self.auth_dao.user_exists_by_email(email).await? {
                return Err(AppError::Conflict(format!(
                    "User with email {} already exists",
                    email
                )));
            }
        }

        let mut created_user_ids = Vec::new();
        let mut created_employees = Vec::with_capacity(req.employees.len());
        for employee_input in req.employees {
            let email = employee_input.email.trim().to_string();
            let metadata = UserMetadata::new(
                Some(req.school_id),
                Some(employee_input.first_name.trim().to_string()),
                Some(employee_input.last_name.trim().to_string()),
                Some("Teacher".to_string()),
                employee_input.phone_number.clone(),
                Some(true),
            );

            let user_id = match self
                .supabase_client
                .create_user_with_password_in_supabase(&email, DEFAULT_EMPLOYEE_PASSWORD, metadata)
                .await
            {
                Ok(id) => match Uuid::parse_str(&id) {
                    Ok(id) => id,
                    Err(_) => {
                        self.cleanup_bulk_users(&created_user_ids).await;
                        return Err(AppError::Internal(
                            "Invalid user ID returned by Supabase".to_string(),
                        ));
                    }
                },
                Err(error) => {
                    self.cleanup_bulk_users(&created_user_ids).await;
                    return Err(error);
                }
            };
            created_user_ids.push(user_id);

            let employee = match self
                .employee_dao
                .create_employee(
                    user_id,
                    req.school_id,
                    employee_input.phone_number.as_deref(),
                    None,
                    None,
                    None,
                )
                .await
            {
                Ok(employee) => employee,
                Err(error) => {
                    self.cleanup_bulk_users(&created_user_ids).await;
                    return Err(error);
                }
            };
            self.auto_assign_default_forms(req.school_id, employee.id, user_id).await;
            created_employees.push(BulkCreatedEmployee {
                employee_id: employee.id,
                user_id,
                email,
            });
        }

        Ok(BulkCreateEmployeesResponse {
            school_id: req.school_id,
            created_count: created_employees.len(),
            employees: created_employees,
        })
    }

    async fn auto_assign_default_forms(&self, school_id: Uuid, employee_id: Uuid, user_id: Uuid) {
        let templates = match self.employee_form_template_dao.get_school_default_templates(school_id).await {
            Ok(t) => t,
            Err(e) => {
                tracing::warn!(%school_id, %employee_id, "Failed to fetch default employee forms: {}", e);
                return;
            }
        };
        if templates.is_empty() {
            return;
        }
        let pairs: Vec<(Uuid, bool)> = templates.iter().map(|t| (t.id, t.is_required.unwrap_or(false))).collect();
        if let Err(e) = self.employee_form_assignment_dao
            .assign_default_templates_to_employee(school_id, employee_id, user_id, &pairs)
            .await
        {
            tracing::warn!(%employee_id, "Failed to auto-assign default employee forms: {}", e);
        }
    }

    async fn cleanup_bulk_users(&self, user_ids: &[Uuid]) {
        for user_id in user_ids.iter().rev() {
            if let Err(error) = self.auth_dao.delete_user_by_id(*user_id).await {
                tracing::error!(
                    "Failed to remove public user {} after bulk employee create failure: {}",
                    user_id,
                    error
                );
            }
            if let Err(error) = self.supabase_client.delete_user_by_id(*user_id).await {
                tracing::error!(
                    "Failed to remove auth user {} after bulk employee create failure: {}",
                    user_id,
                    error
                );
            }
        }
    }

    pub async fn get_current_employee(
        &self,
        user_id: Uuid,
        school_id: Uuid,
    ) -> ApiResult<EmployeeWithUser> {
        self.employee_dao
            .get_employee_by_user_id_with_user(user_id, school_id)
            .await?
            .ok_or_else(|| {
                AppError::NotFound("Employee record not found for current user".to_string())
            })
    }

    pub async fn get_employees(&self, school_id: Uuid) -> ApiResult<Vec<EmployeeWithUser>> {
        self.ensure_enabled(school_id).await?;
        self.employee_dao.get_employees_by_school(school_id).await
    }

    pub async fn get_employee_by_id(
        &self,
        employee_id: Uuid,
        school_id: Uuid,
    ) -> ApiResult<EmployeeWithUser> {
        self.employee_dao
            .get_employee_by_id(employee_id, school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Employee not found".to_string()))
    }

    pub async fn update_employee(
        &self,
        employee_id: Uuid,
        school_id: Uuid,
        req: UpdateEmployeeRequest,
    ) -> ApiResult<Employee> {
        let employee = self.employee_dao
            .update_employee(employee_id, school_id, &req)
            .await?;
        if req.first_name.is_some() || req.last_name.is_some() {
            let first = req.first_name.as_deref().unwrap_or("");
            let last = req.last_name.as_deref().unwrap_or("");
            let _ = self.auth_dao.update_user_names(employee.user_id, first, last).await;
        }
        self.reconcile_taptime_user(school_id, employee.user_id).await;
        Ok(employee)
    }

    async fn reconcile_taptime_user(&self, school_id: Uuid, user_id: Uuid) {
        if let Err(error) = self.taptime_mapping_service.reconcile_user_email(school_id, user_id).await {
            tracing::warn!(%school_id, %user_id, error = %error, "TapTime email reconciliation deferred after employee change");
        }
    }

    pub async fn deactivate_employee(&self, employee_id: Uuid, school_id: Uuid) -> ApiResult<()> {
        self.ensure_enabled(school_id).await?;
        self.employee_dao
            .deactivate_employee(employee_id, school_id)
            .await?;
        Ok(())
    }

    pub async fn activate_employee(&self, employee_id: Uuid, school_id: Uuid) -> ApiResult<()> {
        self.ensure_enabled(school_id).await?;
        self.employee_dao
            .activate_employee(employee_id, school_id)
            .await?;
        Ok(())
    }

    // ─── Employee Form Templates ────────────────────────────────────────────────

    pub async fn create_form_template(
        &self,
        req: CreateEmployeeFormTemplateRequest,
    ) -> ApiResult<EmployeeFormTemplate> {
        self.employee_form_template_dao.create_template(&req).await
    }

    pub async fn get_form_templates(
        &self,
        school_id: Uuid,
    ) -> ApiResult<Vec<EmployeeFormTemplate>> {
        self.employee_form_template_dao
            .get_templates_by_school(school_id)
            .await
    }

    pub async fn update_form_template(
        &self,
        req: UpdateEmployeeFormTemplateRequest,
    ) -> ApiResult<EmployeeFormTemplate> {
        self.employee_form_template_dao.update_template(&req).await
    }

    pub async fn delete_form_template(&self, form_id: Uuid, school_id: Uuid) -> ApiResult<()> {
        self.ensure_enabled(school_id).await?;
        let pdf_key = self
            .employee_form_template_dao
            .get_template_by_id(form_id, school_id)
            .await?
            .and_then(|template| template.pdf_storage_key);
        self.employee_form_template_dao
            .delete_template(form_id, school_id)
            .await?;
        if let Some(key) = pdf_key {
            if let Err(error) = self.upload_service.delete_document_object(&key).await {
                tracing::warn!("Unable to remove deleted employee template PDF: {}", error);
            }
        }
        Ok(())
    }

    pub async fn employee_template_pdf_upload_intent(
        &self,
        id: Uuid,
        school_id: Uuid,
        data: &UploadIntentRequest,
    ) -> ApiResult<UploadIntentResponse> {
        if data.content_type != "application/pdf"
            || data.file_size_bytes <= 0
            || data.file_size_bytes > crate::services::upload_service::DOCUMENT_MAX_SIZE_BYTES
        {
            return Err(AppError::Validation(
                "Upload a PDF template no larger than 10 MB".into(),
            ));
        }
        self.employee_form_template_dao
            .get_template_by_id(id, school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Employee form template not found".into()))?;
        let key = format!(
            "private/schools/{}/employee-form-templates/{}/{}.pdf",
            school_id,
            id,
            Uuid::new_v4()
        );
        Ok(UploadIntentResponse {
            storage_key: key.clone(),
            upload_url: self
                .upload_service
                .create_document_upload_url(&key, &data.content_type, data.file_size_bytes)
                .await?,
            expires_in_seconds: 300,
        })
    }

    pub async fn complete_employee_template_pdf_upload(
        &self,
        id: Uuid,
        school_id: Uuid,
        data: &CompleteUploadRequest,
    ) -> ApiResult<EmployeeFormTemplate> {
        if data.content_type != "application/pdf"
            || !data.storage_key.starts_with(&format!(
                "private/schools/{}/employee-form-templates/{}/",
                school_id, id
            ))
        {
            return Err(AppError::Validation(
                "Invalid employee form template PDF upload".into(),
            ));
        }
        self.upload_service
            .verify_document_object(&data.storage_key, &data.content_type, data.file_size_bytes)
            .await?;
        let previous = self
            .employee_form_template_dao
            .get_template_by_id(id, school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Employee form template not found".into()))?;
        let updated = self
            .employee_form_template_dao
            .set_pdf(
                id,
                school_id,
                &data.storage_key,
                &data.file_name,
                &data.content_type,
                data.file_size_bytes,
            )
            .await?;
        if let Some(old_key) = previous
            .pdf_storage_key
            .filter(|key| key != &data.storage_key)
        {
            if let Err(error) = self.upload_service.delete_document_object(&old_key).await {
                tracing::warn!("Unable to remove replaced employee template PDF: {}", error);
            }
        }
        Ok(updated)
    }

    pub async fn employee_template_pdf_access_url(
        &self,
        id: Uuid,
        school_id: Uuid,
        download: bool,
    ) -> ApiResult<FileAccessResponse> {
        let template = self
            .employee_form_template_dao
            .get_template_by_id(id, school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Employee form template not found".into()))?;
        let key = template
            .pdf_storage_key
            .ok_or_else(|| AppError::NotFound("No PDF template is attached".into()))?;
        Ok(FileAccessResponse {
            url: self
                .upload_service
                .create_document_access_url(&key, download, None)
                .await?,
            expires_in_seconds: 300,
        })
    }

    pub async fn remove_employee_template_pdf(&self, id: Uuid, school_id: Uuid) -> ApiResult<()> {
        self.ensure_enabled(school_id).await?;
        if let Some(key) = self
            .employee_form_template_dao
            .clear_pdf(id, school_id)
            .await?
        {
            self.upload_service.delete_document_object(&key).await?;
        }
        Ok(())
    }

    // ─── Employee Form Assignments ──────────────────────────────────────────────

    pub async fn assign_form(
        &self,
        req: AssignEmployeeFormRequest,
        assigned_by: Uuid,
    ) -> ApiResult<EmployeeFormAssignment> {
        // Get employee to find user_id and email
        let employee = self
            .employee_dao
            .get_employee_by_id(req.employee_id, req.school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Employee not found".to_string()))?;

        // Get template to send notification with form name / due date
        let template = self
            .employee_form_template_dao
            .get_template_by_id(req.employee_form_template_id, req.school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Employee form template not found".to_string()))?;

        let is_required = req.is_required.unwrap_or(false);

        let assignment = self
            .employee_form_assignment_dao
            .create_assignment(
                req.employee_id,
                employee.user_id,
                req.school_id,
                req.employee_form_template_id,
                assigned_by,
                is_required,
            )
            .await?;

        // Send notification email (non-fatal)
        let due_date_str = template
            .due_date
            .map(|d| d.format("%B %d, %Y").to_string())
            .unwrap_or_default();
        let employee_name = format!("{} {}", employee.first_name, employee.last_name);

        let email_svc = self.email_service.clone();
        let email = employee.email.clone();
        let form_name = template.form_name.clone();
        let dashboard_url = Self::employee_dashboard_url();

        tokio::spawn(async move {
            if let Err(e) = email_svc
                .send_employee_form_assigned_email(
                    &email,
                    &employee_name,
                    &form_name,
                    &due_date_str,
                    &dashboard_url,
                )
                .await
            {
                tracing::warn!("Employee form assigned email failed: {}", e);
            }
        });

        Ok(assignment)
    }

    pub async fn assign_form_to_all_employees(
        &self,
        req: AssignEmployeeFormToSchoolRequest,
        assigned_by: Uuid,
    ) -> ApiResult<AssignEmployeeFormToSchoolResponse> {
        let template = self
            .employee_form_template_dao
            .get_template_by_id(req.employee_form_template_id, req.school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Employee form template not found".to_string()))?;

        if template.status.as_deref() == Some("inactive") || template.is_active == Some(false) {
            return Err(AppError::Validation(
                "Cannot assign an inactive employee form template".to_string(),
            ));
        }

        let (total_active_staff, already_assigned, newly_assigned) = self
            .employee_form_assignment_dao
            .assign_template_to_school_employees(
                req.school_id,
                req.employee_form_template_id,
                assigned_by,
                req.is_required.unwrap_or(false),
            )
            .await?;

        Ok(AssignEmployeeFormToSchoolResponse {
            school_id: req.school_id,
            employee_form_template_id: req.employee_form_template_id,
            total_active_staff,
            already_assigned,
            newly_assigned,
        })
    }

    pub async fn assign_form_to_all_staff(
        &self,
        req: AssignEmployeeFormToSchoolRequest,
        assigned_by: Uuid,
    ) -> ApiResult<AssignStaffFormToSchoolResponse> {
        let template = self
            .employee_form_template_dao
            .get_template_by_id(req.employee_form_template_id, req.school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Form template not found".to_string()))?;
        if template.status.as_deref() == Some("inactive") || template.is_active == Some(false) {
            return Err(AppError::Validation("Cannot assign an inactive form template".to_string()));
        }
        let (total_active_staff, already_assigned, newly_assigned) = self
            .employee_form_assignment_dao
            .assign_template_to_all_staff(req.school_id, req.employee_form_template_id, assigned_by, req.is_required.unwrap_or(false))
            .await?;
        Ok(AssignStaffFormToSchoolResponse {
            school_id: req.school_id,
            employee_form_template_id: req.employee_form_template_id,
            total_active_staff,
            already_assigned,
            newly_assigned,
        })
    }

    pub async fn get_assignments_by_employee(
        &self,
        employee_id: Uuid,
    ) -> ApiResult<Vec<EmployeeFormAssignmentWithTemplate>> {
        let mut assignments = self.employee_form_assignment_dao
            .get_assignments_by_employee(employee_id)
            .await?;
        let s3_base_url = std::env::var("S3_BASE_URL").unwrap_or_default();
        for a in &mut assignments {
            if a.submission_source.as_deref() == Some("manual_upload") {
                if let Some(key) = &a.manual_pdf_storage_key {
                    a.recent_pdf_link = Some(format!("{}/{}", s3_base_url.trim_end_matches('/'), key));
                }
            }
        }
        Ok(assignments)
    }

    pub async fn get_assignments_by_school(
        &self,
        school_id: Uuid,
        is_elevated: bool,
    ) -> ApiResult<Vec<EmployeeFormAssignmentWithTemplate>> {
        self.ensure_enabled(school_id).await?;
        let mut assignments = self.employee_form_assignment_dao
            .get_assignments_by_school(school_id, is_elevated)
            .await?;
        let s3_base_url = std::env::var("S3_BASE_URL").unwrap_or_default();
        for a in &mut assignments {
            if a.submission_source.as_deref() == Some("manual_upload") {
                if let Some(key) = &a.manual_pdf_storage_key {
                    a.recent_pdf_link = Some(format!("{}/{}", s3_base_url.trim_end_matches('/'), key));
                }
            }
        }
        Ok(assignments)
    }

    pub async fn get_review_queue(
        &self,
        query: &FormReviewQueueQuery,
    ) -> ApiResult<Vec<EmployeeFormReviewQueueItem>> {
        let mut items = self
            .employee_form_assignment_dao
            .get_review_queue(query.school_id)
            .await?;
        if let Some(form_template_id) = query.form_template_id {
            items.retain(|item| item.form_template_id == form_template_id);
        }
        if let Some(is_secure) = query.is_secure {
            items.retain(|item| item.is_secure == is_secure);
        }
        if let Some(search) = query
            .search
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            let needle = search.to_lowercase();
            items.retain(|item| {
                format!(
                    "{} {} {}",
                    item.employee_first_name, item.employee_last_name, item.employee_email
                )
                .to_lowercase()
                .contains(&needle)
            });
        }
        let ascending = query
            .sort_direction
            .as_deref()
            .map(|value| value.eq_ignore_ascii_case("asc"))
            .unwrap_or(false);
        if query
            .sort_by
            .as_deref()
            .map(|value| value.eq_ignore_ascii_case("name"))
            .unwrap_or(false)
        {
            items.sort_by_key(|item| {
                format!(
                    "{} {}",
                    item.employee_first_name.to_lowercase(),
                    item.employee_last_name.to_lowercase()
                )
            });
        } else {
            items.sort_by_key(|item| item.submitted_at);
        }
        if !ascending {
            items.reverse();
        }
        Ok(items)
    }

    pub async fn review_assignment(
        &self,
        req: ReviewEmployeeFormRequest,
        reviewer_id: Uuid,
    ) -> ApiResult<EmployeeFormAssignment> {
        let assignment = self
            .employee_form_assignment_dao
            .review_assignment(
                req.assignment_id,
                req.school_id,
                &req.status,
                reviewer_id,
                req.notes.as_deref(),
                req.approved_form_name.as_deref(),
            )
            .await?;

        // Send approval/rejection email (non-fatal)
        let notes = req.notes.unwrap_or_default();
        let status = req.status.clone();
        let employee = if let Some(emp_id) = assignment.employee_id {
            self.employee_dao.get_employee_by_id(emp_id, req.school_id).await
        } else {
            Ok(None)
        };
        let template = self
            .employee_form_template_dao
            .get_template_by_id(assignment.employee_form_template_id, req.school_id)
            .await;

        if let (Ok(Some(emp)), Ok(Some(tpl))) = (employee, template) {
            let email_svc = self.email_service.clone();
            let email = emp.email;
            let name = format!("{} {}", emp.first_name, emp.last_name);
            let form_name = tpl.form_name;

            tokio::spawn(async move {
                let result = if status == "approved" {
                    email_svc
                        .send_employee_form_approved_email(&email, &name, &form_name, &notes)
                        .await
                } else {
                    email_svc
                        .send_employee_form_rejected_email(&email, &name, &form_name, &notes)
                        .await
                };
                if let Err(e) = result {
                    tracing::warn!("Employee form review email failed: {}", e);
                }
            });
        }

        Ok(assignment)
    }

    pub async fn bulk_review_employee_form_assignments(
        &self,
        request: crate::models::employee::BulkReviewEmployeeFormAssignmentRequest,
        auth_user_id: Uuid,
        is_elevated: bool,
    ) -> ApiResult<crate::models::student_form_assignment_review::BulkActionResponse> {
        if request.assignment_ids.is_empty() {
            return Err(AppError::Validation("At least one assignment is required".to_string()));
        }
        if request.status != "approved" && request.status != "rejected" {
            return Err(AppError::Validation("Review status must be 'approved' or 'rejected'".to_string()));
        }
        if !is_elevated && self.employee_form_assignment_dao.has_any_secure(&request.assignment_ids).await? {
            return Err(AppError::Authorization(
                "Selection contains secure assignments. Only SuperAdmin or Owner can perform bulk actions on secure assignments.".to_string()
            ));
        }
        let count = self.employee_form_assignment_dao
            .bulk_review_employee_form_assignments_elevated(&request, auth_user_id, is_elevated)
            .await?;
        Ok(crate::models::student_form_assignment_review::BulkActionResponse { updated_count: count as i64 })
    }

    pub async fn get_assignment_details(&self, assignment_id: Uuid) -> ApiResult<(Uuid, Option<Uuid>, Option<Uuid>, Uuid)> {
        self.employee_form_assignment_dao
            .get_assignment_details(assignment_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Employee form assignment not found".into()))
    }

    pub async fn revoke_assignment(&self, req: RevokeEmployeeFormAssignmentRequest) -> ApiResult<EmployeeFormAssignment> {
        if req.notes.trim().is_empty() {
            return Err(AppError::Validation("Revocation reason is required".into()));
        }
        self.employee_form_assignment_dao.revoke_assignment(&req).await
    }

    pub async fn update_form_metadata(&self, id: Uuid, school_id: Uuid, req: UpdateEmployeeFormMetadataRequest) -> ApiResult<EmployeeFormAssignment> {
        self.employee_form_assignment_dao.update_approved_metadata(id, school_id, &req).await
    }

    pub async fn delete_assignment(&self, assignment_id: Uuid, school_id: Uuid) -> ApiResult<()> {
        self.ensure_enabled(school_id).await?;
        self.employee_form_assignment_dao
            .delete_assignment(assignment_id, school_id)
            .await
    }

    pub async fn bulk_delete_employee_form_assignments(
        &self,
        request: crate::models::employee::BulkDeleteEmployeeFormAssignmentRequest,
        is_elevated: bool,
    ) -> ApiResult<crate::models::student_form_assignment_review::BulkActionResponse> {
        self.ensure_enabled(request.school_id).await?;
        if !is_elevated && self.employee_form_assignment_dao.has_any_secure(&request.assignment_ids).await? {
            return Err(AppError::Authorization(
                "Selection contains secure assignments. Only SuperAdmin or Owner can perform bulk actions on secure assignments.".to_string()
            ));
        }
        let n = self.employee_form_assignment_dao.bulk_delete(&request).await?;
        Ok(crate::models::student_form_assignment_review::BulkActionResponse { updated_count: n as i64 })
    }

    pub async fn hard_delete_form_assignment(&self, assignment_id: Uuid, req: HardDeleteEmployeeFormAssignmentRequest, auth: &crate::middleware::auth::AuthContext) -> ApiResult<()> {
        use crate::models::admin_permission::{EMPLOYEE_FORMS, MANAGE_EMPLOYEES};
        self.admin_permissions.ensure_any_permission(auth, &[EMPLOYEE_FORMS, MANAGE_EMPLOYEES]).await?;
        self.employee_form_assignment_dao.hard_delete(assignment_id, req.school_id, auth.user_id, &req.reason).await
    }

    // ─── Form Submissions (Fillout webhook) ─────────────────────────────────────

    pub async fn handle_form_webhook(
        &self,
        assignment_id: Uuid,
        fillout_submission_id: &str,
        form_data: Option<&serde_json::Value>,
        metadata: Option<&serde_json::Value>,
        edit_link: Option<&str>,
        pdf_link: Option<&str>,
        submitted_at: Option<chrono::DateTime<chrono::Utc>>,
    ) -> ApiResult<EmployeeFormSubmission> {
        let (school_id, employee_id, _vendor_id, template_id) = self
            .employee_form_assignment_dao
            .get_assignment_details(assignment_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Employee form assignment not found".to_string()))?;

        let submission = self
            .employee_form_submission_dao
            .upsert_submission(
                school_id,
                employee_id,
                None,
                assignment_id,
                template_id,
                fillout_submission_id,
                form_data,
                metadata,
                edit_link,
                pdf_link,
                submitted_at,
            )
            .await?;

        let _ = self
            .employee_form_assignment_dao
            .update_assignment_status(assignment_id, "in_progress", edit_link, pdf_link)
            .await;

        Ok(submission)
    }

    pub async fn get_submission_by_assignment(
        &self,
        assignment_id: Uuid,
    ) -> ApiResult<Option<EmployeeFormSubmission>> {
        self.employee_form_submission_dao
            .get_submission_by_assignment(assignment_id)
            .await
    }

    pub async fn get_submissions_by_employee(
        &self,
        employee_id: Uuid,
    ) -> ApiResult<Vec<EmployeeFormSubmission>> {
        self.employee_form_submission_dao
            .get_submissions_by_employee(employee_id)
            .await
    }

    // ─── Bulk Reminders ─────────────────────────────────────────────────────────

    pub async fn send_bulk_reminders(
        &self,
        req: BulkEmployeeFormReminderRequest,
    ) -> ApiResult<BulkEmployeeReminderResponse> {
        let dashboard_url = Self::employee_dashboard_url();
        let mut total_sent: i32 = 0;
        let mut total_failed: i32 = 0;
        let mut failed_emails: Vec<String> = Vec::new();

        for reminder in &req.reminders {
            let result = self
                .email_service
                .send_employee_form_reminder_email(
                    &reminder.employee_email,
                    &reminder.employee_name,
                    &reminder.form_name,
                    &reminder.due_date,
                    &dashboard_url,
                )
                .await;

            match result {
                Ok(_) => total_sent += 1,
                Err(e) => {
                    tracing::warn!(
                        "Reminder email failed for {}: {}",
                        reminder.employee_email,
                        e
                    );
                    total_failed += 1;
                    failed_emails.push(reminder.employee_email.clone());
                }
            }
        }

        Ok(BulkEmployeeReminderResponse {
            total_sent,
            total_failed,
            failed_emails,
            message: format!("Sent {} reminder(s), {} failed.", total_sent, total_failed),
        })
    }

    pub async fn create_employee_manual_pdf_upload_intent(
        &self,
        req: EmployeeManualPdfUploadIntentRequest,
    ) -> Result<EmployeeManualPdfUploadIntentResponse, AppError> {
        if req.content_type != "application/pdf" {
            return Err(AppError::Validation("Only PDF files are allowed".to_string()));
        }

        if req.file_size_bytes > 10 * 1024 * 1024 {
            return Err(AppError::Validation("File size exceeds 10 MB limit".to_string()));
        }

        let storage_key = format!(
            "private/schools/{}/form-assignments/{}/manual/{}.pdf",
            req.school_id,
            req.assignment_id,
            Uuid::new_v4()
        );

        let upload_url = self.upload_service
            .create_document_upload_url(&storage_key, &req.content_type, req.file_size_bytes)
            .await?;

        Ok(EmployeeManualPdfUploadIntentResponse {
            storage_key,
            upload_url,
            expires_in_seconds: 300,
        })
    }

    pub async fn complete_employee_manual_pdf_upload(
        &self,
        assignment_id: Uuid,
        school_id: Uuid,
        req: EmployeeManualPdfCompleteUploadRequest,
        uploader_id: Uuid,
        approved_form_name: Option<String>,
    ) -> Result<EmployeeFormAssignment, AppError> {
        self.upload_service
            .verify_document_object(&req.storage_key, "application/pdf", req.file_size_bytes)
            .await?;

        let assignment = self.employee_form_assignment_dao
            .complete_manual_pdf_upload(
                assignment_id,
                school_id,
                &req.storage_key,
                &req.file_name,
                "application/pdf",
                req.file_size_bytes,
                &req.uploaded_by,
                uploader_id,
                approved_form_name.as_deref(),
            )
            .await?;

        Ok(assignment)
    }

    pub async fn get_employee_manual_pdf_access_url(
        &self,
        assignment_id: Uuid,
        school_id: Uuid,
    ) -> Result<String, AppError> {
        let storage_key = self.employee_form_assignment_dao
            .get_manual_pdf_storage_key(assignment_id, school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Manual PDF not found".to_string()))?;

        let url = self.upload_service
            .create_document_access_url(&storage_key, false, None)
            .await?;

        Ok(url)
    }

    pub async fn remove_employee_manual_pdf(
        &self,
        assignment_id: Uuid,
        school_id: Uuid,
    ) -> Result<EmployeeFormAssignment, AppError> {
        if let Ok(Some(storage_key)) = self.employee_form_assignment_dao.get_manual_pdf_storage_key(assignment_id, school_id).await {
            let _ = self.upload_service.delete_document_object(&storage_key).await;
        }

        let assignment = self.employee_form_assignment_dao
            .remove_manual_pdf(assignment_id, school_id)
            .await?;

        Ok(assignment)
    }

    pub async fn upload_employee_manual_pdf(
        &self,
        assignment_id: Uuid,
        school_id: Uuid,
        file_bytes: Vec<u8>,
        file_name: String,
        uploaded_by: String,
        uploader_id: Uuid,
        approved_form_name: Option<String>,
    ) -> Result<EmployeeFormAssignment, AppError> {
        // Validate file size (max 10 MB)
        if file_bytes.len() > 10 * 1024 * 1024 {
            return Err(AppError::Validation("File size exceeds 10 MB limit".to_string()));
        }

        // Generate S3 storage key
        let storage_key = format!(
            "private/schools/{}/form-assignments/{}/manual/{}.pdf",
            school_id,
            assignment_id,
            Uuid::new_v4()
        );

        // Upload file to S3
        self.upload_service
            .upload_document(&storage_key, file_bytes.clone(), "application/pdf")
            .await?;

        // Update assignment in database
        let assignment = self.employee_form_assignment_dao
            .complete_manual_pdf_upload(
                assignment_id,
                school_id,
                &storage_key,
                &file_name,
                "application/pdf",
                file_bytes.len() as i64,
                &uploaded_by,
                uploader_id,
                approved_form_name.as_deref(),
            )
            .await?;

        Ok(assignment)
    }

    pub async fn list_form_assignments_by_template(&self, q: &ListEmployeeFormsByTemplateQuery) -> ApiResult<Vec<EmployeeFormAssignmentDetailItem>> {
        self.employee_form_assignment_dao.list_by_template(q).await
    }

    pub async fn update_assignment_secure(&self, id: Uuid, school_id: Uuid, is_secure: bool, secured_by: Option<Uuid>) -> ApiResult<()> {
        self.employee_form_assignment_dao.update_secure(id, school_id, is_secure, secured_by).await
    }

    pub async fn update_assignment_secure_self(&self, id: Uuid, school_id: Uuid, is_secure: bool, auth: &crate::middleware::auth::AuthContext) -> ApiResult<()> {
        let secured_by = if is_secure { Some(auth.user_id) } else { None };
        let owner_user_id = self.employee_form_assignment_dao.get_assignment_user_id(id, school_id).await?;
        match owner_user_id {
            Some(uid) if uid == auth.user_id => self.employee_form_assignment_dao.update_secure(id, school_id, is_secure, secured_by).await,
            _ => Err(AppError::Authorization("You can only update secure flag on your own assignments".to_string())),
        }
    }

    pub async fn get_assignment_is_secure(&self, id: Uuid, school_id: Uuid) -> ApiResult<bool> {
        self.employee_form_assignment_dao.get_assignment_is_secure(id, school_id).await
    }

    pub async fn bulk_update_secure(&self, assignment_ids: &[Uuid], school_id: Uuid, is_secure: bool, secured_by: Option<Uuid>) -> ApiResult<u64> {
        self.employee_form_assignment_dao.bulk_update_secure(assignment_ids, school_id, is_secure, secured_by).await
    }

    pub async fn assign_admin_form(
        &self,
        req: AssignAdminFormRequest,
        assigned_by: Uuid,
    ) -> ApiResult<EmployeeFormAssignment> {
        // Verify the template exists
        let _template = self
            .employee_form_template_dao
            .get_template_by_id(req.employee_form_template_id, req.school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Employee form template not found".to_string()))?;

        let is_required = req.is_required.unwrap_or(false);

        let assignment = self
            .employee_form_assignment_dao
            .create_admin_assignment(
                req.admin_user_id,
                req.school_id,
                req.employee_form_template_id,
                assigned_by,
                is_required,
            )
            .await?;

        Ok(assignment)
    }

    pub async fn assign_vendor_form(
        &self,
        req: AssignVendorFormRequest,
        assigned_by: Uuid,
    ) -> ApiResult<EmployeeFormAssignment> {
        let _template = self
            .employee_form_template_dao
            .get_template_by_id(req.employee_form_template_id, req.school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Employee form template not found".to_string()))?;

        let is_required = req.is_required.unwrap_or(false);

        let assignment = self
            .employee_form_assignment_dao
            .create_vendor_assignment(
                req.vendor_id,
                req.school_id,
                req.employee_form_template_id,
                assigned_by,
                is_required,
            )
            .await?;

        Ok(assignment)
    }

    pub async fn get_my_form_assignments(
        &self,
        user_id: Uuid,
    ) -> ApiResult<Vec<EmployeeFormAssignmentWithTemplate>> {
        let mut assignments = self
            .employee_form_assignment_dao
            .get_assignments_by_user_id(user_id)
            .await?;
        let s3_base_url = std::env::var("S3_BASE_URL").unwrap_or_default();
        for a in &mut assignments {
            if a.submission_source.as_deref() == Some("manual_upload") {
                if let Some(key) = &a.manual_pdf_storage_key {
                    a.recent_pdf_link = Some(format!("{}/{}", s3_base_url.trim_end_matches('/'), key));
                }
            }
        }
        Ok(assignments)
    }

    pub async fn get_school_members(&self, school_id: Uuid) -> ApiResult<Vec<SchoolMember>> {
        self.employee_dao.get_school_members(school_id).await
    }

    pub async fn update_profile_pic_url(&self, user_id: Uuid, url: &str) -> ApiResult<()> {
        self.auth_dao.update_profile_pic_url(user_id, Some(url)).await
    }
}
