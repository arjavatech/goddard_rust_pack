use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

// Birthday last — rarely manually tagged; auto-generated from student profiles
pub const SYSTEM_TAGS: &[(&str, &str)] = &[
    ("Meeting",      "#1a73e8"),
    ("Holiday",      "#d50000"),
    ("Field Trip",   "#0b8043"),
    ("Parent Event", "#e67c73"),
    ("Staff Leave",  "#f6bf26"),
    ("Training",     "#8e24aa"),
    ("Reminder",     "#039be5"),
    ("Other",        "#616161"),
    ("Birthday",     "#33b679"),
];

#[derive(Debug, Clone, Serialize)]
pub struct SchoolActivityTag {
    pub id: Uuid,
    pub school_id: Uuid,
    pub name: String,
    pub color: String,
    pub is_system: bool,
    pub visible_to: Option<Vec<String>>,  // None = Admin/SuperAdmin only
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTagRequest {
    pub school_id: Uuid,
    pub name: String,
    pub color: String,
    pub visible_to: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTagRequest {
    pub name: Option<String>,
    pub color: Option<String>,
    pub visible_to: Option<Vec<String>>,
}

#[derive(Debug, Serialize)]
pub struct SchoolActivity {
    pub id: Uuid,
    pub school_id: Uuid,
    pub tag_id: Option<Uuid>,
    pub tag_name: Option<String>,
    pub tag_color: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub is_all_day: bool,
    pub location: Option<String>,
    pub meeting_url: Option<String>,
    pub recurrence_group_id: Option<Uuid>,
    pub recurrence_rule: Option<Value>,
    pub created_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct RecurrenceRule {
    pub r#type: String,          // "daily" | "weekly" | "monthly" | "yearly"
    pub interval: Option<i32>,
    pub days: Option<Vec<String>>, // ["MON", "TUE", ...] for weekly
    pub end_type: Option<String>,  // "never" | "date" | "count"
    pub end_date: Option<NaiveDate>,
    pub count: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct CreateActivityRequest {
    pub school_id: Uuid,
    pub tag_id: Option<Uuid>,
    pub title: String,
    pub description: Option<String>,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub is_all_day: Option<bool>,
    pub location: Option<String>,
    pub meeting_url: Option<String>,
    pub recurrence_rule: Option<RecurrenceRule>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateActivityRequest {
    pub tag_id: Option<Uuid>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub is_all_day: Option<bool>,
    pub location: Option<String>,
    pub meeting_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ActivityQuery {
    pub school_id: Uuid,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
}

// ── Calendar tasks (separate from project management tasks) ──────────────────

#[derive(Debug, Clone, Serialize)]
pub struct SchoolCalendarTask {
    pub id: Uuid,
    pub school_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub due_date: NaiveDate,
    pub priority: String,
    pub created_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateCalendarTaskRequest {
    pub school_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub due_date: NaiveDate,
    pub priority: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCalendarTaskRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub priority: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CalendarTaskQuery {
    pub school_id: Uuid,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
}
