use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const SYSTEM_TAGS: &[(&str, &str)] = &[
    ("Meeting",      "#1a73e8"),
    ("Holiday",      "#d50000"),
    ("Staff Leave",  "#f6bf26"),
    ("Training",     "#8e24aa"),
    ("Field Trip",   "#0b8043"),
    ("Parent Event", "#e67c73"),
    ("Birthday",     "#33b679"),
    ("Reminder",     "#039be5"),
    ("Other",        "#616161"),
];

#[derive(Debug, Clone, Serialize)]
pub struct SchoolActivityTag {
    pub id: Uuid,
    pub school_id: Uuid,
    pub name: String,
    pub color: String,
    pub is_system: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTagRequest {
    pub school_id: Uuid,
    pub name: String,
    pub color: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTagRequest {
    pub name: Option<String>,
    pub color: Option<String>,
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
    pub created_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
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
