use uuid::Uuid;
use serde::{Deserialize, Serialize};
use crate::dao::auth_dao::AuthDao;
use crate::dao::superadmin_dao::SuperAdminDao;
use crate::dao::school_dao::SchoolDao;
use crate::error::{AppError, ApiResult};
use crate::middleware::auth::AuthContext;
use crate::services::supabase_client::{SupabaseClient, UserMetadata};
use crate::utils::ValidationUtils;

// ── Request / Response types ─────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct InviteSuperAdminRequest {
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub phone_number: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSuperAdminRequest {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub phone_number: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ResendSuperAdminInviteRequest {
    pub user_id: String,
}

#[derive(Debug, Serialize)]
pub struct SuperAdminResponse {
    pub id: String,
    pub school_id: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub role: String,
    pub is_verified: bool,
    pub phone_number: Option<String>,
    pub profile_pic_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SuperAdminInfo {
    pub id: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone_number: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SuperAdminsListResponse {
    pub success: bool,
    pub count: usize,
    pub data: Vec<SuperAdminResponse>,
    pub super_admin: Option<SuperAdminInfo>,
}

#[derive(Debug, Serialize)]
pub struct InviteSuperAdminResponse {
    pub success: bool,
    pub message: String,
    pub email: String,
    pub user_id: String,
    pub email_status: String,
}

#[derive(Debug, Serialize)]
pub struct ResendSuperAdminInviteResponse {
    pub user_id: String,
    pub email: String,
    pub email_sent: bool,
    pub message: String,
}

// ── Service ──────────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct SuperAdminService {
    superadmin_dao: SuperAdminDao,
    auth_dao: AuthDao,
    school_dao: SchoolDao,
    supabase_client: SupabaseClient,
}

impl SuperAdminService {
    pub fn new(
        superadmin_dao: SuperAdminDao,
        auth_dao: AuthDao,
        school_dao: SchoolDao,
        supabase_client: SupabaseClient,
    ) -> Self {
        Self { superadmin_dao, auth_dao, school_dao, supabase_client }
    }

    pub async fn invite_superadmin(
        &self,
        request: InviteSuperAdminRequest,
        auth: &AuthContext,
    ) -> ApiResult<InviteSuperAdminResponse> {
        ValidationUtils::validate_email(&request.email)?;

        let school_id = auth.school_id;

        // Block if email already belongs to a parent in this school
        if self.auth_dao.email_exists_as_parent(&request.email, school_id).await? {
            return Err(AppError::Conflict(
                "This email is already registered as a parent. Cannot invite as a Super Admin.".to_string()
            ));
        }

        // Block if email already exists as any user
        if self.auth_dao.user_exists_by_email(&request.email).await? {
            return Err(AppError::Conflict("A user with this email already exists.".to_string()));
        }

        let school_name = self.school_dao.get_school_name(&school_id).await
            .unwrap_or_else(|_| "Goddard School".to_string());

        let metadata = UserMetadata::new(
            Some(school_id),
            Some(request.first_name.clone()),
            Some(request.last_name.clone()),
            Some("SuperAdmin".to_string()),
            request.phone_number.clone(),
            Some(true), // is_verified = true
        )
        .with_school_name(school_name.clone());

        let user_id = self.supabase_client
            .create_user_only_in_supabase(&request.email, metadata)
            .await?;

        let invite_token = self.auth_dao
            .create_invite_token(&request.email, "SuperAdmin", school_id)
            .await
            .map_err(|e| AppError::Database(format!("Failed to create invite token: {}", e)))?;

        let email_sent = if invite_token != Uuid::nil() {
            self.supabase_client
                .send_admin_invite_email(
                    &request.email,
                    invite_token,
                    &request.first_name,
                    &request.last_name,
                    &school_name,
                    "SuperAdmin",
                )
                .await
                .unwrap_or(false)
        } else {
            false
        };

        let email_status = if email_sent { "delivered".to_string() } else { "unknown".to_string() };

        Ok(InviteSuperAdminResponse {
            success: true,
            message: format!("Super Admin invitation sent. Please check email for confirmation link (valid 7 days)."),
            email: request.email,
            user_id,
            email_status,
        })
    }

    pub async fn list_superadmins(&self, auth: &AuthContext) -> ApiResult<SuperAdminsListResponse> {
        let superadmins = self.superadmin_dao.get_superadmins_by_school(auth.school_id).await?;

        let super_admin = self.auth_dao
            .get_superadmin_with_login_status_by_school(&auth.school_id)
            .await
            .unwrap_or(None)
            .map(|sa| SuperAdminInfo {
                id: sa.id.to_string(),
                first_name: sa.first_name,
                last_name: sa.last_name,
                email: sa.email,
                phone_number: sa.phone_number,
            });

        let data: Vec<SuperAdminResponse> = superadmins.into_iter().map(|u| SuperAdminResponse {
            id: u.id.to_string(),
            school_id: u.school_id.to_string(),
            first_name: u.first_name,
            last_name: u.last_name,
            email: u.email,
            role: u.role,
            is_verified: u.is_verified,
            phone_number: u.phone_number,
            profile_pic_url: u.profile_pic_url,
        }).collect();

        let count = data.len();
        Ok(SuperAdminsListResponse { success: true, count, data, super_admin })
    }

    pub async fn update_superadmin(
        &self,
        id: Uuid,
        request: UpdateSuperAdminRequest,
        auth: &AuthContext,
    ) -> ApiResult<SuperAdminResponse> {
        let updated = self.superadmin_dao.update_superadmin(
            id,
            auth.school_id,
            request.first_name,
            request.last_name,
            request.phone_number,
        ).await?;

        Ok(SuperAdminResponse {
            id: updated.id.to_string(),
            school_id: updated.school_id.to_string(),
            first_name: updated.first_name,
            last_name: updated.last_name,
            email: updated.email,
            role: updated.role,
            is_verified: updated.is_verified,
            phone_number: updated.phone_number,
            profile_pic_url: updated.profile_pic_url,
        })
    }

    pub async fn delete_superadmin(&self, id: Uuid, auth: &AuthContext) -> ApiResult<()> {
        // Prevent self-deletion
        if id == auth.user_id {
            return Err(AppError::Validation("Cannot deactivate your own Super Admin account.".to_string()));
        }
        // Prevent removing the last SuperAdmin for a school
        let count = self.superadmin_dao.count_superadmins_for_school(auth.school_id).await?;
        if count <= 1 {
            return Err(AppError::Validation("Cannot remove the last Super Admin from a school.".to_string()));
        }
        self.superadmin_dao.soft_delete_superadmin(id, auth.school_id).await
    }

    pub async fn resend_invite(
        &self,
        request: ResendSuperAdminInviteRequest,
        auth: &AuthContext,
    ) -> ApiResult<ResendSuperAdminInviteResponse> {
        ValidationUtils::validate_uuid(&request.user_id)?;
        let user_uuid = Uuid::parse_str(&request.user_id)
            .map_err(|_| AppError::Validation("Invalid user_id format".to_string()))?;

        let superadmin = self.superadmin_dao
            .get_superadmin_by_id(user_uuid, auth.school_id)
            .await?
            .ok_or_else(|| AppError::NotFound("SuperAdmin not found".to_string()))?;

        let school_name = self.school_dao.get_school_name(&auth.school_id).await
            .unwrap_or_else(|_| "Goddard School".to_string());

        let invite_token = self.auth_dao
            .create_invite_token(&superadmin.email, "SuperAdmin", auth.school_id)
            .await
            .map_err(|e| AppError::Database(format!("Failed to create invite token: {}", e)))?;

        let email_sent = if invite_token != Uuid::nil() {
            self.supabase_client
                .send_admin_invite_email(
                    &superadmin.email,
                    invite_token,
                    &superadmin.first_name,
                    &superadmin.last_name,
                    &school_name,
                    "SuperAdmin",
                )
                .await
                .unwrap_or(false)
        } else {
            false
        };

        Ok(ResendSuperAdminInviteResponse {
            user_id: superadmin.id.to_string(),
            email: superadmin.email,
            email_sent,
            message: "Super Admin invitation email resent successfully.".to_string(),
        })
    }

    pub async fn update_profile_pic_url(&self, user_id: Uuid, url: &str) -> ApiResult<()> {
        self.auth_dao.update_profile_pic_url(user_id, Some(url)).await
    }
}
