use std::sync::Arc;
use uuid::Uuid;

use crate::dao::external_link_dao::ExternalLinkDao;
use crate::error::{ApiResult, AppError};
use crate::middleware::auth::AuthContext;
use crate::models::schema::UserRole;
use crate::models::external_link::{
    CreateCategoryRequest, CreateLinkRequest, ExternalLink, ExternalLinkCategory, ReorderItem,
};

#[derive(Clone)]
pub struct ExternalLinkService {
    dao: Arc<ExternalLinkDao>,
}

impl ExternalLinkService {
    pub fn new(dao: ExternalLinkDao) -> Self {
        Self { dao: Arc::new(dao) }
    }

    fn require_admin(auth: &AuthContext) -> ApiResult<()> {
        match auth.role {
            UserRole::Admin | UserRole::SuperAdmin | UserRole::Teacher => Ok(()),
            _ => Err(AppError::Authorization("Not authorized to manage external links".into())),
        }
    }

    // ── Categories ────────────────────────────────────────────────────────────

    pub async fn list_categories(
        &self,
        school_id: Uuid,
    ) -> ApiResult<Vec<ExternalLinkCategory>> {
        self.dao.list_categories(school_id).await
    }

    pub async fn create_category(
        &self,
        auth: &AuthContext,
        req: CreateCategoryRequest,
    ) -> ApiResult<ExternalLinkCategory> {
        Self::require_admin(auth)?;
        if req.name.trim().is_empty() {
            return Err(AppError::Validation("Category name cannot be empty".into()));
        }
        self.dao.create_category(&req, auth.user_id).await
    }

    pub async fn delete_category(&self, auth: &AuthContext, id: Uuid) -> ApiResult<()> {
        Self::require_admin(auth)?;
        self.dao.delete_category(id, auth.school_id).await?;
        Ok(())
    }

    pub async fn reorder_categories(
        &self,
        auth: &AuthContext,
        school_id: Uuid,
        items: Vec<ReorderItem>,
    ) -> ApiResult<()> {
        Self::require_admin(auth)?;
        self.dao.reorder_categories(school_id, items).await
    }

    // ── Links ─────────────────────────────────────────────────────────────────

    pub async fn list_links(
        &self,
        school_id: Uuid,
        category_id: Option<Uuid>,
    ) -> ApiResult<Vec<ExternalLink>> {
        self.dao.list_links(school_id, category_id).await
    }

    pub async fn create_link(
        &self,
        auth: &AuthContext,
        req: CreateLinkRequest,
    ) -> ApiResult<ExternalLink> {
        Self::require_admin(auth)?;
        if req.title.trim().is_empty() {
            return Err(AppError::Validation("Link title cannot be empty".into()));
        }
        if !req.url.starts_with("http://") && !req.url.starts_with("https://") {
            return Err(AppError::Validation("URL must start with http:// or https://".into()));
        }
        self.dao.create_link(&req, auth.user_id).await
    }

    pub async fn delete_link(&self, auth: &AuthContext, id: Uuid) -> ApiResult<()> {
        Self::require_admin(auth)?;
        self.dao.delete_link(id, auth.school_id).await?;
        Ok(())
    }

    pub async fn reorder_links(
        &self,
        auth: &AuthContext,
        school_id: Uuid,
        items: Vec<ReorderItem>,
    ) -> ApiResult<()> {
        Self::require_admin(auth)?;
        self.dao.reorder_links(school_id, items).await
    }
}
