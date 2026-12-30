use std::sync::Arc;
use uuid::Uuid;

use crate::dao::auth_dao::AuthDao;
use crate::dao::task_dao::TaskDao;
use crate::dao::school_dao::SchoolDao;
use crate::error::{ApiResult, AppError};
use crate::middleware::auth::AuthContext;
use crate::models::notification::{CreateNotification, notification_type};
use crate::models::schema::UserRole;
use crate::models::school::SchoolFeature;
use crate::models::task::*;
use crate::services::email_service::EmailService;
use crate::services::notification_service::NotificationService;
use crate::services::upload_service::UploadService;

#[derive(Clone)]
pub struct TaskService {
    dao: TaskDao,
    school_dao: SchoolDao,
    notifications: Arc<NotificationService>,
    uploads: Arc<UploadService>,
    email: Arc<EmailService>,
    auth_dao: AuthDao,
}

impl TaskService {
    pub fn new(
        dao: TaskDao,
        school_dao: SchoolDao,
        notifications: Arc<NotificationService>,
        uploads: Arc<UploadService>,
        email: Arc<EmailService>,
        auth_dao: AuthDao,
    ) -> Self {
        Self { dao, school_dao, notifications, uploads, email, auth_dao }
    }

    // ── Helpers ───────────────────────────────────────────────────────────────

    fn is_admin_or_superadmin(auth: &AuthContext) -> bool {
        matches!(auth.role, UserRole::Admin | UserRole::SuperAdmin)
    }

    async fn check_feature(&self, school_id: Uuid) -> ApiResult<()> {
        self.school_dao.ensure_feature_enabled(school_id, SchoolFeature::TaskManagement).await
    }

    async fn effective_access(
        &self,
        auth: &AuthContext,
        project_id: Uuid,
    ) -> ApiResult<Option<String>> {
        if Self::is_admin_or_superadmin(auth) {
            return Ok(Some("admin".to_string()));
        }
        self.dao.get_member_access(project_id, auth.user_id).await
    }

    async fn require_project_access(
        &self,
        auth: &AuthContext,
        project_id: Uuid,
        min_level: &str,
    ) -> ApiResult<()> {
        let level = self.effective_access(auth, project_id).await?
            .ok_or_else(|| AppError::Authorization("You are not a member of this project".to_string()))?;
        let ok = match min_level {
            "admin"  => level == "admin",
            "member" => level == "admin" || level == "member",
            _        => true,
        };
        if ok { Ok(()) } else {
            Err(AppError::Authorization(format!("Requires {min_level} access on this project")))
        }
    }

    async fn project_school_checked(&self, project_id: Uuid) -> ApiResult<Uuid> {
        let school_id = self.dao.get_project_school_id(project_id).await?
            .ok_or_else(|| AppError::NotFound("Project".to_string()))?;
        self.check_feature(school_id).await?;
        Ok(school_id)
    }

    fn task_base_url() -> String {
        std::env::var("ADMIN_DASHBOARD_URL")
            .unwrap_or_else(|_| "https://goddardschool.org".to_string())
    }

    async fn project_url(&self, school_id: Uuid, project_id: Uuid, role: &str) -> String {
        let base = Self::task_base_url();
        let subdomain = self.school_dao.get_school_by_id(&school_id).await
            .ok().flatten()
            .map(|s| s.subdomain)
            .unwrap_or_default();
        let path = match role.to_lowercase().as_str() {
            "teacher" => format!("{}/teacher/my-tasks/{}", subdomain, project_id),
            "vendor"  => format!("{}/vendor/my-tasks/{}", subdomain, project_id),
            _         => format!("{}/admin/tasks/{}", subdomain, project_id),
        };
        format!("{}/{}", base, path)
    }

    // ── Projects ─────────────────────────────────────────────────────────────

    pub async fn create_project(
        &self,
        auth: &AuthContext,
        req: CreateProjectRequest,
    ) -> ApiResult<TaskProjectItem> {
        let school_id = req.school_id.unwrap_or(auth.school_id);
        self.check_feature(school_id).await?;
        if !matches!(auth.role, UserRole::Admin | UserRole::SuperAdmin) {
            return Err(AppError::Authorization("Only Admin or SuperAdmin can create projects".to_string()));
        }
        let project = self.dao.create_project(school_id, &req.name, req.description.as_deref(), auth.user_id).await?;
        self.dao.add_member(project.id, auth.user_id, "admin", auth.user_id).await?;
        let admin_ids = self.dao.get_school_admin_ids(school_id).await.unwrap_or_default();
        for admin_id in admin_ids {
            if admin_id != auth.user_id {
                let _ = self.dao.add_member(project.id, admin_id, "admin", auth.user_id).await;
            }
        }
        Ok(project)
    }

    pub async fn list_projects(
        &self,
        auth: &AuthContext,
        query: ProjectListQuery,
    ) -> ApiResult<Vec<TaskProjectItem>> {
        let school_id = query.school_id.unwrap_or(auth.school_id);
        self.check_feature(school_id).await?;
        let show_all = Self::is_admin_or_superadmin(auth);
        self.dao.list_projects(auth.user_id, school_id, show_all).await
    }

    pub async fn get_project(
        &self,
        auth: &AuthContext,
        project_id: Uuid,
    ) -> ApiResult<TaskProjectDetail> {
        self.project_school_checked(project_id).await?;
        let show_all = Self::is_admin_or_superadmin(auth);
        self.dao.get_project(project_id, auth.user_id, show_all).await?
            .ok_or_else(|| AppError::NotFound("Project".to_string()))
    }

    pub async fn update_project(
        &self,
        auth: &AuthContext,
        project_id: Uuid,
        req: UpdateProjectRequest,
    ) -> ApiResult<TaskProjectItem> {
        self.project_school_checked(project_id).await?;
        self.require_project_access(auth, project_id, "admin").await?;
        self.dao.update_project(project_id, req.name.as_deref(), req.description.as_deref()).await
    }

    pub async fn delete_project(&self, auth: &AuthContext, project_id: Uuid) -> ApiResult<bool> {
        self.project_school_checked(project_id).await?;
        if !Self::is_admin_or_superadmin(auth) {
            return Err(AppError::Authorization("Only Admin or SuperAdmin can delete projects".to_string()));
        }
        self.dao.delete_project(project_id).await
    }

    // ── Project members ───────────────────────────────────────────────────────

    pub async fn add_member(
        &self,
        auth: &AuthContext,
        project_id: Uuid,
        req: AddMemberRequest,
    ) -> ApiResult<ProjectMember> {
        let school_id = self.project_school_checked(project_id).await?;
        self.require_project_access(auth, project_id, "admin").await?;
        let level = req.access_level.as_deref().unwrap_or("member");
        let member = self.dao.add_member(project_id, req.user_id, level, auth.user_id).await?;

        // In-app + email notification (fetch user to determine correct role-based URL)
        if let (Ok(new_user), Ok(inviter)) = (
            self.auth_dao.get_user_by_id(req.user_id).await,
            self.auth_dao.get_user_by_id(auth.user_id).await,
        ) {
            let project_url = self.project_url(school_id, project_id, &new_user.role).await;
            self.notifications.notify_user(req.user_id, CreateNotification {
                school_id,
                notification_type: notification_type::TASK_ADDED_TO_PROJECT.to_string(),
                title: "Added to a project".to_string(),
                body: format!("You have been added to a task project"),
                action_url: Some(project_url.clone()),
                related_entity_id: Some(project_id),
                related_entity_type: Some("task_project".to_string()),
            }).await;
            let inviter_name = format!("{} {}", inviter.first_name, inviter.last_name);
            let new_user_name = format!("{} {}", new_user.first_name, new_user.last_name);
            if let Some(proj) = self.dao.get_project(project_id, auth.user_id, true).await.ok().flatten() {
                self.email.send_task_added_to_project_email(
                    &new_user.email,
                    &new_user_name,
                    &inviter_name,
                    &proj.name,
                    level,
                    &project_url,
                ).await.ok();
            }
        }

        Ok(member)
    }

    pub async fn update_member(
        &self,
        auth: &AuthContext,
        project_id: Uuid,
        user_id: Uuid,
        req: UpdateMemberRequest,
    ) -> ApiResult<ProjectMember> {
        self.project_school_checked(project_id).await?;
        self.require_project_access(auth, project_id, "admin").await?;
        self.dao.update_member(project_id, user_id, &req.access_level).await
    }

    pub async fn remove_member(
        &self,
        auth: &AuthContext,
        project_id: Uuid,
        user_id: Uuid,
    ) -> ApiResult<bool> {
        self.project_school_checked(project_id).await?;
        self.require_project_access(auth, project_id, "admin").await?;
        self.dao.remove_member(project_id, user_id).await
    }

    pub async fn list_members(
        &self,
        auth: &AuthContext,
        project_id: Uuid,
    ) -> ApiResult<Vec<ProjectMember>> {
        self.project_school_checked(project_id).await?;
        self.require_project_access(auth, project_id, "viewer").await?;
        self.dao.list_members(project_id).await
    }

    // ── Tasks ─────────────────────────────────────────────────────────────────

    pub async fn create_task(
        &self,
        auth: &AuthContext,
        project_id: Uuid,
        req: CreateTaskRequest,
    ) -> ApiResult<TaskItem> {
        let school_id = self.project_school_checked(project_id).await?;
        self.require_project_access(auth, project_id, "member").await?;

        let assigned_to = req.assigned_to;
        let task = self.dao.create_task(project_id, school_id, &req, auth.user_id).await?;
        self.dao.log_activity(task.id, auth.user_id, "created", None, None, None, None).await.ok();

        // Email creator on task creation (non-fatal)
        if let (Ok(creator), Ok(Some(proj))) = (
            self.auth_dao.get_user_by_id(auth.user_id).await,
            self.dao.get_project(task.project_id, auth.user_id, true).await,
        ) {
            let task_url = self.project_url(school_id, task.project_id, &creator.role).await;
            let creator_name = format!("{} {}", creator.first_name, creator.last_name);
            let due_str = task.due_date.map(|d| d.format("%B %d, %Y").to_string());
            self.email.send_task_created_email(
                &creator.email,
                &creator_name,
                task.task_number,
                &task.title,
                &proj.name,
                &task.priority,
                due_str.as_deref(),
                &task_url,
            ).await.ok();
        }

        if let Some(assignee_id) = assigned_to {
            self.dao.log_activity(task.id, auth.user_id, "assigned",
                Some("assigned_to"), None, task.assigned_to_name.as_deref(), None).await.ok();

            if assignee_id != auth.user_id {
                self.notify_task_assignment(school_id, assignee_id, &task, auth.user_id).await;
            }
        }

        Ok(task)
    }

    pub async fn list_tasks(
        &self,
        auth: &AuthContext,
        project_id: Uuid,
        query: TaskListQuery,
    ) -> ApiResult<Vec<TaskItem>> {
        self.project_school_checked(project_id).await?;
        self.require_project_access(auth, project_id, "viewer").await?;
        self.dao.list_tasks(project_id, &query).await
    }

    pub async fn list_school_tasks(
        &self,
        _auth: &AuthContext,
        school_id: Uuid,
        start_date: Option<chrono::NaiveDate>,
        end_date: Option<chrono::NaiveDate>,
    ) -> ApiResult<Vec<TaskItem>> {
        self.dao.list_school_tasks(school_id, start_date, end_date).await
    }

    pub async fn get_task(&self, auth: &AuthContext, task_id: Uuid) -> ApiResult<TaskItem> {
        let task = self.dao.get_task(task_id).await?
            .ok_or_else(|| AppError::NotFound("Task".to_string()))?;
        self.project_school_checked(task.project_id).await?;
        self.require_project_access(auth, task.project_id, "viewer").await?;
        Ok(task)
    }

    pub async fn get_task_full(
        &self,
        auth: &AuthContext,
        task_id: Uuid,
    ) -> ApiResult<TaskDetailFull> {
        let detail = self.dao.get_task_full(task_id).await?
            .ok_or_else(|| AppError::NotFound("Task".to_string()))?;
        self.project_school_checked(detail.task.project_id).await?;
        self.require_project_access(auth, detail.task.project_id, "viewer").await?;

        // Enrich attachments with presigned access URLs (non-fatal)
        let mut detail = detail;
        for att in &mut detail.attachments {
            if let Ok(url) = self.uploads.create_document_access_url(&att.s3_key, false, Some(&att.file_name)).await {
                att.url = Some(url);
            }
        }
        Ok(detail)
    }

    pub async fn update_task(
        &self,
        auth: &AuthContext,
        task_id: Uuid,
        req: UpdateTaskRequest,
    ) -> ApiResult<TaskItem> {
        let existing = self.dao.get_task(task_id).await?
            .ok_or_else(|| AppError::NotFound("Task".to_string()))?;
        let school_id = self.project_school_checked(existing.project_id).await?;

        let access = self.effective_access(auth, existing.project_id).await?
            .ok_or_else(|| AppError::Authorization("Not a project member".to_string()))?;
        if access == "viewer" {
            return Err(AppError::Authorization("Viewers cannot edit tasks".to_string()));
        }
        if access == "member" && existing.created_by != auth.user_id && existing.assigned_to != Some(auth.user_id) {
            return Err(AppError::Authorization("You can only edit tasks you created or are assigned to".to_string()));
        }

        let updated = self.dao.update_task(task_id, &req).await?;

        if let Some(ref s) = req.status { if s != &existing.status {
            self.dao.log_activity(task_id, auth.user_id, "status_changed",
                Some("status"), Some(&existing.status), Some(s), None).await.ok();
        }}
        if let Some(ref p) = req.priority { if p != &existing.priority {
            self.dao.log_activity(task_id, auth.user_id, "priority_changed",
                Some("priority"), Some(&existing.priority), Some(p), None).await.ok();
        }}
        if let Some(ref t) = req.title { if t != &existing.title {
            self.dao.log_activity(task_id, auth.user_id, "title_edited",
                Some("title"), Some(&existing.title), Some(t), None).await.ok();
        }}
        if let Some(new_assignee) = req.assigned_to {
            if new_assignee != existing.assigned_to {
                self.dao.log_activity(task_id, auth.user_id, "assigned",
                    Some("assigned_to"),
                    existing.assigned_to_name.as_deref(),
                    updated.assigned_to_name.as_deref(), None).await.ok();
                if let Some(assignee_id) = new_assignee {
                    if assignee_id != auth.user_id {
                        self.notify_task_assignment(school_id, assignee_id, &updated, auth.user_id).await;
                    }
                }
            }
        }

        Ok(updated)
    }

    pub async fn move_task(
        &self,
        auth: &AuthContext,
        task_id: Uuid,
        req: MoveTaskRequest,
    ) -> ApiResult<TaskItem> {
        let existing = self.dao.get_task(task_id).await?
            .ok_or_else(|| AppError::NotFound("Task".to_string()))?;
        self.project_school_checked(existing.project_id).await?;
        self.require_project_access(auth, existing.project_id, "member").await?;

        let position = if let Some(p) = req.position { p } else {
            self.dao.list_tasks(existing.project_id, &TaskListQuery {
                status: Some(req.status.clone()), assigned_to: None, priority: None,
            }).await
                .map(|v| v.last().map(|t| t.board_position + 1000.0).unwrap_or(1000.0))
                .unwrap_or(1000.0)
        };

        if req.status != existing.status {
            self.dao.log_activity(task_id, auth.user_id, "status_changed",
                Some("status"), Some(&existing.status), Some(&req.status), None).await.ok();
        }

        self.dao.move_task(task_id, &req.status, position).await
    }

    pub async fn delete_task(&self, auth: &AuthContext, task_id: Uuid) -> ApiResult<bool> {
        let existing = self.dao.get_task(task_id).await?
            .ok_or_else(|| AppError::NotFound("Task".to_string()))?;
        self.project_school_checked(existing.project_id).await?;

        let access = self.effective_access(auth, existing.project_id).await?
            .ok_or_else(|| AppError::Authorization("Not a project member".to_string()))?;
        if access == "viewer" {
            return Err(AppError::Authorization("Viewers cannot delete tasks".to_string()));
        }
        if access == "member" && existing.created_by != auth.user_id {
            return Err(AppError::Authorization("You can only delete tasks you created".to_string()));
        }

        self.dao.delete_task(task_id).await
    }

    // ── Attachments ───────────────────────────────────────────────────────────

    pub async fn upload_attachment_intent(
        &self,
        auth: &AuthContext,
        task_id: Uuid,
        req: AttachmentUploadIntentRequest,
    ) -> ApiResult<AttachmentUploadIntentResponse> {
        let task = self.dao.get_task(task_id).await?
            .ok_or_else(|| AppError::NotFound("Task".to_string()))?;
        let school_id = self.project_school_checked(task.project_id).await?;
        self.require_project_access(auth, task.project_id, "member").await?;

        let ext = req.file_name.rsplit('.').next().unwrap_or("");
        let key = format!(
            "schools/{}/tasks/{}/{}-{}.{}",
            school_id, task_id, uuid::Uuid::new_v4(), slugify(&req.file_name), ext
        );
        let upload_url = self.uploads.create_task_attachment_url(
            &key, &req.file_type, req.file_size_bytes,
        ).await?;

        Ok(AttachmentUploadIntentResponse {
            storage_key: key,
            upload_url,
            expires_in_seconds: 300,
        })
    }

    pub async fn register_attachment(
        &self,
        auth: &AuthContext,
        task_id: Uuid,
        req: RegisterAttachmentRequest,
    ) -> ApiResult<TaskAttachment> {
        let task = self.dao.get_task(task_id).await?
            .ok_or_else(|| AppError::NotFound("Task".to_string()))?;
        self.project_school_checked(task.project_id).await?;
        self.require_project_access(auth, task.project_id, "member").await?;

        let att = self.dao.create_attachment(
            task_id,
            &req.storage_key,
            &req.file_name,
            req.file_type.as_deref(),
            req.file_size_bytes,
            auth.user_id,
        ).await?;

        self.dao.log_activity(task_id, auth.user_id, "attachment_added",
            Some("attachments"), None, Some(&req.file_name), None).await.ok();

        Ok(att)
    }

    pub async fn delete_attachment(
        &self,
        auth: &AuthContext,
        task_id: Uuid,
        attachment_id: Uuid,
    ) -> ApiResult<bool> {
        let att = self.dao.get_attachment(attachment_id).await?
            .ok_or_else(|| AppError::NotFound("Attachment".to_string()))?;
        if att.task_id != task_id {
            return Err(AppError::NotFound("Attachment".to_string()));
        }
        let task = self.dao.get_task(task_id).await?
            .ok_or_else(|| AppError::NotFound("Task".to_string()))?;
        self.project_school_checked(task.project_id).await?;

        let access = self.effective_access(auth, task.project_id).await?
            .ok_or_else(|| AppError::Authorization("Not a project member".to_string()))?;
        if access == "viewer" {
            return Err(AppError::Authorization("Viewers cannot delete attachments".to_string()));
        }
        if access == "member" && att.uploaded_by != Some(auth.user_id) {
            return Err(AppError::Authorization("You can only delete your own attachments".to_string()));
        }

        // Delete from S3 (non-fatal)
        self.uploads.delete_document_object(&att.s3_key).await.ok();

        let deleted = self.dao.delete_attachment(attachment_id).await?.is_some();
        if deleted {
            self.dao.log_activity(task_id, auth.user_id, "attachment_removed",
                Some("attachments"), Some(&att.file_name), None, None).await.ok();
        }
        Ok(deleted)
    }

    // ── Comments ──────────────────────────────────────────────────────────────

    pub async fn add_comment(
        &self,
        auth: &AuthContext,
        task_id: Uuid,
        req: AddCommentRequest,
    ) -> ApiResult<TaskActivity> {
        let task = self.dao.get_task(task_id).await?
            .ok_or_else(|| AppError::NotFound("Task".to_string()))?;
        let school_id = self.project_school_checked(task.project_id).await?;
        self.require_project_access(auth, task.project_id, "member").await?;

        let comment = self.dao.add_comment(task_id, auth.user_id, &req.content).await?;

        // Notify: assignee + creator + watchers (deduplicated, skip self)
        let mut notify_ids: Vec<Uuid> = self.dao.get_task_watchers(task_id).await.unwrap_or_default();
        if let Some(a) = task.assigned_to { notify_ids.push(a); }
        notify_ids.push(task.created_by);
        notify_ids.sort();
        notify_ids.dedup();
        notify_ids.retain(|&id| id != auth.user_id);

        let commenter_name = comment.user_name.clone().unwrap_or_default();
        for uid in notify_ids {
            self.notifications.notify_user(uid, CreateNotification {
                school_id,
                notification_type: notification_type::TASK_COMMENT.to_string(),
                title: format!("New comment on TSK-{:03}", task.task_number),
                body: format!("{}: {}", commenter_name, truncate(&req.content, 80)),
                action_url: Some(self.project_url(school_id, task.project_id, "admin").await),
                related_entity_id: Some(task_id),
                related_entity_type: Some("task".to_string()),
            }).await;
        }

        // Email task creator + assignee when someone else comments (non-fatal, deduped)
        let mut email_targets: Vec<Uuid> = Vec::new();
        if task.created_by != auth.user_id {
            email_targets.push(task.created_by);
        }
        if let Some(assignee_id) = task.assigned_to {
            if assignee_id != auth.user_id && !email_targets.contains(&assignee_id) {
                email_targets.push(assignee_id);
            }
        }
        if !email_targets.is_empty() {
            if let (Ok(commenter_user), Ok(Some(proj))) = (
                self.auth_dao.get_user_by_id(auth.user_id).await,
                self.dao.get_project(task.project_id, auth.user_id, true).await,
            ) {
                let commenter_name_full = format!("{} {}", commenter_user.first_name, commenter_user.last_name);
                for recipient_id in email_targets {
                    if let Ok(recipient) = self.auth_dao.get_user_by_id(recipient_id).await {
                        let task_url = self.project_url(school_id, task.project_id, &recipient.role).await;
                        let recipient_name = format!("{} {}", recipient.first_name, recipient.last_name);
                        self.email.send_task_comment_email(
                            &recipient.email,
                            &recipient_name,
                            &commenter_name_full,
                            task.task_number,
                            &task.title,
                            &proj.name,
                            &req.content,
                            &task_url,
                        ).await.ok();
                    }
                }
            }
        }

        Ok(comment)
    }

    pub async fn edit_comment(
        &self,
        auth: &AuthContext,
        task_id: Uuid,
        comment_id: Uuid,
        req: EditCommentRequest,
    ) -> ApiResult<TaskActivity> {
        let comment = self.dao.get_comment(comment_id).await?
            .ok_or_else(|| AppError::NotFound("Comment".to_string()))?;
        if comment.task_id != task_id {
            return Err(AppError::NotFound("Comment".to_string()));
        }
        let task = self.dao.get_task(task_id).await?
            .ok_or_else(|| AppError::NotFound("Task".to_string()))?;
        self.project_school_checked(task.project_id).await?;

        // Only the author can edit their comment (admins can too)
        let access = self.effective_access(auth, task.project_id).await?
            .ok_or_else(|| AppError::Authorization("Not a project member".to_string()))?;
        if access != "admin" && comment.user_id != Some(auth.user_id) {
            return Err(AppError::Authorization("You can only edit your own comments".to_string()));
        }

        self.dao.edit_comment(comment_id, &req.content).await
    }

    pub async fn delete_comment(
        &self,
        auth: &AuthContext,
        task_id: Uuid,
        comment_id: Uuid,
    ) -> ApiResult<bool> {
        let comment = self.dao.get_comment(comment_id).await?
            .ok_or_else(|| AppError::NotFound("Comment".to_string()))?;
        if comment.task_id != task_id {
            return Err(AppError::NotFound("Comment".to_string()));
        }
        let task = self.dao.get_task(task_id).await?
            .ok_or_else(|| AppError::NotFound("Task".to_string()))?;
        self.project_school_checked(task.project_id).await?;

        let access = self.effective_access(auth, task.project_id).await?
            .ok_or_else(|| AppError::Authorization("Not a project member".to_string()))?;
        if access != "admin" && comment.user_id != Some(auth.user_id) {
            return Err(AppError::Authorization("You can only delete your own comments".to_string()));
        }

        self.dao.delete_comment(comment_id).await
    }

    // ── Watchers ──────────────────────────────────────────────────────────────

    pub async fn add_watcher(
        &self,
        auth: &AuthContext,
        task_id: Uuid,
        req: AddWatcherRequest,
    ) -> ApiResult<bool> {
        let task = self.dao.get_task(task_id).await?
            .ok_or_else(|| AppError::NotFound("Task".to_string()))?;
        let school_id = self.project_school_checked(task.project_id).await?;
        self.require_project_access(auth, task.project_id, "member").await?;

        let added = self.dao.add_watcher(task_id, req.user_id).await?;
        if added && req.user_id != auth.user_id {
            self.notifications.notify_user(req.user_id, CreateNotification {
                school_id,
                notification_type: "task_watcher_added".to_string(),
                title: format!("Watching TSK-{:03}", task.task_number),
                body: format!("You are now watching: {}", task.title),
                action_url: Some(self.project_url(school_id, task.project_id, "admin").await),
                related_entity_id: Some(task_id),
                related_entity_type: Some("task".to_string()),
            }).await;
        }
        Ok(added)
    }

    pub async fn remove_watcher(
        &self,
        auth: &AuthContext,
        task_id: Uuid,
        user_id: Uuid,
    ) -> ApiResult<bool> {
        let task = self.dao.get_task(task_id).await?
            .ok_or_else(|| AppError::NotFound("Task".to_string()))?;
        self.project_school_checked(task.project_id).await?;

        let access = self.effective_access(auth, task.project_id).await?
            .ok_or_else(|| AppError::Authorization("Not a project member".to_string()))?;
        // Members can only remove themselves; admins can remove anyone
        if access != "admin" && user_id != auth.user_id {
            return Err(AppError::Authorization("You can only remove yourself as a watcher".to_string()));
        }

        self.dao.remove_watcher(task_id, user_id).await
    }

    // ── Activity ──────────────────────────────────────────────────────────────

    pub async fn list_activity(
        &self,
        auth: &AuthContext,
        task_id: Uuid,
    ) -> ApiResult<Vec<TaskActivity>> {
        let task = self.dao.get_task(task_id).await?
            .ok_or_else(|| AppError::NotFound("Task".to_string()))?;
        self.project_school_checked(task.project_id).await?;
        self.require_project_access(auth, task.project_id, "viewer").await?;
        self.dao.list_activity(task_id).await
    }

    // ── My tasks (Phase 5) ────────────────────────────────────────────────────

    pub async fn list_my_tasks(
        &self,
        auth: &AuthContext,
        query: MyTasksQuery,
    ) -> ApiResult<Vec<TaskItem>> {
        let school_id = query.school_id.unwrap_or(auth.school_id);
        self.check_feature(school_id).await?;
        self.dao.list_my_tasks(auth.user_id, school_id).await
    }

    // ── Internal helpers ──────────────────────────────────────────────────────

    async fn notify_task_assignment(
        &self,
        school_id: Uuid,
        assignee_id: Uuid,
        task: &TaskItem,
        actor_id: Uuid,
    ) {
        // Email + in-app notification (fetch assignee for role-based URL)
        if let (Ok(assignee), Ok(actor)) = (
            self.auth_dao.get_user_by_id(assignee_id).await,
            self.auth_dao.get_user_by_id(actor_id).await,
        ) {
            let task_url = self.project_url(school_id, task.project_id, &assignee.role).await;
            self.notifications.notify_user(assignee_id, CreateNotification {
                school_id,
                notification_type: notification_type::TASK_ASSIGNED.to_string(),
                title: "Task assigned to you".to_string(),
                body: format!("TSK-{:03} — {}", task.task_number, task.title),
                action_url: Some(task_url.clone()),
                related_entity_id: Some(task.id),
                related_entity_type: Some("task".to_string()),
            }).await;
            if let Ok(Some(proj)) = self.dao.get_project(task.project_id, actor_id, true).await {
                let actor_name = format!("{} {}", actor.first_name, actor.last_name);
                let assignee_name = format!("{} {}", assignee.first_name, assignee.last_name);
                let due_str = task.due_date.map(|d| d.format("%B %d, %Y").to_string());
                self.email.send_task_assigned_email(
                    &assignee.email,
                    &assignee_name,
                    &actor_name,
                    task.task_number,
                    &task.title,
                    &proj.name,
                    &task.priority,
                    due_str.as_deref(),
                    &task_url,
                ).await.ok();
            }
        }
    }

    // ── Labels ────────────────────────────────────────────────────────────────

    pub async fn list_labels(&self, auth: &AuthContext) -> ApiResult<Vec<TaskLabel>> {
        self.check_feature(auth.school_id).await?;
        self.dao.list_labels(auth.school_id).await
    }

    pub async fn create_label(&self, auth: &AuthContext, req: CreateLabelRequest) -> ApiResult<TaskLabel> {
        self.check_feature(auth.school_id).await?;
        if !Self::is_admin_or_superadmin(auth) {
            return Err(AppError::Authorization("Only admins can manage labels".to_string()));
        }
        if req.name.trim().is_empty() {
            return Err(AppError::Validation("Label name cannot be empty".to_string()));
        }
        self.dao.create_label(auth.school_id, &req).await
    }

    pub async fn update_label(&self, auth: &AuthContext, label_id: Uuid, req: UpdateLabelRequest) -> ApiResult<TaskLabel> {
        self.check_feature(auth.school_id).await?;
        if !Self::is_admin_or_superadmin(auth) {
            return Err(AppError::Authorization("Only admins can manage labels".to_string()));
        }
        self.dao.update_label(label_id, auth.school_id, &req).await
    }

    pub async fn delete_label(&self, auth: &AuthContext, label_id: Uuid) -> ApiResult<()> {
        self.check_feature(auth.school_id).await?;
        if !Self::is_admin_or_superadmin(auth) {
            return Err(AppError::Authorization("Only admins can manage labels".to_string()));
        }
        self.dao.delete_label(label_id, auth.school_id).await?;
        Ok(())
    }
}

fn slugify(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_alphanumeric() || c == '.' { c } else { '_' })
        .collect()
}

fn truncate(s: &str, max: usize) -> &str {
    if s.len() <= max { s } else {
        match s.char_indices().nth(max) {
            Some((idx, _)) => &s[..idx],
            None => s,
        }
    }
}
