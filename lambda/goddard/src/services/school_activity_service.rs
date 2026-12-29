use std::sync::Arc;
use uuid::Uuid;

use crate::dao::school_activity_dao::SchoolActivityDao;
use crate::error::{ApiResult, AppError};
use crate::middleware::auth::AuthContext;
use crate::models::schema::UserRole;
use crate::models::school_activity::{
    ActivityQuery, CalendarTaskQuery, CreateActivityRequest, CreateCalendarTaskRequest,
    CreateTagRequest, SchoolActivity, SchoolActivityTag, SchoolCalendarTask,
    UpdateActivityRequest, UpdateCalendarTaskRequest, UpdateTagRequest,
};

#[derive(Clone)]
pub struct SchoolActivityService {
    dao: Arc<SchoolActivityDao>,
}

impl SchoolActivityService {
    pub fn new(dao: SchoolActivityDao) -> Self {
        Self { dao: Arc::new(dao) }
    }

    fn is_admin_or_superadmin(auth: &AuthContext) -> bool {
        matches!(auth.role, UserRole::Admin | UserRole::SuperAdmin)
    }

    fn require_admin(auth: &AuthContext) -> ApiResult<()> {
        if Self::is_admin_or_superadmin(auth) {
            Ok(())
        } else {
            Err(AppError::Authorization("Only admins can manage activities".into()))
        }
    }

    // ── Tags ─────────────────────────────────────────────────────────────────

    pub async fn list_tags(&self, school_id: Uuid) -> ApiResult<Vec<SchoolActivityTag>> {
        self.dao.list_tags(school_id).await
    }

    pub async fn create_tag(
        &self,
        auth: &AuthContext,
        req: CreateTagRequest,
    ) -> ApiResult<SchoolActivityTag> {
        Self::require_admin(auth)?;
        if req.name.trim().is_empty() {
            return Err(AppError::Validation("Tag name cannot be empty".into()));
        }
        self.dao.create_tag(&req, auth.user_id).await
    }

    pub async fn update_tag(
        &self,
        auth: &AuthContext,
        tag_id: Uuid,
        req: UpdateTagRequest,
    ) -> ApiResult<SchoolActivityTag> {
        Self::require_admin(auth)?;
        self.dao.update_tag(tag_id, auth.school_id, &req).await
    }

    pub async fn delete_tag(&self, auth: &AuthContext, tag_id: Uuid) -> ApiResult<()> {
        Self::require_admin(auth)?;
        self.dao.delete_tag(tag_id, auth.school_id).await?;
        Ok(())
    }

    // ── Activities ───────────────────────────────────────────────────────────

    pub async fn list_activities(&self, query: ActivityQuery) -> ApiResult<Vec<SchoolActivity>> {
        self.dao
            .list_activities(query.school_id, query.start_date, query.end_date)
            .await
    }

    pub async fn create_activity(
        &self,
        auth: &AuthContext,
        req: CreateActivityRequest,
    ) -> ApiResult<SchoolActivity> {
        Self::require_admin(auth)?;
        if req.title.trim().is_empty() {
            return Err(AppError::Validation("Activity title cannot be empty".into()));
        }
        self.dao.create_activity(&req, auth.user_id).await
    }

    pub async fn update_activity(
        &self,
        auth: &AuthContext,
        id: Uuid,
        req: UpdateActivityRequest,
    ) -> ApiResult<SchoolActivity> {
        Self::require_admin(auth)?;
        self.dao.update_activity(id, auth.school_id, &req).await
    }

    pub async fn delete_activity(&self, auth: &AuthContext, id: Uuid) -> ApiResult<()> {
        Self::require_admin(auth)?;
        self.dao.delete_activity(id, auth.school_id).await?;
        Ok(())
    }

    // ── Calendar tasks ───────────────────────────────────────────────────────

    pub async fn list_calendar_tasks(
        &self,
        query: CalendarTaskQuery,
    ) -> ApiResult<Vec<SchoolCalendarTask>> {
        self.dao
            .list_calendar_tasks(query.school_id, query.start_date, query.end_date)
            .await
    }

    pub async fn create_calendar_task(
        &self,
        auth: &AuthContext,
        req: CreateCalendarTaskRequest,
    ) -> ApiResult<SchoolCalendarTask> {
        Self::require_admin(auth)?;
        if req.title.trim().is_empty() {
            return Err(AppError::Validation("Task title cannot be empty".into()));
        }
        self.dao.create_calendar_task(&req, auth.user_id).await
    }

    pub async fn update_calendar_task(
        &self,
        auth: &AuthContext,
        id: Uuid,
        req: UpdateCalendarTaskRequest,
    ) -> ApiResult<SchoolCalendarTask> {
        Self::require_admin(auth)?;
        self.dao.update_calendar_task(id, auth.school_id, &req).await
    }

    pub async fn delete_calendar_task(&self, auth: &AuthContext, id: Uuid) -> ApiResult<()> {
        Self::require_admin(auth)?;
        self.dao.delete_calendar_task(id, auth.school_id).await?;
        Ok(())
    }
}
