use deadpool_postgres::Pool;
use serde_json::Value;
use uuid::Uuid;

use crate::error::{ApiResult, AppError};
use crate::models::task::*;

#[derive(Clone)]
pub struct TaskDao {
    pool: Pool,
}

impl TaskDao {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }

    async fn conn(&self) -> ApiResult<deadpool_postgres::Object> {
        self.pool.get().await
            .map_err(|e| AppError::Database(format!("DB pool error: {e}")))
    }

    // ── Projects ─────────────────────────────────────────────────────────────

    pub async fn create_project(
        &self,
        school_id: Uuid,
        name: &str,
        description: Option<&str>,
        created_by: Uuid,
    ) -> ApiResult<TaskProjectItem> {
        let client = self.conn().await?;
        let row = client.query_one(
            r#"INSERT INTO task_projects (school_id, name, description, created_by)
               VALUES ($1, $2, $3, $4)
               RETURNING id, school_id, name, description, created_by, is_active, created_at, updated_at"#,
            &[&school_id, &name, &description, &created_by],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        Ok(TaskProjectItem {
            id: row.get("id"),
            school_id: row.get("school_id"),
            name: row.get("name"),
            description: row.get("description"),
            created_by: row.get("created_by"),
            is_active: row.get("is_active"),
            task_count: 0,
            member_count: 1,
            user_access_level: Some("admin".to_string()),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        })
    }

    pub async fn list_projects(
        &self,
        user_id: Uuid,
        school_id: Uuid,
        show_all: bool,
    ) -> ApiResult<Vec<TaskProjectItem>> {
        let client = self.conn().await?;
        let rows = client.query(
            r#"SELECT
                tp.id, tp.school_id, tp.name, tp.description, tp.created_by,
                tp.is_active, tp.created_at, tp.updated_at,
                COUNT(DISTINCT t.id)    AS task_count,
                COUNT(DISTINCT m2.user_id) AS member_count,
                m.access_level AS user_access_level
               FROM task_projects tp
               LEFT JOIN task_project_members m  ON m.project_id  = tp.id AND m.user_id = $1
               LEFT JOIN task_project_members m2 ON m2.project_id = tp.id
               LEFT JOIN tasks t ON t.project_id = tp.id
               WHERE tp.school_id = $2
                 AND tp.is_active = true
                 AND ($3 OR m.user_id IS NOT NULL)
               GROUP BY tp.id, m.access_level
               ORDER BY tp.created_at DESC"#,
            &[&user_id, &school_id, &show_all],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        Ok(rows.iter().map(|r| TaskProjectItem {
            id: r.get("id"),
            school_id: r.get("school_id"),
            name: r.get("name"),
            description: r.get("description"),
            created_by: r.get("created_by"),
            is_active: r.get("is_active"),
            task_count: r.get("task_count"),
            member_count: r.get("member_count"),
            user_access_level: r.get("user_access_level"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
        }).collect())
    }

    pub async fn get_project(
        &self,
        project_id: Uuid,
        user_id: Uuid,
        show_all: bool,
    ) -> ApiResult<Option<TaskProjectDetail>> {
        let client = self.conn().await?;

        let row_opt = client.query_opt(
            r#"SELECT
                tp.id, tp.school_id, tp.name, tp.description, tp.created_by,
                tp.is_active, tp.created_at, tp.updated_at,
                COUNT(DISTINCT t.id)       AS task_count,
                COUNT(DISTINCT m2.user_id) AS member_count,
                m.access_level             AS user_access_level
               FROM task_projects tp
               LEFT JOIN task_project_members m  ON m.project_id  = tp.id AND m.user_id = $2
               LEFT JOIN task_project_members m2 ON m2.project_id = tp.id
               LEFT JOIN tasks t ON t.project_id = tp.id
               WHERE tp.id = $1
                 AND tp.is_active = true
                 AND ($3 OR m.user_id IS NOT NULL)
               GROUP BY tp.id, m.access_level"#,
            &[&project_id, &user_id, &show_all],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        let Some(row) = row_opt else { return Ok(None); };

        let members = self.list_members(project_id).await?;

        Ok(Some(TaskProjectDetail {
            id: row.get("id"),
            school_id: row.get("school_id"),
            name: row.get("name"),
            description: row.get("description"),
            created_by: row.get("created_by"),
            is_active: row.get("is_active"),
            task_count: row.get("task_count"),
            member_count: row.get("member_count"),
            user_access_level: row.get("user_access_level"),
            members,
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        }))
    }

    pub async fn update_project(
        &self,
        project_id: Uuid,
        name: Option<&str>,
        description: Option<&str>,
    ) -> ApiResult<TaskProjectItem> {
        let client = self.conn().await?;
        let row = client.query_one(
            r#"UPDATE task_projects
               SET name        = COALESCE($2, name),
                   description = COALESCE($3, description),
                   updated_at  = NOW()
               WHERE id = $1 AND is_active = true
               RETURNING id, school_id, name, description, created_by, is_active, created_at, updated_at"#,
            &[&project_id, &name, &description],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        Ok(TaskProjectItem {
            id: row.get("id"),
            school_id: row.get("school_id"),
            name: row.get("name"),
            description: row.get("description"),
            created_by: row.get("created_by"),
            is_active: row.get("is_active"),
            task_count: 0,
            member_count: 0,
            user_access_level: None,
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        })
    }

    pub async fn delete_project(&self, project_id: Uuid) -> ApiResult<bool> {
        let client = self.conn().await?;
        let n = client.execute(
            "UPDATE task_projects SET is_active = false, updated_at = NOW() WHERE id = $1",
            &[&project_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(n > 0)
    }

    // ── Project members ───────────────────────────────────────────────────────

    pub async fn list_members(&self, project_id: Uuid) -> ApiResult<Vec<ProjectMember>> {
        let client = self.conn().await?;
        let rows = client.query(
            r#"SELECT
                m.project_id, m.user_id, m.access_level, m.added_by, m.added_at,
                u.first_name || ' ' || u.last_name AS user_name,
                u.email AS user_email,
                u.role  AS user_role,
                u.profile_pic_url
               FROM task_project_members m
               JOIN users u ON u.id = m.user_id
               WHERE m.project_id = $1
               ORDER BY m.added_at"#,
            &[&project_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        Ok(rows.iter().map(|r| ProjectMember {
            project_id: r.get("project_id"),
            user_id:    r.get("user_id"),
            access_level: r.get("access_level"),
            added_by:   r.get("added_by"),
            added_at:   r.get("added_at"),
            user_name:  r.get("user_name"),
            user_email: r.get("user_email"),
            user_role:  r.get("user_role"),
            profile_pic_url: r.try_get("profile_pic_url").ok().flatten(),
        }).collect())
    }

    pub async fn add_member(
        &self,
        project_id: Uuid,
        user_id: Uuid,
        access_level: &str,
        added_by: Uuid,
    ) -> ApiResult<ProjectMember> {
        let client = self.conn().await?;
        let row = client.query_one(
            r#"INSERT INTO task_project_members (project_id, user_id, access_level, added_by)
               VALUES ($1, $2, $3, $4)
               ON CONFLICT (project_id, user_id) DO UPDATE
                 SET access_level = EXCLUDED.access_level
               RETURNING project_id, user_id, access_level, added_by, added_at"#,
            &[&project_id, &user_id, &access_level, &added_by],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        let name_row = client.query_opt(
            "SELECT first_name || ' ' || last_name AS name, email, role, profile_pic_url FROM users WHERE id = $1",
            &[&user_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        Ok(ProjectMember {
            project_id: row.get("project_id"),
            user_id:    row.get("user_id"),
            access_level: row.get("access_level"),
            added_by:   row.get("added_by"),
            added_at:   row.get("added_at"),
            user_name:  name_row.as_ref().map(|r| r.get("name")),
            user_email: name_row.as_ref().map(|r| r.get("email")),
            user_role:  name_row.as_ref().map(|r| r.get("role")),
            profile_pic_url: name_row.as_ref().and_then(|r| r.try_get("profile_pic_url").ok().flatten()),
        })
    }

    pub async fn update_member(
        &self,
        project_id: Uuid,
        user_id: Uuid,
        access_level: &str,
    ) -> ApiResult<ProjectMember> {
        let client = self.conn().await?;
        let row = client.query_one(
            r#"UPDATE task_project_members
               SET access_level = $3
               WHERE project_id = $1 AND user_id = $2
               RETURNING project_id, user_id, access_level, added_by, added_at"#,
            &[&project_id, &user_id, &access_level],
        ).await.map_err(|e| AppError::Database(format!("Member not found: {e}")))?;

        let name_row = client.query_opt(
            "SELECT first_name || ' ' || last_name AS name, email, role, profile_pic_url FROM users WHERE id = $1",
            &[&user_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        Ok(ProjectMember {
            project_id: row.get("project_id"),
            user_id:    row.get("user_id"),
            access_level: row.get("access_level"),
            added_by:   row.get("added_by"),
            added_at:   row.get("added_at"),
            user_name:  name_row.as_ref().map(|r| r.get("name")),
            user_email: name_row.as_ref().map(|r| r.get("email")),
            user_role:  name_row.as_ref().map(|r| r.get("role")),
            profile_pic_url: name_row.as_ref().and_then(|r| r.try_get("profile_pic_url").ok().flatten()),
        })
    }

    pub async fn remove_member(&self, project_id: Uuid, user_id: Uuid) -> ApiResult<bool> {
        let client = self.conn().await?;
        let n = client.execute(
            "DELETE FROM task_project_members WHERE project_id = $1 AND user_id = $2",
            &[&project_id, &user_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(n > 0)
    }

    pub async fn get_school_admin_ids(&self, school_id: Uuid) -> ApiResult<Vec<Uuid>> {
        let client = self.conn().await?;
        let rows = client.query(
            "SELECT id FROM users WHERE school_id = $1 AND role IN ('SuperAdmin', 'Admin') AND (is_active = true OR is_active IS NULL)",
            &[&school_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(rows.iter().map(|r| r.get("id")).collect())
    }

    pub async fn get_member_access(
        &self,
        project_id: Uuid,
        user_id: Uuid,
    ) -> ApiResult<Option<String>> {
        let client = self.conn().await?;
        let row = client.query_opt(
            "SELECT access_level FROM task_project_members WHERE project_id = $1 AND user_id = $2",
            &[&project_id, &user_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(row.map(|r| r.get("access_level")))
    }

    pub async fn get_project_school_id(&self, project_id: Uuid) -> ApiResult<Option<Uuid>> {
        let client = self.conn().await?;
        let row = client.query_opt(
            "SELECT school_id FROM task_projects WHERE id = $1 AND is_active = true",
            &[&project_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(row.map(|r| r.get("school_id")))
    }

    // ── Tasks ─────────────────────────────────────────────────────────────────

    pub async fn create_task(
        &self,
        project_id: Uuid,
        school_id: Uuid,
        req: &CreateTaskRequest,
        created_by: Uuid,
    ) -> ApiResult<TaskItem> {
        let client = self.conn().await?;
        let status = req.status.as_deref().unwrap_or("todo");
        let priority = req.priority.as_deref().unwrap_or("none");
        let task_type = req.task_type.as_deref().unwrap_or("task");
        let labels: Vec<String> = req.labels.clone().unwrap_or_default();
        let empty_watchers: Vec<Uuid> = vec![];
        let checklist_val = req.checklist.clone().unwrap_or_else(|| serde_json::json!([]));

        let row = client.query_one(
            r#"WITH inserted AS (
                 INSERT INTO tasks
                   (project_id, school_id, task_number, title, description,
                    task_type, status, priority, created_by, assigned_to, due_date,
                    board_position, watchers, labels, checklist, notes)
                 VALUES (
                   $1, $2,
                   (SELECT COALESCE(MAX(task_number), 0) + 1 FROM tasks WHERE school_id = $2),
                   $3, $4, $5, $6, $7, $8, $9, $10,
                   (SELECT COALESCE(MAX(board_position), 0) + 1000.0
                    FROM tasks WHERE project_id = $1 AND status = $6),
                   $11, $12, $13, $14
                 )
                 RETURNING *
               )
               SELECT
                 i.*,
                 cb.first_name || ' ' || cb.last_name AS created_by_name,
                 ua.first_name || ' ' || ua.last_name AS assigned_to_name,
                 0::bigint AS attachment_count
               FROM inserted i
               LEFT JOIN users cb ON cb.id = i.created_by
               LEFT JOIN users ua ON ua.id = i.assigned_to"#,
            &[
                &project_id, &school_id,
                &req.title, &req.description, &task_type, &status, &priority,
                &created_by, &req.assigned_to, &req.due_date,
                &empty_watchers, &labels,
                &checklist_val, &req.notes.as_deref(),
            ],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        let created_by_name: Option<String> = row.get("created_by_name");
        let assigned_to_name: Option<String> = row.get("assigned_to_name");
        self.row_to_task_item(&row, created_by_name, assigned_to_name, 0).await
    }

    pub async fn list_tasks(
        &self,
        project_id: Uuid,
        query: &TaskListQuery,
    ) -> ApiResult<Vec<TaskItem>> {
        let client = self.conn().await?;
        let rows = client.query(
            r#"SELECT
                t.*,
                cb.first_name || ' ' || cb.last_name AS created_by_name,
                ua.first_name || ' ' || ua.last_name AS assigned_to_name,
                (SELECT COUNT(*) FROM task_attachments ta WHERE ta.task_id = t.id) AS attachment_count
               FROM tasks t
               LEFT JOIN users cb ON cb.id = t.created_by
               LEFT JOIN users ua ON ua.id = t.assigned_to
               WHERE t.project_id = $1
                 AND ($2::text IS NULL OR t.status   = $2)
                 AND ($3::uuid IS NULL OR t.assigned_to = $3)
                 AND ($4::text IS NULL OR t.priority  = $4)
               ORDER BY t.status, t.board_position"#,
            &[&project_id, &query.status, &query.assigned_to, &query.priority],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        let mut items = Vec::new();
        for r in &rows {
            let created_by_name: Option<String> = r.get("created_by_name");
            let assigned_to_name: Option<String> = r.get("assigned_to_name");
            let attachment_count: i64 = r.get("attachment_count");
            items.push(self.row_to_task_item(r, created_by_name, assigned_to_name, attachment_count).await?);
        }
        Ok(items)
    }

    pub async fn list_school_tasks(
        &self,
        school_id: Uuid,
        start_date: Option<chrono::NaiveDate>,
        end_date: Option<chrono::NaiveDate>,
    ) -> ApiResult<Vec<TaskItem>> {
        let client = self.conn().await?;
        let rows = client.query(
            r#"SELECT
                t.*,
                cb.first_name || ' ' || cb.last_name AS created_by_name,
                ua.first_name || ' ' || ua.last_name AS assigned_to_name,
                (SELECT COUNT(*) FROM task_attachments ta WHERE ta.task_id = t.id) AS attachment_count
               FROM tasks t
               LEFT JOIN users cb ON cb.id = t.created_by
               LEFT JOIN users ua ON ua.id = t.assigned_to
               WHERE t.school_id = $1
                 AND t.due_date IS NOT NULL
                 AND ($2::date IS NULL OR t.due_date::date >= $2)
                 AND ($3::date IS NULL OR t.due_date::date <= $3)
               ORDER BY t.due_date ASC"#,
            &[&school_id, &start_date, &end_date],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        let mut items = Vec::new();
        for r in &rows {
            let created_by_name: Option<String> = r.get("created_by_name");
            let assigned_to_name: Option<String> = r.get("assigned_to_name");
            let attachment_count: i64 = r.get("attachment_count");
            items.push(self.row_to_task_item(r, created_by_name, assigned_to_name, attachment_count).await?);
        }
        Ok(items)
    }

    pub async fn get_task(&self, task_id: Uuid) -> ApiResult<Option<TaskItem>> {
        let client = self.conn().await?;
        let row_opt = client.query_opt(
            r#"SELECT
                t.*,
                cb.first_name || ' ' || cb.last_name AS created_by_name,
                ua.first_name || ' ' || ua.last_name AS assigned_to_name,
                (SELECT COUNT(*) FROM task_attachments ta WHERE ta.task_id = t.id) AS attachment_count
               FROM tasks t
               LEFT JOIN users cb ON cb.id = t.created_by
               LEFT JOIN users ua ON ua.id = t.assigned_to
               WHERE t.id = $1"#,
            &[&task_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        match row_opt {
            None => Ok(None),
            Some(r) => {
                let created_by_name: Option<String> = r.get("created_by_name");
                let assigned_to_name: Option<String> = r.get("assigned_to_name");
                let attachment_count: i64 = r.get("attachment_count");
                Ok(Some(self.row_to_task_item(&r, created_by_name, assigned_to_name, attachment_count).await?))
            }
        }
    }

    pub async fn update_task(
        &self,
        task_id: Uuid,
        req: &UpdateTaskRequest,
    ) -> ApiResult<TaskItem> {
        let client = self.conn().await?;
        let labels_ref = req.labels.as_ref();
        let watchers_ref = req.watchers.as_ref();
        let checklist_ref = req.checklist.as_ref();

        let assigned_to_val: Option<Option<Uuid>> = req.assigned_to;
        let due_date_val: Option<Option<chrono::DateTime<chrono::Utc>>> = req.due_date;

        let row = client.query_one(
            r#"UPDATE tasks SET
                title       = COALESCE($2, title),
                description = COALESCE($3, description),
                task_type   = COALESCE($4, task_type),
                status      = COALESCE($5, status),
                priority    = COALESCE($6, priority),
                assigned_to = CASE WHEN $7::bool THEN $8 ELSE assigned_to END,
                due_date    = CASE WHEN $9::bool THEN $10 ELSE due_date END,
                labels      = COALESCE($11, labels),
                watchers    = COALESCE($12, watchers),
                checklist   = COALESCE($13, checklist),
                notes       = COALESCE($14, notes),
                updated_at  = NOW()
               WHERE id = $1
               RETURNING *"#,
            &[
                &task_id,
                &req.title.as_deref(),
                &req.description.as_deref(),
                &req.task_type.as_deref(),
                &req.status.as_deref(),
                &req.priority.as_deref(),
                &assigned_to_val.is_some(),
                &assigned_to_val.flatten(),
                &due_date_val.is_some(),
                &due_date_val.flatten(),
                &labels_ref.map(|v| v.as_slice()),
                &watchers_ref.map(|v| v.as_slice()),
                &checklist_ref,
                &req.notes.as_deref(),
            ],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        let name_row = client.query_opt(
            "SELECT first_name || ' ' || last_name AS n FROM users WHERE id = $1",
            &[&(row.get::<_, Option<Uuid>>("assigned_to"))],
        ).await.ok().flatten();

        let assignee_name: Option<String> = name_row.as_ref().map(|r| r.get("n"));

        let cb_row = client.query_opt(
            "SELECT first_name || ' ' || last_name AS n FROM users WHERE id = $1",
            &[&(row.get::<_, Uuid>("created_by"))],
        ).await.ok().flatten();
        let creator_name: Option<String> = cb_row.as_ref().map(|r| r.get("n"));

        let count: i64 = client.query_one(
            "SELECT COUNT(*) FROM task_attachments WHERE task_id = $1", &[&task_id]
        ).await.map(|r| r.get(0)).unwrap_or(0);

        self.row_to_task_item(&row, creator_name, assignee_name, count).await
    }

    pub async fn move_task(
        &self,
        task_id: Uuid,
        status: &str,
        position: f64,
    ) -> ApiResult<TaskItem> {
        let client = self.conn().await?;
        let row = client.query_one(
            r#"UPDATE tasks
               SET status = $2, board_position = $3, updated_at = NOW()
               WHERE id = $1
               RETURNING *"#,
            &[&task_id, &status, &position],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        let project_id: Uuid = row.get("project_id");

        // Check if rebalance is needed: find minimum gap between consecutive positions
        let gap_row = client.query_opt(
            r#"SELECT MIN(next_pos - board_position) AS min_gap FROM (
                SELECT board_position,
                       LEAD(board_position) OVER (ORDER BY board_position) AS next_pos
                FROM tasks WHERE project_id = $1 AND status = $2
               ) g WHERE next_pos IS NOT NULL"#,
            &[&project_id, &status],
        ).await.ok().flatten();

        if let Some(gr) = gap_row {
            let min_gap: Option<f64> = gr.get("min_gap");
            if min_gap.map(|g| g < 1.0).unwrap_or(false) {
                self.rebalance_positions(project_id, status).await?;
            }
        }

        let full_row = client.query_one(
            r#"SELECT
                 t.*,
                 cb.first_name || ' ' || cb.last_name AS created_by_name,
                 ua.first_name || ' ' || ua.last_name AS assigned_to_name,
                 (SELECT COUNT(*) FROM task_attachments WHERE task_id = t.id)::bigint AS attachment_count
               FROM tasks t
               LEFT JOIN users cb ON cb.id = t.created_by
               LEFT JOIN users ua ON ua.id = t.assigned_to
               WHERE t.id = $1"#,
            &[&task_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        let created_by_name: Option<String> = full_row.get("created_by_name");
        let assigned_to_name: Option<String> = full_row.get("assigned_to_name");
        let attachment_count: i64 = full_row.get("attachment_count");
        self.row_to_task_item(&full_row, created_by_name, assigned_to_name, attachment_count).await
    }

    pub async fn rebalance_positions(&self, project_id: Uuid, status: &str) -> ApiResult<()> {
        let client = self.conn().await?;
        client.execute(
            r#"WITH ranked AS (
                SELECT id, ROW_NUMBER() OVER (ORDER BY board_position) * 1000.0 AS new_pos
                FROM tasks WHERE project_id = $1 AND status = $2
               )
               UPDATE tasks SET board_position = ranked.new_pos
               FROM ranked WHERE tasks.id = ranked.id"#,
            &[&project_id, &status],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub async fn delete_task(&self, task_id: Uuid) -> ApiResult<bool> {
        let client = self.conn().await?;
        let n = client.execute("DELETE FROM tasks WHERE id = $1", &[&task_id])
            .await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(n > 0)
    }

    // ── Activity log ──────────────────────────────────────────────────────────

    pub async fn log_activity(
        &self,
        task_id: Uuid,
        user_id: Uuid,
        event_type: &str,
        field_name: Option<&str>,
        old_value: Option<&str>,
        new_value: Option<&str>,
        content: Option<&str>,
    ) -> ApiResult<()> {
        let client = self.conn().await?;
        client.execute(
            r#"INSERT INTO task_activity_log
                 (task_id, user_id, event_type, field_name, old_value, new_value, content)
               VALUES ($1, $2, $3, $4, $5, $6, $7)"#,
            &[&task_id, &user_id, &event_type, &field_name, &old_value, &new_value, &content],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub async fn list_activity(&self, task_id: Uuid) -> ApiResult<Vec<TaskActivity>> {
        let client = self.conn().await?;
        let rows = client.query(
            r#"SELECT
                al.*,
                u.first_name || ' ' || u.last_name AS user_name
               FROM task_activity_log al
               LEFT JOIN users u ON u.id = al.user_id
               WHERE al.task_id = $1
               ORDER BY al.created_at ASC"#,
            &[&task_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        Ok(rows.iter().map(|r| TaskActivity {
            id:         r.get("id"),
            task_id:    r.get("task_id"),
            user_id:    r.get("user_id"),
            user_name:  r.get("user_name"),
            event_type: r.get("event_type"),
            content:    r.get("content"),
            field_name: r.get("field_name"),
            old_value:  r.get("old_value"),
            new_value:  r.get("new_value"),
            is_edited:  r.get("is_edited"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
        }).collect())
    }

    // ── Attachments ───────────────────────────────────────────────────────────

    pub async fn create_attachment(
        &self,
        task_id: Uuid,
        s3_key: &str,
        file_name: &str,
        file_type: Option<&str>,
        file_size_bytes: Option<i64>,
        uploaded_by: Uuid,
    ) -> ApiResult<TaskAttachment> {
        let client = self.conn().await?;
        let row = client.query_one(
            r#"INSERT INTO task_attachments (task_id, s3_key, file_name, file_type, file_size_bytes, uploaded_by)
               VALUES ($1, $2, $3, $4, $5, $6)
               RETURNING id, task_id, s3_key, file_name, file_type, file_size_bytes, uploaded_by, created_at"#,
            &[&task_id, &s3_key, &file_name, &file_type, &file_size_bytes, &uploaded_by],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        let name_row = client.query_opt(
            "SELECT first_name || ' ' || last_name AS n FROM users WHERE id = $1",
            &[&uploaded_by],
        ).await.ok().flatten();

        Ok(TaskAttachment {
            id: row.get("id"),
            task_id: row.get("task_id"),
            s3_key: row.get("s3_key"),
            file_name: row.get("file_name"),
            file_type: row.get("file_type"),
            file_size_bytes: row.get("file_size_bytes"),
            uploaded_by: row.get("uploaded_by"),
            uploaded_by_name: name_row.as_ref().map(|r| r.get("n")),
            url: None,
            created_at: row.get("created_at"),
        })
    }

    pub async fn get_attachment(&self, attachment_id: Uuid) -> ApiResult<Option<TaskAttachment>> {
        let client = self.conn().await?;
        let row_opt = client.query_opt(
            r#"SELECT a.id, a.task_id, a.s3_key, a.file_name, a.file_type, a.file_size_bytes,
                      a.uploaded_by, a.created_at,
                      u.first_name || ' ' || u.last_name AS uploaded_by_name
               FROM task_attachments a
               LEFT JOIN users u ON u.id = a.uploaded_by
               WHERE a.id = $1"#,
            &[&attachment_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        Ok(row_opt.map(|r| TaskAttachment {
            id: r.get("id"),
            task_id: r.get("task_id"),
            s3_key: r.get("s3_key"),
            file_name: r.get("file_name"),
            file_type: r.get("file_type"),
            file_size_bytes: r.get("file_size_bytes"),
            uploaded_by: r.get("uploaded_by"),
            uploaded_by_name: r.get("uploaded_by_name"),
            url: None,
            created_at: r.get("created_at"),
        }))
    }

    pub async fn list_attachments(&self, task_id: Uuid) -> ApiResult<Vec<TaskAttachment>> {
        let client = self.conn().await?;
        let rows = client.query(
            r#"SELECT a.id, a.task_id, a.s3_key, a.file_name, a.file_type, a.file_size_bytes,
                      a.uploaded_by, a.created_at,
                      u.first_name || ' ' || u.last_name AS uploaded_by_name
               FROM task_attachments a
               LEFT JOIN users u ON u.id = a.uploaded_by
               WHERE a.task_id = $1
               ORDER BY a.created_at"#,
            &[&task_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        Ok(rows.iter().map(|r| TaskAttachment {
            id: r.get("id"),
            task_id: r.get("task_id"),
            s3_key: r.get("s3_key"),
            file_name: r.get("file_name"),
            file_type: r.get("file_type"),
            file_size_bytes: r.get("file_size_bytes"),
            uploaded_by: r.get("uploaded_by"),
            uploaded_by_name: r.get("uploaded_by_name"),
            url: None,
            created_at: r.get("created_at"),
        }).collect())
    }

    pub async fn delete_attachment(&self, attachment_id: Uuid) -> ApiResult<Option<String>> {
        let client = self.conn().await?;
        let row = client.query_opt(
            "DELETE FROM task_attachments WHERE id = $1 RETURNING s3_key",
            &[&attachment_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(row.map(|r| r.get("s3_key")))
    }

    // ── Comments ──────────────────────────────────────────────────────────────

    pub async fn add_comment(
        &self,
        task_id: Uuid,
        user_id: Uuid,
        content: &str,
    ) -> ApiResult<TaskActivity> {
        let client = self.conn().await?;
        let row = client.query_one(
            r#"INSERT INTO task_activity_log (task_id, user_id, event_type, content)
               VALUES ($1, $2, 'comment', $3)
               RETURNING id, task_id, user_id, event_type, content, field_name,
                         old_value, new_value, is_edited, created_at, updated_at"#,
            &[&task_id, &user_id, &content],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        let name_row = client.query_opt(
            "SELECT first_name || ' ' || last_name AS n FROM users WHERE id = $1",
            &[&user_id],
        ).await.ok().flatten();

        Ok(TaskActivity {
            id: row.get("id"),
            task_id: row.get("task_id"),
            user_id: row.get("user_id"),
            user_name: name_row.as_ref().map(|r| r.get("n")),
            event_type: row.get("event_type"),
            content: row.get("content"),
            field_name: row.get("field_name"),
            old_value: row.get("old_value"),
            new_value: row.get("new_value"),
            is_edited: row.get("is_edited"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        })
    }

    pub async fn get_comment(&self, comment_id: Uuid) -> ApiResult<Option<TaskActivity>> {
        let client = self.conn().await?;
        let row_opt = client.query_opt(
            r#"SELECT al.*, u.first_name || ' ' || u.last_name AS user_name
               FROM task_activity_log al
               LEFT JOIN users u ON u.id = al.user_id
               WHERE al.id = $1 AND al.event_type = 'comment'"#,
            &[&comment_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        Ok(row_opt.map(|r| TaskActivity {
            id: r.get("id"),
            task_id: r.get("task_id"),
            user_id: r.get("user_id"),
            user_name: r.get("user_name"),
            event_type: r.get("event_type"),
            content: r.get("content"),
            field_name: r.get("field_name"),
            old_value: r.get("old_value"),
            new_value: r.get("new_value"),
            is_edited: r.get("is_edited"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
        }))
    }

    pub async fn edit_comment(&self, comment_id: Uuid, content: &str) -> ApiResult<TaskActivity> {
        let client = self.conn().await?;
        let row = client.query_one(
            r#"UPDATE task_activity_log
               SET content = $2, is_edited = true, updated_at = NOW()
               WHERE id = $1 AND event_type = 'comment'
               RETURNING id, task_id, user_id, event_type, content, field_name,
                         old_value, new_value, is_edited, created_at, updated_at"#,
            &[&comment_id, &content],
        ).await.map_err(|e| AppError::Database(format!("Comment not found or update failed: {e}")))?;

        let user_id: Option<Uuid> = row.get("user_id");
        let name_row = if let Some(uid) = user_id {
            client.query_opt(
                "SELECT first_name || ' ' || last_name AS n FROM users WHERE id = $1",
                &[&uid],
            ).await.ok().flatten()
        } else { None };

        Ok(TaskActivity {
            id: row.get("id"),
            task_id: row.get("task_id"),
            user_id: row.get("user_id"),
            user_name: name_row.as_ref().map(|r| r.get("n")),
            event_type: row.get("event_type"),
            content: row.get("content"),
            field_name: row.get("field_name"),
            old_value: row.get("old_value"),
            new_value: row.get("new_value"),
            is_edited: row.get("is_edited"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        })
    }

    pub async fn delete_comment(&self, comment_id: Uuid) -> ApiResult<bool> {
        let client = self.conn().await?;
        let n = client.execute(
            "DELETE FROM task_activity_log WHERE id = $1 AND event_type = 'comment'",
            &[&comment_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(n > 0)
    }

    // ── Watchers ──────────────────────────────────────────────────────────────

    pub async fn add_watcher(&self, task_id: Uuid, user_id: Uuid) -> ApiResult<bool> {
        let client = self.conn().await?;
        let n = client.execute(
            "UPDATE tasks SET watchers = array_append(watchers, $2), updated_at = NOW() WHERE id = $1 AND NOT ($2 = ANY(watchers))",
            &[&task_id, &user_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(n > 0)
    }

    pub async fn remove_watcher(&self, task_id: Uuid, user_id: Uuid) -> ApiResult<bool> {
        let client = self.conn().await?;
        let n = client.execute(
            "UPDATE tasks SET watchers = array_remove(watchers, $2), updated_at = NOW() WHERE id = $1",
            &[&task_id, &user_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(n > 0)
    }

    pub async fn get_task_watchers(&self, task_id: Uuid) -> ApiResult<Vec<Uuid>> {
        let client = self.conn().await?;
        let row = client.query_opt(
            "SELECT watchers FROM tasks WHERE id = $1",
            &[&task_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(row.map(|r| r.get::<_, Vec<Uuid>>("watchers")).unwrap_or_default())
    }

    // ── Full task detail ──────────────────────────────────────────────────────

    pub async fn get_task_full(&self, task_id: Uuid) -> ApiResult<Option<TaskDetailFull>> {
        let task_opt = self.get_task(task_id).await?;
        let Some(task) = task_opt else { return Ok(None); };
        let (attachments, activity) = tokio::try_join!(
            self.list_attachments(task_id),
            self.list_activity(task_id),
        )?;
        Ok(Some(TaskDetailFull { task, attachments, activity }))
    }

    // ── My tasks ──────────────────────────────────────────────────────────────

    pub async fn list_my_tasks(
        &self,
        user_id: Uuid,
        school_id: Uuid,
    ) -> ApiResult<Vec<TaskItem>> {
        let client = self.conn().await?;
        let rows = client.query(
            r#"SELECT
                t.*,
                cb.first_name || ' ' || cb.last_name AS created_by_name,
                ua.first_name || ' ' || ua.last_name AS assigned_to_name,
                (SELECT COUNT(*) FROM task_attachments ta WHERE ta.task_id = t.id) AS attachment_count
               FROM tasks t
               JOIN task_projects tp ON tp.id = t.project_id
               LEFT JOIN users cb ON cb.id = t.created_by
               LEFT JOIN users ua ON ua.id = t.assigned_to
               WHERE t.school_id = $1
                 AND t.assigned_to = $2
                 AND tp.is_active = true
                 AND t.status NOT IN ('done', 'cancelled')
               ORDER BY t.due_date NULLS LAST, t.board_position"#,
            &[&school_id, &user_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        let mut items = Vec::new();
        for r in &rows {
            let created_by_name: Option<String> = r.get("created_by_name");
            let assigned_to_name: Option<String> = r.get("assigned_to_name");
            let attachment_count: i64 = r.get("attachment_count");
            items.push(self.row_to_task_item(r, created_by_name, assigned_to_name, attachment_count).await?);
        }
        Ok(items)
    }

    // ── Helper ────────────────────────────────────────────────────────────────

    async fn row_to_task_item(
        &self,
        row: &tokio_postgres::Row,
        created_by_name: Option<String>,
        assigned_to_name: Option<String>,
        attachment_count: i64,
    ) -> ApiResult<TaskItem> {
        let checklist: Value = row.try_get("checklist")
            .unwrap_or(Value::Array(vec![]));

        Ok(TaskItem {
            id:               row.get("id"),
            project_id:       row.get("project_id"),
            school_id:        row.get("school_id"),
            task_number:      row.get("task_number"),
            title:            row.get("title"),
            description:      row.get("description"),
            task_type:        row.try_get("task_type").unwrap_or_else(|_| "task".to_string()),
            status:           row.get("status"),
            priority:         row.get("priority"),
            created_by:       row.get("created_by"),
            created_by_name,
            assigned_to:      row.get("assigned_to"),
            assigned_to_name,
            due_date:         row.get("due_date"),
            board_position:   row.get("board_position"),
            watchers:         row.get("watchers"),
            labels:           row.get("labels"),
            checklist,
            notes:            row.try_get("notes").unwrap_or(None),
            attachment_count,
            created_at:       row.get("created_at"),
            updated_at:       row.get("updated_at"),
        })
    }

    // ── Labels ────────────────────────────────────────────────────────────────

    pub async fn list_labels(&self, school_id: Uuid) -> ApiResult<Vec<TaskLabel>> {
        let client = self.conn().await?;
        let rows = client
            .query(
                "SELECT id, school_id, name, color, created_at FROM task_labels WHERE school_id = $1 ORDER BY name",
                &[&school_id],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(rows.iter().map(|r| TaskLabel {
            id:         r.get("id"),
            school_id:  r.get("school_id"),
            name:       r.get("name"),
            color:      r.get("color"),
            created_at: r.get("created_at"),
        }).collect())
    }

    pub async fn create_label(&self, school_id: Uuid, req: &CreateLabelRequest) -> ApiResult<TaskLabel> {
        let client = self.conn().await?;
        let row = client
            .query_one(
                "INSERT INTO task_labels (school_id, name, color) VALUES ($1, $2, $3) RETURNING id, school_id, name, color, created_at",
                &[&school_id, &req.name, &req.color],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(TaskLabel { id: row.get("id"), school_id: row.get("school_id"), name: row.get("name"), color: row.get("color"), created_at: row.get("created_at") })
    }

    pub async fn update_label(&self, label_id: Uuid, school_id: Uuid, req: &UpdateLabelRequest) -> ApiResult<TaskLabel> {
        let client = self.conn().await?;
        let row = client
            .query_one(
                "UPDATE task_labels SET name = COALESCE($1, name), color = COALESCE($2, color) WHERE id = $3 AND school_id = $4 RETURNING id, school_id, name, color, created_at",
                &[&req.name, &req.color, &label_id, &school_id],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(TaskLabel { id: row.get("id"), school_id: row.get("school_id"), name: row.get("name"), color: row.get("color"), created_at: row.get("created_at") })
    }

    pub async fn delete_label(&self, label_id: Uuid, school_id: Uuid) -> ApiResult<bool> {
        let client = self.conn().await?;
        let result = client
            .execute("DELETE FROM task_labels WHERE id = $1 AND school_id = $2", &[&label_id, &school_id])
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(result > 0)
    }

    // ── Scheduled task auto-promotion ─────────────────────────────────────────

    /// Promotes tasks from 'scheduled' to 'todo' when their due date is within
    /// 30 days. Called daily by the task_promotion_worker Lambda. Returns the
    /// number of tasks promoted.
    pub async fn promote_scheduled_tasks(&self) -> ApiResult<usize> {
        let client = self.conn().await?;

        let rows = client
            .query(
                "SELECT id FROM tasks
                 WHERE status = 'scheduled'
                   AND due_date IS NOT NULL
                   AND due_date <= NOW() + INTERVAL '30 days'",
                &[],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;

        if rows.is_empty() {
            return Ok(0);
        }

        let ids: Vec<Uuid> = rows.iter().map(|r| r.get(0)).collect();

        client
            .execute(
                "UPDATE tasks SET status = 'todo', updated_at = NOW()
                 WHERE status = 'scheduled'
                   AND due_date IS NOT NULL
                   AND due_date <= NOW() + INTERVAL '30 days'",
                &[],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;

        for task_id in &ids {
            client
                .execute(
                    "INSERT INTO task_activity_log
                       (task_id, event_type, old_value, new_value)
                     VALUES ($1, 'status_changed', 'scheduled', 'todo')",
                    &[task_id],
                )
                .await
                .map_err(|e| AppError::Database(e.to_string()))?;
        }

        Ok(ids.len())
    }
}
