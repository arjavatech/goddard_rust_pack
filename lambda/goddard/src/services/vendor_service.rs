use std::collections::HashSet;
use std::env;
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    dao::school_dao::SchoolDao,
    dao::{
        AdminPermissionDao, AuthDao, EmployeeFormAssignmentDao, EmployeeFormSubmissionDao,
        EmployeeFormTemplateDao, OfferLetterDao, VendorDao,
    },
    error::{ApiResult, AppError},
    models::document_request::{
        CompleteUploadRequest, FileAccessResponse, UploadIntentRequest, UploadIntentResponse,
    },
    models::offer_letter::{AdminReviewRequest, OfferLetter},
    models::vendor::{
        AssignVendorFormRequest, AssignVendorFormToSchoolRequest,
        AssignVendorFormToSchoolResponse, BulkCreateVendorsRequest,
        BulkCreateVendorsResponse, BulkCreatedVendor, BulkVendorFormReminderRequest,
        BulkVendorReminderResponse, CreateVendorFormTemplateRequest, Vendor,
        VendorFormAssignment, VendorFormAssignmentWithTemplate, VendorFormSubmission,
        VendorFormTemplate, VendorInviteRequest, VendorInviteResponse, VendorWithUser,
        VendorManualPdfUploadIntentRequest, VendorManualPdfUploadIntentResponse,
        VendorManualPdfCompleteUploadRequest, ResendVendorInviteResponse, ReviewVendorFormRequest,
        RevokeVendorFormAssignmentRequest, UpdateVendorFormMetadataRequest,
        UpdateVendorFormTemplateRequest, UpdateVendorRequest,
        ListVendorFormsByTemplateQuery, VendorFormAssignmentDetailItem, VendorSchoolMember,
        HardDeleteVendorFormAssignmentRequest, VendorOfferLetterInviteRequest,
        VendorOfferLetterInviteResponse, UpdateVendorOfferLetterRequest,
        VendorOfferLetterManualUploadIntentRequest, VendorOfferLetterManualUploadIntentResponse,
        VendorOfferLetterManualUploadCompleteRequest,
    },
    models::vendor::VendorFormReviewQueueItem,
    models::form_review_queue::FormReviewQueueQuery,
    models::notification::{notification_type, CreateNotification},
    models::school::SchoolFeature,
    services::{supabase_client::UserMetadata, EmailService, NotificationService, SupabaseClient, UploadService},
};

pub struct VendorService {
    vendor_dao: VendorDao,
    employee_form_template_dao: EmployeeFormTemplateDao,
    employee_form_assignment_dao: EmployeeFormAssignmentDao,
    employee_form_submission_dao: EmployeeFormSubmissionDao,
    auth_dao: AuthDao,
    school_dao: SchoolDao,
    supabase_client: SupabaseClient,
    email_service: Arc<EmailService>,
    upload_service: Arc<UploadService>,
    offer_letter_dao: OfferLetterDao,
    notification_service: Arc<NotificationService>,
    admin_permissions: AdminPermissionDao,
}

impl VendorService {
    async fn ensure_enabled(&self, school_id: Uuid) -> ApiResult<()> {
        self.school_dao.ensure_feature_enabled(school_id, SchoolFeature::VendorManagement).await
    }

    pub fn new(
        vendor_dao: VendorDao,
        employee_form_template_dao: EmployeeFormTemplateDao,
        employee_form_assignment_dao: EmployeeFormAssignmentDao,
        employee_form_submission_dao: EmployeeFormSubmissionDao,
        auth_dao: AuthDao,
        school_dao: SchoolDao,
        supabase_client: SupabaseClient,
        email_service: Arc<EmailService>,
        upload_service: Arc<UploadService>,
        offer_letter_dao: OfferLetterDao,
        notification_service: Arc<NotificationService>,
        admin_permissions: AdminPermissionDao,
    ) -> Self {
        Self {
            vendor_dao,
            employee_form_template_dao,
            employee_form_assignment_dao,
            employee_form_submission_dao,
            auth_dao,
            school_dao,
            supabase_client,
            email_service,
            upload_service,
            offer_letter_dao,
            notification_service,
            admin_permissions,
        }
    }

    fn api_base_url() -> String {
        env::var("API_BASE_URL").unwrap_or_else(|_| "https://api.goddard-app.com".to_string())
    }

    fn vendor_dashboard_url() -> String {
        let base = env::var("FRONTEND_URL")
            .unwrap_or_else(|_| "https://goddardschool.org".to_string());
        format!("{}/vendor/dashboard", base)
    }

    // ─── Vendor CRUD ──────────────────────────────────────────────────────────────

    pub async fn invite_vendor(
        &self,
        req: VendorInviteRequest,
    ) -> ApiResult<VendorInviteResponse> {
        self.ensure_enabled(req.school_id).await?;
        if req.email.trim().is_empty() || !req.email.contains('@') {
            return Err(AppError::Validation("Invalid email address".to_string()));
        }

        let school_name = self
            .school_dao
            .get_school_name(&req.school_id)
            .await
            .map_err(|_| AppError::NotFound("School not found".to_string()))?;

        let metadata = UserMetadata::new(
            Some(req.school_id),
            Some(req.first_name.clone()),
            Some(req.last_name.clone()),
            Some("Vendor".to_string()),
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
                if self
                    .vendor_dao
                    .get_vendor_by_email_and_school(&req.email, req.school_id)
                    .await?
                    .is_some()
                {
                    return Err(AppError::Conflict(format!(
                        "Vendor with email {} already exists in this school",
                        req.email
                    )));
                }
                self.auth_dao.get_user_id_by_email(&req.email).await?
            }
            Err(e) => return Err(e),
        };

        let vendor = self
            .vendor_dao
            .create_vendor(
                user_id,
                req.school_id,
                req.phone.as_deref(),
                req.address.as_deref(),
                req.vendor_type.as_deref(),
                req.joined_on,
            )
            .await?;

        let invite_token = self
            .auth_dao
            .create_invite_token(&req.email, "Vendor", req.school_id)
            .await
            .unwrap_or_else(|e| {
                tracing::warn!("Failed to store invite token for {}: {}", req.email, e);
                Uuid::nil()
            });

        let invite_id = invite_token;

        let invite_link = format!(
            "{}/enrollments/activate/{}",
            Self::api_base_url(),
            invite_token
        );
        let email_sent = if invite_token != Uuid::nil() {
            self.email_service
                .send_vendor_invite_email(
                    &req.email,
                    &req.first_name,
                    &req.last_name,
                    &invite_link,
                    &school_name,
                )
                .await
                .map(|_| true)
                .unwrap_or_else(|e| {
                    tracing::warn!("Vendor invite email failed for {}: {}", req.email, e);
                    false
                })
        } else {
            false
        };

        self.auto_assign_default_vendor_forms(req.school_id, vendor.id, user_id).await;

        Ok(VendorInviteResponse {
            vendor_id: vendor.id,
            user_id,
            invite_id,
            email_sent,
            offer_letter_required: None,
            offer_letter_sent: None,
            message: if email_sent {
                "Vendor invited successfully. Invitation email sent.".to_string()
            } else {
                "Vendor record created. Invitation email could not be sent — please resend manually.".to_string()
            },
        })
    }

    pub async fn invite_with_offer_letter(
        &self,
        req: VendorOfferLetterInviteRequest,
    ) -> ApiResult<VendorOfferLetterInviteResponse> {
        if req.email.trim().is_empty() || !req.email.contains('@') {
            return Err(AppError::Validation("Invalid email address".to_string()));
        }

        let school_name = self.school_dao.get_school_name(&req.school_id).await
            .map_err(|_| AppError::NotFound("School not found".to_string()))?;

        let metadata = UserMetadata::new(
            Some(req.school_id),
            Some(req.first_name.clone()),
            Some(req.last_name.clone()),
            Some("Vendor".to_string()),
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
                if self.vendor_dao
                    .get_vendor_by_email_and_school(&req.email, req.school_id)
                    .await?
                    .is_some()
                {
                    return Err(AppError::Conflict(format!(
                        "Vendor with email {} already exists in this school", req.email
                    )));
                }
                self.auth_dao.get_user_id_by_email(&req.email).await?
            }
            Err(e) => return Err(e),
        };

        let vendor = self.vendor_dao
            .create_vendor_pending_offer(
                user_id,
                req.school_id,
                req.phone.as_deref(),
                None,
                req.vendor_type.as_deref(),
                req.joined_on,
            )
            .await?;

        self.auto_assign_default_vendor_forms(req.school_id, vendor.id, user_id).await;

        let invite_token = self.auth_dao
            .create_invite_token(&req.email, "Vendor", req.school_id)
            .await
            .unwrap_or(Uuid::nil());

        let school = self.school_dao.get_school_by_id(&req.school_id).await?
            .ok_or_else(|| AppError::NotFound("School not found".to_string()))?;
        let fillout_form_id = school.offer_letter_fillout_form_id;

        let offer = self.offer_letter_dao.create_for_vendor(
            req.school_id,
            vendor.id,
            &req.first_name,
            &req.last_name,
            &req.email,
            req.phone.as_deref(),
            fillout_form_id.as_deref(),
            req.custom_fields.as_ref(),
        ).await?;
        self.vendor_dao.set_offer_status(vendor.id, req.school_id, "draft").await?;

        let offer_sent = if fillout_form_id.is_some() && invite_token != Uuid::nil() {
            let prefill_url = build_vendor_prefill_url(&offer, invite_token);
            let account_setup_url = format!(
                "{}/enrollments/activate/{}",
                Self::api_base_url(),
                invite_token
            );
            self.offer_letter_dao.set_sent_for_vendor(vendor.id, req.school_id, &prefill_url).await?;
            self.vendor_dao.set_offer_status(vendor.id, req.school_id, "offer_sent").await?;
            let _ = self.email_service.send_offer_letter_email(
                &req.email, &req.first_name, &req.last_name,
                &school_name, "Vendor", &prefill_url, &account_setup_url,
            ).await;
            let body = format!("Your offer letter from {} is ready to review and sign.", school_name);
            self.notification_service.notify_user(user_id, CreateNotification {
                school_id: req.school_id,
                notification_type: notification_type::OFFER_LETTER_SENT.to_string(),
                title: "Your Offer Letter is Ready".to_string(),
                body,
                related_entity_id: Some(offer.id),
                related_entity_type: Some("vendor_offer_letter".to_string()),
                action_url: Some("/vendor/offer-letter".to_string()),
            }).await;
            true
        } else {
            false
        };

        Ok(VendorOfferLetterInviteResponse {
            vendor_id: vendor.id,
            user_id,
            offer_letter_id: offer.id,
            offer_sent,
            message: if offer_sent {
                "Offer letter sent successfully.".to_string()
            } else {
                "Vendor created. Configure a Fillout Form URL to send the offer letter.".to_string()
            },
        })
    }

    pub async fn get_vendor_offer_letter_history(
        &self,
        vendor_id: Uuid,
        school_id: Uuid,
    ) -> ApiResult<Vec<OfferLetter>> {
        self.offer_letter_dao.list_history_by_vendor(vendor_id, school_id).await
    }

    pub async fn get_vendor_offer_letter_manual_pdf_url_for_self(
        &self,
        user_id: Uuid,
        school_id: Uuid,
    ) -> ApiResult<String> {
        let offer = self.offer_letter_dao.get_by_vendor_user_id(user_id, school_id).await?
            .ok_or_else(|| AppError::NotFound("No offer letter found".to_string()))?;
        let key = offer.manually_uploaded_pdf_url
            .ok_or_else(|| AppError::NotFound("No manually uploaded PDF for this offer letter".to_string()))?;
        self.upload_service.create_document_access_url(&key, false, None).await
    }

    pub async fn get_vendor_offer_letter(
        &self,
        vendor_id: Uuid,
        school_id: Uuid,
    ) -> ApiResult<OfferLetter> {
        self.offer_letter_dao
            .get_by_vendor_id(vendor_id, school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("No offer letter found for this vendor".to_string()))
    }

    pub async fn update_vendor_offer_letter(
        &self,
        vendor_id: Uuid,
        school_id: Uuid,
        req: UpdateVendorOfferLetterRequest,
    ) -> ApiResult<OfferLetter> {
        self.offer_letter_dao.update_for_vendor(
            vendor_id,
            school_id,
            req.first_name.as_deref(),
            req.last_name.as_deref(),
            req.phone.as_deref(),
            None,
            req.custom_fields.as_ref(),
        ).await
    }

    pub async fn send_vendor_offer_letter(
        &self,
        vendor_id: Uuid,
        school_id: Uuid,
    ) -> ApiResult<OfferLetter> {
        let offer = self.offer_letter_dao
            .get_by_vendor_id(vendor_id, school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("No offer letter found for this vendor".to_string()))?;
        let prefill_url = build_vendor_prefill_url(&offer, Uuid::nil());
        let updated = self.offer_letter_dao.set_sent_for_vendor(vendor_id, school_id, &prefill_url).await?;
        let _ = self.vendor_dao.set_offer_status(vendor_id, school_id, "offer_sent").await;
        Ok(updated)
    }

    pub async fn resend_vendor_offer_letter(
        &self,
        vendor_id: Uuid,
        school_id: Uuid,
    ) -> ApiResult<OfferLetter> {
        let offer = self.offer_letter_dao
            .get_by_vendor_id(vendor_id, school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("No offer letter found for this vendor".to_string()))?;
        let prefill_url = build_vendor_prefill_url(&offer, Uuid::nil());
        let updated = self.offer_letter_dao.set_reopened_for_vendor(vendor_id, school_id, &prefill_url).await?;
        let _ = self.vendor_dao.set_offer_status(vendor_id, school_id, "offer_sent").await;
        Ok(updated)
    }

    pub async fn review_vendor_offer_letter(
        &self,
        vendor_id: Uuid,
        school_id: Uuid,
        payload: AdminReviewRequest,
        reviewer_id: Uuid,
    ) -> ApiResult<OfferLetter> {
        let offer = self.offer_letter_dao.set_admin_review_for_vendor(
            vendor_id,
            school_id,
            reviewer_id,
            payload.approved,
            payload.rejection_reason.as_deref(),
        ).await?;
        if !payload.approved {
            let _ = self.vendor_dao.set_offer_status(vendor_id, school_id, "offer_rejected").await;
        }
        Ok(offer)
    }

    pub async fn mark_vendor_offer_letter_viewed(
        &self,
        vendor_id: Uuid,
        school_id: Uuid,
    ) -> ApiResult<()> {
        let offer = self.offer_letter_dao
            .get_by_vendor_id(vendor_id, school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("No offer letter found for this vendor".to_string()))?;
        self.offer_letter_dao.set_viewed(offer.id, school_id).await?;
        let _ = self.vendor_dao.set_offer_status(vendor_id, school_id, "viewed").await;
        Ok(())
    }

    pub async fn create_vendor_offer_letter_upload_intent(
        &self,
        vendor_id: Uuid,
        req: VendorOfferLetterManualUploadIntentRequest,
    ) -> ApiResult<VendorOfferLetterManualUploadIntentResponse> {
        if req.content_type != "application/pdf" {
            return Err(AppError::Validation("Only PDF files are allowed".to_string()));
        }
        if req.file_size_bytes > 10 * 1024 * 1024 {
            return Err(AppError::Validation("File size exceeds 10 MB limit".to_string()));
        }
        let storage_key = format!(
            "private/schools/{}/vendor-offer-letters/{}/{}.pdf",
            req.school_id, vendor_id, Uuid::new_v4()
        );
        let upload_url = self.upload_service
            .create_document_upload_url(&storage_key, &req.content_type, req.file_size_bytes)
            .await?;
        Ok(VendorOfferLetterManualUploadIntentResponse {
            storage_key,
            upload_url,
            expires_in_seconds: 300,
        })
    }

    pub async fn complete_vendor_offer_letter_upload(
        &self,
        vendor_id: Uuid,
        req: VendorOfferLetterManualUploadCompleteRequest,
    ) -> ApiResult<OfferLetter> {
        self.upload_service
            .verify_document_object(&req.storage_key, "application/pdf", req.file_size_bytes)
            .await?;
        self.offer_letter_dao.set_manually_uploaded_for_vendor(vendor_id, req.school_id, &req.storage_key).await
    }

    pub async fn get_vendor_offer_letter_manual_pdf_url(
        &self,
        vendor_id: Uuid,
        school_id: Uuid,
    ) -> ApiResult<String> {
        let offer = self.offer_letter_dao
            .get_by_vendor_id(vendor_id, school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("No offer letter found for this vendor".to_string()))?;
        let key = offer.manually_uploaded_pdf_url
            .ok_or_else(|| AppError::NotFound("No manually uploaded PDF for this offer letter".to_string()))?;
        self.upload_service.create_document_access_url(&key, false, None).await
    }

    pub async fn resend_vendor_invite(
        &self,
        vendor_id: Uuid,
        school_id: Uuid,
    ) -> ApiResult<ResendVendorInviteResponse> {
        let vendor = self
            .vendor_dao
            .get_vendor_by_id(vendor_id, school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Vendor not found".to_string()))?;
        if vendor.is_verified == Some(true) {
            return Err(AppError::Conflict(
                "Vendor has already completed password setup".to_string(),
            ));
        }
        let school_name = self
            .school_dao
            .get_school_name(&school_id)
            .await
            .map_err(|_| AppError::NotFound("School not found".to_string()))?;
        let token = self
            .auth_dao
            .create_invite_token(&vendor.email, "Vendor", school_id)
            .await?;
        let link = format!("{}/enrollments/activate/{}", Self::api_base_url(), token);
        let email_sent = match self
            .email_service
            .send_vendor_invite_email(
                &vendor.email,
                &vendor.first_name,
                &vendor.last_name,
                &link,
                &school_name,
            )
            .await
        {
            Ok(_) => true,
            Err(error) => {
                tracing::error!(
                    "Vendor resend invite email failed for {}: {}",
                    vendor.email,
                    error
                );
                false
            }
        };
        Ok(ResendVendorInviteResponse {
            vendor_id,
            email_sent,
            message: if email_sent {
                "Vendor invitation resent".to_string()
            } else {
                "Vendor invitation was created but email delivery failed".to_string()
            },
        })
    }

    pub async fn bulk_create_vendors(
        &self,
        req: BulkCreateVendorsRequest,
    ) -> ApiResult<BulkCreateVendorsResponse> {
        const DEFAULT_VENDOR_PASSWORD: &str = "Keller@2026";

        if req.vendors.is_empty() {
            return Err(AppError::Validation(
                "vendors must contain at least one vendor".to_string(),
            ));
        }

        self.school_dao
            .get_school_name(&req.school_id)
            .await
            .map_err(|_| AppError::NotFound("School not found".to_string()))?;

        let mut submitted_emails = HashSet::new();
        for (index, vendor) in req.vendors.iter().enumerate() {
            let row = index + 1;
            if vendor.first_name.trim().is_empty() {
                return Err(AppError::Validation(format!(
                    "vendors[{}].first_name is required", row
                )));
            }
            if vendor.last_name.trim().is_empty() {
                return Err(AppError::Validation(format!(
                    "vendors[{}].last_name is required", row
                )));
            }
            let email = vendor.email.trim();
            if email.is_empty() || !email.contains('@') || !email.contains('.') {
                return Err(AppError::Validation(format!(
                    "vendors[{}].email is invalid", row
                )));
            }
            let normalized_email = email.to_lowercase();
            if !submitted_emails.insert(normalized_email) {
                return Err(AppError::Conflict(format!(
                    "Duplicate email in request: {}", email
                )));
            }
            if self.auth_dao.user_exists_by_email(email).await? {
                return Err(AppError::Conflict(format!(
                    "User with email {} already exists", email
                )));
            }
        }

        let mut created_user_ids = Vec::new();
        let mut created_vendors = Vec::with_capacity(req.vendors.len());
        for vendor_input in req.vendors {
            let email = vendor_input.email.trim().to_string();
            let metadata = UserMetadata::new(
                Some(req.school_id),
                Some(vendor_input.first_name.trim().to_string()),
                Some(vendor_input.last_name.trim().to_string()),
                Some("Vendor".to_string()),
                vendor_input.phone_number.clone(),
                Some(true),
            );

            let user_id = match self
                .supabase_client
                .create_user_with_password_in_supabase(&email, DEFAULT_VENDOR_PASSWORD, metadata)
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

            let vendor = match self
                .vendor_dao
                .create_vendor(
                    user_id,
                    req.school_id,
                    vendor_input.phone_number.as_deref(),
                    None,
                    None,
                    None,
                )
                .await
            {
                Ok(vendor) => vendor,
                Err(error) => {
                    self.cleanup_bulk_users(&created_user_ids).await;
                    return Err(error);
                }
            };
            self.auto_assign_default_vendor_forms(req.school_id, vendor.id, user_id).await;
            created_vendors.push(BulkCreatedVendor {
                vendor_id: vendor.id,
                user_id,
                email,
            });
        }

        Ok(BulkCreateVendorsResponse {
            school_id: req.school_id,
            created_count: created_vendors.len(),
            vendors: created_vendors,
        })
    }

    async fn auto_assign_default_vendor_forms(&self, school_id: Uuid, vendor_id: Uuid, user_id: Uuid) {
        let templates = match self.employee_form_template_dao.get_school_default_templates(school_id).await {
            Ok(t) => t,
            Err(e) => {
                tracing::warn!(%school_id, %vendor_id, "Failed to fetch default vendor forms: {}", e);
                return;
            }
        };
        let vendor_templates: Vec<_> = templates.iter()
            .filter(|t| t.applicable_roles.as_ref().map_or(false, |r| r.contains(&"vendor".to_string())))
            .collect();
        if vendor_templates.is_empty() {
            return;
        }
        let pairs: Vec<(Uuid, bool)> = vendor_templates.iter().map(|t| (t.id, t.is_required.unwrap_or(false))).collect();
        if let Err(e) = self.employee_form_assignment_dao
            .assign_default_templates_to_vendor(school_id, vendor_id, user_id, &pairs)
            .await
        {
            tracing::warn!(%vendor_id, "Failed to auto-assign default vendor forms: {}", e);
        }
    }

    async fn cleanup_bulk_users(&self, user_ids: &[Uuid]) {
        for user_id in user_ids.iter().rev() {
            if let Err(error) = self.auth_dao.delete_user_by_id(*user_id).await {
                tracing::error!(
                    "Failed to remove public user {} after bulk vendor create failure: {}",
                    user_id, error
                );
            }
            if let Err(error) = self.supabase_client.delete_user_by_id(*user_id).await {
                tracing::error!(
                    "Failed to remove auth user {} after bulk vendor create failure: {}",
                    user_id, error
                );
            }
        }
    }

    pub async fn get_current_vendor(
        &self,
        user_id: Uuid,
        school_id: Uuid,
    ) -> ApiResult<VendorWithUser> {
        self.vendor_dao
            .get_vendor_by_user_id_with_user(user_id, school_id)
            .await?
            .ok_or_else(|| {
                AppError::NotFound("Vendor record not found for current user".to_string())
            })
    }

    pub async fn get_vendors(&self, school_id: Uuid) -> ApiResult<Vec<VendorWithUser>> {
        self.ensure_enabled(school_id).await?;
        self.vendor_dao.get_vendors_by_school(school_id).await
    }

    pub async fn get_vendor_by_id(
        &self,
        vendor_id: Uuid,
        school_id: Uuid,
    ) -> ApiResult<VendorWithUser> {
        self.vendor_dao
            .get_vendor_by_id(vendor_id, school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Vendor not found".to_string()))
    }

    pub async fn update_vendor(
        &self,
        vendor_id: Uuid,
        school_id: Uuid,
        req: UpdateVendorRequest,
    ) -> ApiResult<Vendor> {
        let vendor = self.vendor_dao
            .update_vendor(vendor_id, school_id, &req)
            .await?;
        if req.first_name.is_some() || req.last_name.is_some() {
            let first = req.first_name.as_deref().unwrap_or("");
            let last = req.last_name.as_deref().unwrap_or("");
            let _ = self.auth_dao.update_user_names(vendor.user_id, first, last).await;
        }
        Ok(vendor)
    }

    pub async fn deactivate_vendor(&self, vendor_id: Uuid, school_id: Uuid) -> ApiResult<()> {
        self.ensure_enabled(school_id).await?;
        self.vendor_dao.deactivate_vendor(vendor_id, school_id).await?;
        Ok(())
    }

    pub async fn activate_vendor(&self, vendor_id: Uuid, school_id: Uuid) -> ApiResult<()> {
        self.ensure_enabled(school_id).await?;
        self.vendor_dao.activate_vendor(vendor_id, school_id).await?;
        Ok(())
    }

    // ─── Vendor Form Templates ──────────────────────────────────────────────────

    pub async fn create_form_template(
        &self,
        req: CreateVendorFormTemplateRequest,
    ) -> ApiResult<VendorFormTemplate> {
        let emp_req: crate::models::employee::CreateEmployeeFormTemplateRequest = req.into();
        self.employee_form_template_dao.create_template(&emp_req).await.map(Into::into)
    }

    pub async fn get_form_templates(
        &self,
        school_id: Uuid,
    ) -> ApiResult<Vec<VendorFormTemplate>> {
        let templates = self.employee_form_template_dao.get_templates_by_school(school_id).await?;
        Ok(templates.into_iter()
            .filter(|t| t.applicable_roles.as_ref().map_or(false, |r| r.contains(&"vendor".to_string())))
            .map(Into::into)
            .collect())
    }

    pub async fn update_form_template(
        &self,
        req: UpdateVendorFormTemplateRequest,
    ) -> ApiResult<VendorFormTemplate> {
        let emp_req: crate::models::employee::UpdateEmployeeFormTemplateRequest = req.into();
        self.employee_form_template_dao.update_template(&emp_req).await.map(Into::into)
    }

    pub async fn delete_form_template(&self, form_id: Uuid, school_id: Uuid) -> ApiResult<()> {
        self.ensure_enabled(school_id).await?;
        let pdf_key = self
            .employee_form_template_dao
            .get_template_by_id(form_id, school_id)
            .await?
            .and_then(|template| template.pdf_storage_key);
        self.employee_form_template_dao.delete_template(form_id, school_id).await?;
        if let Some(key) = pdf_key {
            if let Err(error) = self.upload_service.delete_document_object(&key).await {
                tracing::warn!("Unable to remove deleted vendor template PDF: {}", error);
            }
        }
        Ok(())
    }

    pub async fn vendor_template_pdf_upload_intent(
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
            .ok_or_else(|| AppError::NotFound("Vendor form template not found".into()))?;
        let key = format!(
            "private/schools/{}/vendor-form-templates/{}/{}.pdf",
            school_id, id, Uuid::new_v4()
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

    pub async fn complete_vendor_template_pdf_upload(
        &self,
        id: Uuid,
        school_id: Uuid,
        data: &CompleteUploadRequest,
    ) -> ApiResult<VendorFormTemplate> {
        if data.content_type != "application/pdf"
            || !data.storage_key.starts_with(&format!(
                "private/schools/{}/vendor-form-templates/{}/",
                school_id, id
            ))
        {
            return Err(AppError::Validation(
                "Invalid vendor form template PDF upload".into(),
            ));
        }
        self.upload_service
            .verify_document_object(&data.storage_key, &data.content_type, data.file_size_bytes)
            .await?;
        let previous = self
            .employee_form_template_dao
            .get_template_by_id(id, school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Vendor form template not found".into()))?;
        let updated = self
            .employee_form_template_dao
            .set_pdf(id, school_id, &data.storage_key, &data.file_name, &data.content_type, data.file_size_bytes)
            .await?;
        if let Some(old_key) = previous.pdf_storage_key.filter(|key| key != &data.storage_key) {
            if let Err(error) = self.upload_service.delete_document_object(&old_key).await {
                tracing::warn!("Unable to remove replaced vendor template PDF: {}", error);
            }
        }
        Ok(updated.into())
    }

    pub async fn vendor_template_pdf_access_url(
        &self,
        id: Uuid,
        school_id: Uuid,
        download: bool,
    ) -> ApiResult<FileAccessResponse> {
        let template = self
            .employee_form_template_dao
            .get_template_by_id(id, school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Vendor form template not found".into()))?;
        let key = template
            .pdf_storage_key
            .ok_or_else(|| AppError::NotFound("No PDF template is attached".into()))?;
        Ok(FileAccessResponse {
            url: self.upload_service.create_document_access_url(&key, download, None).await?,
            expires_in_seconds: 300,
        })
    }

    pub async fn remove_vendor_template_pdf(&self, id: Uuid, school_id: Uuid) -> ApiResult<()> {
        self.ensure_enabled(school_id).await?;
        if let Some(key) = self.employee_form_template_dao.clear_pdf(id, school_id).await? {
            self.upload_service.delete_document_object(&key).await?;
        }
        Ok(())
    }

    // ─── Vendor Form Assignments ────────────────────────────────────────────────

    pub async fn assign_form(
        &self,
        req: AssignVendorFormRequest,
        assigned_by: Uuid,
    ) -> ApiResult<VendorFormAssignment> {
        let vendor = self
            .vendor_dao
            .get_vendor_by_id(req.vendor_id, req.school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Vendor not found".to_string()))?;

        let template = self
            .employee_form_template_dao
            .get_template_by_id(req.vendor_form_template_id, req.school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Vendor form template not found".to_string()))?;

        let is_required = req.is_required.unwrap_or(false);

        let assignment = self
            .employee_form_assignment_dao
            .create_vendor_assignment(
                req.vendor_id,
                req.school_id,
                req.vendor_form_template_id,
                assigned_by,
                is_required,
            )
            .await?;

        let due_date_str = template.due_date.map(|d| d.format("%B %d, %Y").to_string()).unwrap_or_default();
        let vendor_name = format!("{} {}", vendor.first_name, vendor.last_name);
        let email_svc = self.email_service.clone();
        let email = vendor.email.clone();
        let form_name = template.form_name.clone();
        let dashboard_url = Self::vendor_dashboard_url();

        tokio::spawn(async move {
            if let Err(e) = email_svc
                .send_employee_form_assigned_email(&email, &vendor_name, &form_name, &due_date_str, &dashboard_url)
                .await
            {
                tracing::warn!("Vendor form assigned email failed: {}", e);
            }
        });

        Ok(assignment.into())
    }

    pub async fn assign_form_to_all_vendors(
        &self,
        req: AssignVendorFormToSchoolRequest,
        assigned_by: Uuid,
    ) -> ApiResult<AssignVendorFormToSchoolResponse> {
        let template = self
            .employee_form_template_dao
            .get_template_by_id(req.vendor_form_template_id, req.school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Vendor form template not found".to_string()))?;

        if template.status.as_deref() == Some("inactive") || template.is_active == Some(false) {
            return Err(AppError::Validation(
                "Cannot assign an inactive vendor form template".to_string(),
            ));
        }

        let (total_active_staff, already_assigned, newly_assigned) = self
            .employee_form_assignment_dao
            .assign_template_to_school_vendors(
                req.school_id,
                req.vendor_form_template_id,
                assigned_by,
                req.is_required.unwrap_or(false),
            )
            .await?;

        Ok(AssignVendorFormToSchoolResponse {
            school_id: req.school_id,
            vendor_form_template_id: req.vendor_form_template_id,
            total_active_staff,
            already_assigned,
            newly_assigned,
        })
    }

    pub async fn get_assignments_by_vendor(
        &self,
        vendor_id: Uuid,
    ) -> ApiResult<Vec<VendorFormAssignmentWithTemplate>> {
        let assignments = self.employee_form_assignment_dao.get_assignments_by_vendor_id(vendor_id).await?;
        let s3_base_url = std::env::var("S3_BASE_URL").unwrap_or_default();
        let mut result: Vec<VendorFormAssignmentWithTemplate> = assignments.into_iter().map(Into::into).collect();
        for a in &mut result {
            if a.submission_source.as_deref() == Some("manual_upload") {
                if let Some(key) = &a.manual_pdf_storage_key {
                    a.recent_pdf_link = Some(format!("{}/{}", s3_base_url.trim_end_matches('/'), key));
                }
            }
        }
        Ok(result)
    }

    pub async fn get_assignments_by_school(
        &self,
        school_id: Uuid,
    ) -> ApiResult<Vec<VendorFormAssignmentWithTemplate>> {
        self.ensure_enabled(school_id).await?;
        let all = self.employee_form_assignment_dao.get_assignments_by_school(school_id).await?;
        let s3_base_url = std::env::var("S3_BASE_URL").unwrap_or_default();
        let mut result: Vec<VendorFormAssignmentWithTemplate> = all.into_iter()
            .filter(|a| a.vendor_id.is_some())
            .map(Into::into)
            .collect();
        for a in &mut result {
            if a.submission_source.as_deref() == Some("manual_upload") {
                if let Some(key) = &a.manual_pdf_storage_key {
                    a.recent_pdf_link = Some(format!("{}/{}", s3_base_url.trim_end_matches('/'), key));
                }
            }
        }
        Ok(result)
    }

    pub async fn get_review_queue(
        &self,
        query: &FormReviewQueueQuery,
    ) -> ApiResult<Vec<VendorFormReviewQueueItem>> {
        let mut items = self.employee_form_assignment_dao.get_vendor_review_queue(query.school_id).await?;
        if let Some(form_template_id) = query.form_template_id {
            items.retain(|item| item.form_template_id == form_template_id);
        }
        if let Some(search) = query.search.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
            let needle = search.to_lowercase();
            items.retain(|item| {
                format!("{} {} {}", item.vendor_first_name, item.vendor_last_name, item.vendor_email)
                    .to_lowercase()
                    .contains(&needle)
            });
        }
        let ascending = query.sort_direction.as_deref()
            .map(|v| v.eq_ignore_ascii_case("asc"))
            .unwrap_or(false);
        if query.sort_by.as_deref().map(|v| v.eq_ignore_ascii_case("name")).unwrap_or(false) {
            items.sort_by_key(|item| {
                format!("{} {}", item.vendor_first_name.to_lowercase(), item.vendor_last_name.to_lowercase())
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
        req: ReviewVendorFormRequest,
        reviewer_id: Uuid,
    ) -> ApiResult<VendorFormAssignment> {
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

        let notes = req.notes.unwrap_or_default();
        let status = req.status.clone();
        let vendor = if let Some(v_id) = assignment.vendor_id {
            self.vendor_dao.get_vendor_by_id(v_id, req.school_id).await
        } else {
            Ok(None)
        };
        let template = self
            .employee_form_template_dao
            .get_template_by_id(assignment.employee_form_template_id, req.school_id)
            .await;

        if let (Ok(Some(v)), Ok(Some(tpl))) = (vendor, template) {
            let email_svc = self.email_service.clone();
            let email = v.email;
            let name = format!("{} {}", v.first_name, v.last_name);
            let form_name = tpl.form_name;
            tokio::spawn(async move {
                let result = if status == "approved" {
                    email_svc.send_employee_form_approved_email(&email, &name, &form_name, &notes).await
                } else {
                    email_svc.send_employee_form_rejected_email(&email, &name, &form_name, &notes).await
                };
                if let Err(e) = result {
                    tracing::warn!("Vendor form review email failed: {}", e);
                }
            });
        }

        Ok(assignment.into())
    }

    pub async fn bulk_review_vendor_form_assignments(
        &self,
        request: crate::models::vendor::BulkReviewVendorFormAssignmentRequest,
        auth_user_id: Uuid,
    ) -> ApiResult<crate::models::student_form_assignment_review::BulkActionResponse> {
        if request.assignment_ids.is_empty() {
            return Err(AppError::Validation("At least one assignment is required".to_string()));
        }
        if request.status != "approved" && request.status != "rejected" {
            return Err(AppError::Validation("Review status must be 'approved' or 'rejected'".to_string()));
        }
        let emp_req: crate::models::employee::BulkReviewEmployeeFormAssignmentRequest = request.into();
        let count = self.employee_form_assignment_dao
            .bulk_review_employee_form_assignments(&emp_req, auth_user_id)
            .await?;
        Ok(crate::models::student_form_assignment_review::BulkActionResponse { updated_count: count as i64 })
    }

    pub async fn get_assignment_details(&self, assignment_id: Uuid) -> ApiResult<(Uuid, Option<Uuid>, Uuid)> {
        self.employee_form_assignment_dao
            .get_assignment_details(assignment_id)
            .await?
            .map(|(school_id, _employee_id, vendor_id, template_id)| (school_id, vendor_id, template_id))
            .ok_or_else(|| AppError::NotFound("Vendor form assignment not found".into()))
    }

    pub async fn revoke_assignment(&self, req: RevokeVendorFormAssignmentRequest) -> ApiResult<VendorFormAssignment> {
        if req.notes.trim().is_empty() {
            return Err(AppError::Validation("Revocation reason is required".into()));
        }
        let emp_req: crate::models::employee::RevokeEmployeeFormAssignmentRequest = req.into();
        self.employee_form_assignment_dao.revoke_assignment(&emp_req).await.map(Into::into)
    }

    pub async fn update_form_metadata(&self, id: Uuid, school_id: Uuid, req: UpdateVendorFormMetadataRequest) -> ApiResult<VendorFormAssignment> {
        let emp_req: crate::models::employee::UpdateEmployeeFormMetadataRequest = req.into();
        self.employee_form_assignment_dao.update_approved_metadata(id, school_id, &emp_req).await.map(Into::into)
    }

    pub async fn delete_assignment(&self, assignment_id: Uuid, school_id: Uuid) -> ApiResult<()> {
        self.ensure_enabled(school_id).await?;
        self.employee_form_assignment_dao.delete_assignment(assignment_id, school_id).await
    }

    pub async fn bulk_delete_vendor_form_assignments(
        &self,
        request: crate::models::vendor::BulkDeleteVendorFormAssignmentRequest,
    ) -> ApiResult<crate::models::student_form_assignment_review::BulkActionResponse> {
        self.ensure_enabled(request.school_id).await?;
        let emp_req: crate::models::employee::BulkDeleteEmployeeFormAssignmentRequest = request.into();
        let n = self.employee_form_assignment_dao.bulk_delete(&emp_req).await?;
        Ok(crate::models::student_form_assignment_review::BulkActionResponse { updated_count: n as i64 })
    }

    pub async fn hard_delete_form_assignment(&self, assignment_id: Uuid, req: HardDeleteVendorFormAssignmentRequest, auth: &crate::middleware::auth::AuthContext) -> ApiResult<()> {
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
    ) -> ApiResult<VendorFormSubmission> {
        let (school_id, _employee_id, vendor_id, template_id) = self
            .employee_form_assignment_dao
            .get_assignment_details(assignment_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Vendor form assignment not found".to_string()))?;

        let submission = self
            .employee_form_submission_dao
            .upsert_submission(
                school_id,
                None,
                vendor_id,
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

        Ok(submission.into())
    }

    pub async fn get_submission_by_assignment(
        &self,
        assignment_id: Uuid,
    ) -> ApiResult<Option<VendorFormSubmission>> {
        self.employee_form_submission_dao.get_submission_by_assignment(assignment_id).await
            .map(|opt| opt.map(Into::into))
    }

    pub async fn get_submissions_by_vendor(
        &self,
        vendor_id: Uuid,
    ) -> ApiResult<Vec<VendorFormSubmission>> {
        self.employee_form_submission_dao.get_submissions_by_vendor_id(vendor_id).await
            .map(|v| v.into_iter().map(Into::into).collect())
    }

    // ─── Bulk Reminders ─────────────────────────────────────────────────────────

    pub async fn send_bulk_reminders(
        &self,
        req: BulkVendorFormReminderRequest,
    ) -> ApiResult<BulkVendorReminderResponse> {
        let dashboard_url = Self::vendor_dashboard_url();
        let mut total_sent: i32 = 0;
        let mut total_failed: i32 = 0;
        let mut failed_emails: Vec<String> = Vec::new();

        for reminder in &req.reminders {
            let result = self
                .email_service
                .send_employee_form_reminder_email(
                    &reminder.vendor_email,
                    &reminder.vendor_name,
                    &reminder.form_name,
                    &reminder.due_date,
                    &dashboard_url,
                )
                .await;
            match result {
                Ok(_) => total_sent += 1,
                Err(e) => {
                    tracing::warn!("Vendor reminder email failed for {}: {}", reminder.vendor_email, e);
                    total_failed += 1;
                    failed_emails.push(reminder.vendor_email.clone());
                }
            }
        }

        Ok(BulkVendorReminderResponse {
            total_sent,
            total_failed,
            failed_emails,
            message: format!("Sent {} reminder(s), {} failed.", total_sent, total_failed),
        })
    }

    pub async fn create_vendor_manual_pdf_upload_intent(
        &self,
        req: VendorManualPdfUploadIntentRequest,
    ) -> Result<VendorManualPdfUploadIntentResponse, AppError> {
        if req.content_type != "application/pdf" {
            return Err(AppError::Validation("Only PDF files are allowed".to_string()));
        }
        if req.file_size_bytes > 10 * 1024 * 1024 {
            return Err(AppError::Validation("File size exceeds 10 MB limit".to_string()));
        }
        let storage_key = format!(
            "private/schools/{}/vendor-form-assignments/{}/manual/{}.pdf",
            req.school_id, req.assignment_id, Uuid::new_v4()
        );
        let upload_url = self.upload_service
            .create_document_upload_url(&storage_key, &req.content_type, req.file_size_bytes)
            .await?;
        Ok(VendorManualPdfUploadIntentResponse {
            storage_key,
            upload_url,
            expires_in_seconds: 300,
        })
    }

    pub async fn complete_vendor_manual_pdf_upload(
        &self,
        assignment_id: Uuid,
        school_id: Uuid,
        req: VendorManualPdfCompleteUploadRequest,
        uploader_id: Uuid,
        approved_form_name: Option<String>,
    ) -> Result<VendorFormAssignment, AppError> {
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
        Ok(assignment.into())
    }

    pub async fn get_vendor_manual_pdf_access_url(
        &self,
        assignment_id: Uuid,
        school_id: Uuid,
    ) -> Result<String, AppError> {
        let storage_key = self.employee_form_assignment_dao
            .get_manual_pdf_storage_key(assignment_id, school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Manual PDF not found".to_string()))?;
        let url = self.upload_service.create_document_access_url(&storage_key, false, None).await?;
        Ok(url)
    }

    pub async fn remove_vendor_manual_pdf(
        &self,
        assignment_id: Uuid,
        school_id: Uuid,
    ) -> Result<VendorFormAssignment, AppError> {
        if let Ok(Some(storage_key)) = self.employee_form_assignment_dao.get_manual_pdf_storage_key(assignment_id, school_id).await {
            let _ = self.upload_service.delete_document_object(&storage_key).await;
        }
        let assignment = self.employee_form_assignment_dao.remove_manual_pdf(assignment_id, school_id).await?;
        Ok(assignment.into())
    }

    pub async fn upload_vendor_manual_pdf(
        &self,
        assignment_id: Uuid,
        school_id: Uuid,
        file_bytes: Vec<u8>,
        file_name: String,
        uploaded_by: String,
        uploader_id: Uuid,
        approved_form_name: Option<String>,
    ) -> Result<VendorFormAssignment, AppError> {
        if file_bytes.len() > 10 * 1024 * 1024 {
            return Err(AppError::Validation("File size exceeds 10 MB limit".to_string()));
        }
        let storage_key = format!(
            "private/schools/{}/vendor-form-assignments/{}/manual/{}.pdf",
            school_id, assignment_id, Uuid::new_v4()
        );
        self.upload_service.upload_document(&storage_key, file_bytes.clone(), "application/pdf").await?;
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
        Ok(assignment.into())
    }

    pub async fn list_form_assignments_by_template(&self, q: &ListVendorFormsByTemplateQuery) -> ApiResult<Vec<VendorFormAssignmentDetailItem>> {
        let emp_q: crate::models::employee::ListEmployeeFormsByTemplateQuery = q.clone().into();
        self.employee_form_assignment_dao.list_by_template(&emp_q).await
            .map(|v| v.into_iter().map(Into::into).collect())
    }

    pub async fn get_my_form_assignments(
        &self,
        user_id: Uuid,
    ) -> ApiResult<Vec<VendorFormAssignmentWithTemplate>> {
        let assignments = self.employee_form_assignment_dao.get_assignments_by_user_id(user_id).await?;
        let s3_base_url = std::env::var("S3_BASE_URL").unwrap_or_default();
        let mut result: Vec<VendorFormAssignmentWithTemplate> = assignments.into_iter()
            .filter(|a| a.vendor_id.is_some())
            .map(Into::into)
            .collect();
        for a in &mut result {
            if a.submission_source.as_deref() == Some("manual_upload") {
                if let Some(key) = &a.manual_pdf_storage_key {
                    a.recent_pdf_link = Some(format!("{}/{}", s3_base_url.trim_end_matches('/'), key));
                }
            }
        }
        Ok(result)
    }

    pub async fn get_school_members(&self, school_id: Uuid) -> ApiResult<Vec<VendorSchoolMember>> {
        self.vendor_dao.get_school_vendor_members(school_id).await
    }
}

fn build_vendor_prefill_url(offer: &OfferLetter, _invite_token: Uuid) -> String {
    let form_id = match &offer.fillout_form_id {
        Some(id) => id.clone(),
        None => return String::new(),
    };

    let mut params = vec![
        ("offer_letter_id".to_string(), offer.id.to_string()),
        ("firstName".to_string(), offer.first_name.clone()),
        ("lastName".to_string(), offer.last_name.clone()),
        ("email".to_string(), offer.email.clone()),
    ];

    if let Some(ref phone) = offer.phone {
        params.push(("phone".to_string(), phone.clone()));
    }

    if let Some(serde_json::Value::Object(fields)) = &offer.custom_fields {
        for (k, v) in fields {
            let s = v.as_str().map(|s| s.to_string()).unwrap_or_else(|| v.to_string());
            params.push((k.clone(), s));
        }
    }

    let query = params
        .iter()
        .map(|(k, v)| format!("{}={}", k, urlencoding(v)))
        .collect::<Vec<_>>()
        .join("&");

    let sep = if form_id.contains('?') { '&' } else { '?' };
    format!("{}{}{}", form_id, sep, query)
}

fn urlencoding(s: &str) -> String {
    s.chars().flat_map(|c| {
        if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' || c == '~' {
            vec![c]
        } else {
            format!("%{:02X}", c as u32).chars().collect()
        }
    }).collect()
}
