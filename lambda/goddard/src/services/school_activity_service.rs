use std::sync::Arc;
use chrono::{Datelike, Duration, NaiveDate, Weekday};
use uuid::Uuid;

use crate::dao::school_activity_dao::SchoolActivityDao;
use crate::error::{ApiResult, AppError};
use crate::middleware::auth::AuthContext;
use crate::models::schema::UserRole;
use crate::models::school_activity::{
    ActivityQuery, CalendarTaskQuery, CreateActivityRequest, CreateCalendarTaskRequest,
    CreateTagRequest, RecurrenceRule, SchoolActivity, SchoolActivityTag, SchoolCalendarTask,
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
        let count = self.dao.count_activities_by_tag(tag_id, auth.school_id).await?;
        if count > 0 {
            return Err(AppError::Validation(
                "This category is in use and cannot be deleted".into(),
            ));
        }
        self.dao.delete_tag(tag_id, auth.school_id).await?;
        Ok(())
    }

    // ── Activities ───────────────────────────────────────────────────────────

    pub async fn list_activities(&self, auth: &AuthContext, query: ActivityQuery) -> ApiResult<Vec<SchoolActivity>> {
        let is_admin = Self::is_admin_or_superadmin(auth);
        let role_str = match auth.role {
            UserRole::Parent     => "parent",
            UserRole::Teacher    => "teacher",
            UserRole::Vendor     => "vendor",
            UserRole::Admin      => "admin",
            UserRole::SuperAdmin => "super_admin",
        };
        self.dao
            .list_activities(query.school_id, query.start_date, query.end_date, is_admin, role_str)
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

        let (dates, group_id, rule_json) = if let Some(ref rule) = req.recurrence_rule {
            let expanded = expand_recurrence(req.start_date, rule);
            if expanded.is_empty() {
                return Err(AppError::Validation("Recurrence rule produced no dates".into()));
            }
            let rule_val = serde_json::to_value(rule)
                .map_err(|e| AppError::Validation(e.to_string()))?;
            (expanded, Some(Uuid::new_v4()), Some(rule_val))
        } else {
            (vec![req.start_date], None, None)
        };

        self.dao.create_activity(&req, auth.user_id, dates, group_id, rule_json).await
    }

    pub async fn update_activity(
        &self,
        auth: &AuthContext,
        id: Uuid,
        req: UpdateActivityRequest,
        scope: &str,
    ) -> ApiResult<SchoolActivity> {
        Self::require_admin(auth)?;
        self.dao.update_activity(id, auth.school_id, &req, scope).await
    }

    pub async fn delete_activity(&self, auth: &AuthContext, id: Uuid, scope: &str) -> ApiResult<()> {
        Self::require_admin(auth)?;
        self.dao.delete_activity(id, auth.school_id, scope).await?;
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

// ── Recurrence expansion ──────────────────────────────────────────────────────

fn day_abbr_to_weekday(abbr: &str) -> Option<Weekday> {
    match abbr.to_uppercase().as_str() {
        "MON" => Some(Weekday::Mon),
        "TUE" => Some(Weekday::Tue),
        "WED" => Some(Weekday::Wed),
        "THU" => Some(Weekday::Thu),
        "FRI" => Some(Weekday::Fri),
        "SAT" => Some(Weekday::Sat),
        "SUN" => Some(Weekday::Sun),
        _ => None,
    }
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let next_first = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    };
    next_first
        .and_then(|d| d.pred_opt())
        .map(|d| d.day())
        .unwrap_or(28)
}

pub fn expand_recurrence(start: NaiveDate, rule: &RecurrenceRule) -> Vec<NaiveDate> {
    let interval = rule.interval.unwrap_or(1).max(1) as i64;
    let absolute_limit = start + Duration::days(730); // 2-year hard cap

    let (count_limit, date_limit) = match rule.end_type.as_deref() {
        Some("count") => (rule.count.unwrap_or(1).max(1).min(500) as usize, absolute_limit),
        Some("date")  => (500, rule.end_date.map(|d| d.min(absolute_limit)).unwrap_or(absolute_limit)),
        _             => (500, absolute_limit),
    };

    let mut dates: Vec<NaiveDate> = Vec::new();

    match rule.r#type.as_str() {
        "daily" => {
            let mut d = start;
            while d <= date_limit && dates.len() < count_limit {
                dates.push(d);
                d = d + Duration::days(interval);
            }
        }

        "weekly" => {
            let mut target_days: Vec<Weekday> = rule.days.as_ref()
                .map(|ds| ds.iter().filter_map(|s| day_abbr_to_weekday(s)).collect())
                .unwrap_or_default();
            if target_days.is_empty() {
                target_days = vec![start.weekday()];
            }
            target_days.sort_by_key(|wd| wd.num_days_from_monday());

            let mon_offset = start.weekday().num_days_from_monday() as i64;
            let mut week_mon = start - Duration::days(mon_offset);

            'outer: loop {
                for &wd in &target_days {
                    let d = week_mon + Duration::days(wd.num_days_from_monday() as i64);
                    if d < start { continue; }
                    if d > date_limit || dates.len() >= count_limit { break 'outer; }
                    dates.push(d);
                }
                week_mon = week_mon + Duration::weeks(interval);
            }
        }

        "monthly" => {
            let day = start.day();
            let mut year = start.year();
            let mut month = start.month();

            loop {
                let actual_day = day.min(days_in_month(year, month));
                if let Some(d) = NaiveDate::from_ymd_opt(year, month, actual_day) {
                    if d > date_limit || dates.len() >= count_limit { break; }
                    dates.push(d);
                }
                let total = year as i64 * 12 + (month as i64 - 1) + interval;
                year = (total / 12) as i32;
                month = (total % 12 + 1) as u32;
            }
        }

        "yearly" => {
            let mut year = start.year();
            let month = start.month();
            let day = start.day();

            loop {
                let actual_day = day.min(days_in_month(year, month));
                if let Some(d) = NaiveDate::from_ymd_opt(year, month, actual_day) {
                    if d > date_limit || dates.len() >= count_limit { break; }
                    dates.push(d);
                }
                year += interval as i32;
            }
        }

        _ => {
            dates.push(start);
        }
    }

    dates
}
