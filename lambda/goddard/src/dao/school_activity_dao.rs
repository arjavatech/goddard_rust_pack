use deadpool_postgres::Pool;
use uuid::Uuid;
use chrono::NaiveDate;
use serde_json::Value;

use crate::error::{ApiResult, AppError};
use crate::models::school_activity::{
    CreateActivityRequest, CreateTagRequest, SchoolActivity, SchoolActivityTag,
    UpdateActivityRequest, UpdateTagRequest, SYSTEM_TAGS,
    SchoolCalendarTask, CreateCalendarTaskRequest, UpdateCalendarTaskRequest,
};

#[derive(Clone)]
pub struct SchoolActivityDao {
    pool: Pool,
}

impl SchoolActivityDao {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }

    async fn conn(&self) -> ApiResult<deadpool_postgres::Object> {
        self.pool
            .get()
            .await
            .map_err(|e| AppError::Database(format!("DB pool error: {e}")))
    }

    // ── Tags ─────────────────────────────────────────────────────────────────

    pub async fn list_tags(&self, school_id: Uuid) -> ApiResult<Vec<SchoolActivityTag>> {
        let client = self.conn().await?;

        let count: i64 = client
            .query_one(
                "SELECT COUNT(*) FROM school_activity_tags WHERE school_id = $1 AND is_system = TRUE",
                &[&school_id],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?
            .get(0);

        if count == 0 {
            for (name, color) in SYSTEM_TAGS {
                client
                    .execute(
                        "INSERT INTO school_activity_tags (school_id, name, color, is_system) \
                         VALUES ($1, $2, $3, TRUE) ON CONFLICT (school_id, name) DO NOTHING",
                        &[&school_id, name, color],
                    )
                    .await
                    .map_err(|e| AppError::Database(e.to_string()))?;
            }
        }

        let rows = client
            .query(
                "SELECT id, school_id, name, color, is_system, visible_to, created_at \
                 FROM school_activity_tags WHERE school_id = $1 ORDER BY is_system DESC, name ASC",
                &[&school_id],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(rows.iter().map(Self::row_to_tag).collect())
    }

    pub async fn create_tag(
        &self,
        req: &CreateTagRequest,
        created_by: Uuid,
    ) -> ApiResult<SchoolActivityTag> {
        let client = self.conn().await?;
        let row = client
            .query_one(
                "INSERT INTO school_activity_tags (school_id, name, color, is_system, created_by, visible_to) \
                 VALUES ($1, $2, $3, FALSE, $4, $5) \
                 RETURNING id, school_id, name, color, is_system, visible_to, created_at",
                &[&req.school_id, &req.name, &req.color, &created_by, &req.visible_to],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(Self::row_to_tag(&row))
    }

    pub async fn update_tag(
        &self,
        tag_id: Uuid,
        school_id: Uuid,
        req: &UpdateTagRequest,
    ) -> ApiResult<SchoolActivityTag> {
        let client = self.conn().await?;
        let row = client
            .query_one(
                "UPDATE school_activity_tags \
                 SET name       = CASE WHEN is_system THEN name ELSE COALESCE($1, name) END, \
                     color      = CASE WHEN is_system THEN color ELSE COALESCE($2, color) END, \
                     visible_to = COALESCE($3, visible_to) \
                 WHERE id = $4 AND school_id = $5 \
                 RETURNING id, school_id, name, color, is_system, visible_to, created_at",
                &[&req.name, &req.color, &req.visible_to, &tag_id, &school_id],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(Self::row_to_tag(&row))
    }

    pub async fn delete_tag(&self, tag_id: Uuid, school_id: Uuid) -> ApiResult<bool> {
        let client = self.conn().await?;
        let n = client
            .execute(
                "DELETE FROM school_activity_tags WHERE id = $1 AND school_id = $2 AND is_system = FALSE",
                &[&tag_id, &school_id],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(n > 0)
    }

    pub async fn count_activities_by_tag(&self, tag_id: Uuid, school_id: Uuid) -> ApiResult<i64> {
        let client = self.conn().await?;
        let row = client
            .query_one(
                "SELECT COUNT(*) FROM school_activities WHERE tag_id = $1 AND school_id = $2",
                &[&tag_id, &school_id],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(row.get(0))
    }

    fn row_to_tag(row: &tokio_postgres::Row) -> SchoolActivityTag {
        SchoolActivityTag {
            id:         row.get("id"),
            school_id:  row.get("school_id"),
            name:       row.get("name"),
            color:      row.get("color"),
            is_system:  row.get("is_system"),
            visible_to: row.get("visible_to"),
            created_at: row.get("created_at"),
        }
    }

    // ── Activities ───────────────────────────────────────────────────────────

    pub async fn create_activity(
        &self,
        req: &CreateActivityRequest,
        created_by: Uuid,
        dates: Vec<NaiveDate>,
        group_id: Option<Uuid>,
        rule_json: Option<Value>,
    ) -> ApiResult<SchoolActivity> {
        let is_all_day = req.is_all_day.unwrap_or(true);

        if dates.len() > 1 {
            // Recurring: batch insert in a transaction
            let group = group_id.unwrap_or_else(Uuid::new_v4);
            let mut client = self.pool.get().await
                .map_err(|e| AppError::Database(format!("DB pool error: {e}")))?;
            let txn = client.transaction().await
                .map_err(|e| AppError::Database(e.to_string()))?;

            let mut first_id: Option<Uuid> = None;
            for date in &dates {
                let row = txn.query_one(
                    "INSERT INTO school_activities \
                     (school_id, tag_id, title, description, start_date, \
                      is_all_day, location, meeting_url, \
                      recurrence_group_id, recurrence_rule, created_by) \
                     VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11) \
                     RETURNING id",
                    &[
                        &req.school_id, &req.tag_id, &req.title, &req.description,
                        date,
                        &is_all_day, &req.location, &req.meeting_url,
                        &group, &rule_json,
                        &created_by,
                    ],
                ).await.map_err(|e| AppError::Database(e.to_string()))?;

                if first_id.is_none() {
                    first_id = Some(row.get(0));
                }
            }

            txn.commit().await.map_err(|e| AppError::Database(e.to_string()))?;

            let id = first_id.unwrap();
            return self.get_by_id(id).await?
                .ok_or_else(|| AppError::NotFound("Activity not found".into()));
        }

        // Non-recurring: single insert
        let start = dates.into_iter().next().unwrap_or(req.start_date);
        let client = self.conn().await?;
        let row = client
            .query_one(
                "INSERT INTO school_activities \
                 (school_id, tag_id, title, description, start_date, end_date, \
                  is_all_day, location, meeting_url, created_by) \
                 VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10) \
                 RETURNING id",
                &[
                    &req.school_id, &req.tag_id, &req.title, &req.description,
                    &start, &req.end_date,
                    &is_all_day, &req.location, &req.meeting_url, &created_by,
                ],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;

        let id: Uuid = row.get(0);
        self.get_by_id(id).await?.ok_or_else(|| AppError::NotFound("Activity not found".into()))
    }

    pub async fn list_activities(
        &self,
        school_id: Uuid,
        start_date: Option<NaiveDate>,
        end_date: Option<NaiveDate>,
        is_admin: bool,
        role_str: &str,
    ) -> ApiResult<Vec<SchoolActivity>> {
        let client = self.conn().await?;
        let role_str_s = role_str.to_string();
        let rows = client
            .query(
                "SELECT a.id, a.school_id, a.tag_id, t.name AS tag_name, t.color AS tag_color, \
                        a.title, a.description, a.start_date, a.end_date, \
                        a.start_time::text AS start_time, a.end_time::text AS end_time, \
                        a.is_all_day, a.location, a.meeting_url, \
                        a.recurrence_group_id, a.recurrence_rule, \
                        a.created_by, a.created_at, a.updated_at \
                 FROM school_activities a \
                 LEFT JOIN school_activity_tags t ON t.id = a.tag_id \
                 WHERE a.school_id = $1 \
                   AND ($4::bool OR (t.id IS NOT NULL AND t.visible_to @> ARRAY[$5::text])) \
                   AND ($2::date IS NULL OR a.start_date >= $2) \
                   AND ($3::date IS NULL OR a.start_date <= $3) \
                 ORDER BY a.start_date ASC, a.start_time ASC NULLS LAST",
                &[&school_id, &start_date, &end_date, &is_admin, &role_str_s],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(rows.iter().map(Self::row_to_activity).collect())
    }

    pub async fn get_by_id(&self, id: Uuid) -> ApiResult<Option<SchoolActivity>> {
        let client = self.conn().await?;
        let row = client
            .query_opt(
                "SELECT a.id, a.school_id, a.tag_id, t.name AS tag_name, t.color AS tag_color, \
                        a.title, a.description, a.start_date, a.end_date, \
                        a.start_time::text AS start_time, a.end_time::text AS end_time, \
                        a.is_all_day, a.location, a.meeting_url, \
                        a.recurrence_group_id, a.recurrence_rule, \
                        a.created_by, a.created_at, a.updated_at \
                 FROM school_activities a \
                 LEFT JOIN school_activity_tags t ON t.id = a.tag_id \
                 WHERE a.id = $1",
                &[&id],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(row.as_ref().map(Self::row_to_activity))
    }

    pub async fn update_activity(
        &self,
        id: Uuid,
        school_id: Uuid,
        req: &UpdateActivityRequest,
        scope: &str,
    ) -> ApiResult<SchoolActivity> {
        let client = self.conn().await?;

        if scope == "all" {
            // Update all non-date fields for every activity in the same recurrence group
            client
                .execute(
                    "UPDATE school_activities sa SET \
                        tag_id      = COALESCE($1, sa.tag_id), \
                        title       = COALESCE($2, sa.title), \
                        description = COALESCE($3, sa.description), \
                        is_all_day  = COALESCE($4, sa.is_all_day), \
                        location    = COALESCE($5, sa.location), \
                        meeting_url = $6, \
                        updated_at  = NOW() \
                     WHERE sa.school_id = $8 \
                       AND sa.recurrence_group_id = ( \
                           SELECT recurrence_group_id FROM school_activities \
                           WHERE id = $7 AND school_id = $8 AND recurrence_group_id IS NOT NULL \
                       )",
                    &[
                        &req.tag_id, &req.title, &req.description,
                        &req.is_all_day, &req.location, &req.meeting_url,
                        &id, &school_id,
                    ],
                )
                .await
                .map_err(|e| AppError::Database(e.to_string()))?;
        } else {
            client
                .execute(
                    "UPDATE school_activities SET \
                        tag_id      = COALESCE($1, tag_id), \
                        title       = COALESCE($2, title), \
                        description = COALESCE($3, description), \
                        start_date  = COALESCE($4, start_date), \
                        end_date    = COALESCE($5, end_date), \
                        is_all_day  = COALESCE($6, is_all_day), \
                        location    = COALESCE($7, location), \
                        meeting_url = $8, \
                        updated_at  = NOW() \
                     WHERE id = $9 AND school_id = $10",
                    &[
                        &req.tag_id, &req.title, &req.description,
                        &req.start_date, &req.end_date,
                        &req.is_all_day, &req.location, &req.meeting_url,
                        &id, &school_id,
                    ],
                )
                .await
                .map_err(|e| AppError::Database(e.to_string()))?;
        }

        self.get_by_id(id).await?.ok_or_else(|| AppError::NotFound("Activity not found".into()))
    }

    pub async fn delete_activity(&self, id: Uuid, school_id: Uuid, scope: &str) -> ApiResult<bool> {
        let client = self.conn().await?;

        if scope == "all" {
            let n = client
                .execute(
                    "DELETE FROM school_activities \
                     WHERE school_id = $2 \
                       AND recurrence_group_id = ( \
                           SELECT recurrence_group_id FROM school_activities \
                           WHERE id = $1 AND school_id = $2 AND recurrence_group_id IS NOT NULL \
                       )",
                    &[&id, &school_id],
                )
                .await
                .map_err(|e| AppError::Database(e.to_string()))?;
            if n > 0 {
                return Ok(true);
            }
            // Fall through: event had no group (non-recurring), delete by id
        }

        let n = client
            .execute(
                "DELETE FROM school_activities WHERE id = $1 AND school_id = $2",
                &[&id, &school_id],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(n > 0)
    }

    fn row_to_activity(row: &tokio_postgres::Row) -> SchoolActivity {
        SchoolActivity {
            id:                   row.get("id"),
            school_id:            row.get("school_id"),
            tag_id:               row.get("tag_id"),
            tag_name:             row.get("tag_name"),
            tag_color:            row.get("tag_color"),
            title:                row.get("title"),
            description:          row.get("description"),
            start_date:           row.get("start_date"),
            end_date:             row.get("end_date"),
            start_time:           row.get("start_time"),
            end_time:             row.get("end_time"),
            is_all_day:           row.get("is_all_day"),
            location:             row.get("location"),
            meeting_url:          row.get("meeting_url"),
            recurrence_group_id:  row.get("recurrence_group_id"),
            recurrence_rule:      row.get("recurrence_rule"),
            created_by:           row.get("created_by"),
            created_at:           row.get("created_at"),
            updated_at:           row.get("updated_at"),
        }
    }

    // ── Calendar tasks ───────────────────────────────────────────────────────

    pub async fn list_calendar_tasks(
        &self,
        school_id: Uuid,
        start_date: Option<NaiveDate>,
        end_date: Option<NaiveDate>,
    ) -> ApiResult<Vec<SchoolCalendarTask>> {
        let client = self.conn().await?;
        let rows = client
            .query(
                "SELECT id, school_id, title, description, due_date, priority, \
                        created_by, created_at, updated_at \
                 FROM school_calendar_tasks \
                 WHERE school_id = $1 \
                   AND ($2::date IS NULL OR due_date >= $2) \
                   AND ($3::date IS NULL OR due_date <= $3) \
                 ORDER BY due_date ASC",
                &[&school_id, &start_date, &end_date],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(rows.iter().map(Self::row_to_calendar_task).collect())
    }

    pub async fn create_calendar_task(
        &self,
        req: &CreateCalendarTaskRequest,
        created_by: Uuid,
    ) -> ApiResult<SchoolCalendarTask> {
        let priority = req.priority.as_deref().unwrap_or("none");
        let client = self.conn().await?;
        let row = client
            .query_one(
                "INSERT INTO school_calendar_tasks \
                 (school_id, title, description, due_date, priority, created_by) \
                 VALUES ($1, $2, $3, $4, $5, $6) \
                 RETURNING id, school_id, title, description, due_date, priority, \
                           created_by, created_at, updated_at",
                &[&req.school_id, &req.title, &req.description, &req.due_date, &priority, &created_by],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(Self::row_to_calendar_task(&row))
    }

    pub async fn update_calendar_task(
        &self,
        id: Uuid,
        school_id: Uuid,
        req: &UpdateCalendarTaskRequest,
    ) -> ApiResult<SchoolCalendarTask> {
        let client = self.conn().await?;
        let row = client
            .query_one(
                "UPDATE school_calendar_tasks SET \
                    title       = COALESCE($1, title), \
                    description = COALESCE($2, description), \
                    due_date    = COALESCE($3, due_date), \
                    priority    = COALESCE($4, priority), \
                    updated_at  = NOW() \
                 WHERE id = $5 AND school_id = $6 \
                 RETURNING id, school_id, title, description, due_date, priority, \
                           created_by, created_at, updated_at",
                &[&req.title, &req.description, &req.due_date, &req.priority, &id, &school_id],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(Self::row_to_calendar_task(&row))
    }

    pub async fn delete_calendar_task(&self, id: Uuid, school_id: Uuid) -> ApiResult<bool> {
        let client = self.conn().await?;
        let n = client
            .execute(
                "DELETE FROM school_calendar_tasks WHERE id = $1 AND school_id = $2",
                &[&id, &school_id],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(n > 0)
    }

    fn row_to_calendar_task(row: &tokio_postgres::Row) -> SchoolCalendarTask {
        SchoolCalendarTask {
            id:          row.get("id"),
            school_id:   row.get("school_id"),
            title:       row.get("title"),
            description: row.get("description"),
            due_date:    row.get("due_date"),
            priority:    row.get("priority"),
            created_by:  row.get("created_by"),
            created_at:  row.get("created_at"),
            updated_at:  row.get("updated_at"),
        }
    }
}
