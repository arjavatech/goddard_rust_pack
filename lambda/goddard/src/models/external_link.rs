use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Clone)]
pub struct ExternalLinkCategory {
    pub id:            Uuid,
    pub school_id:     Uuid,
    pub name:          String,
    pub display_order: i32,
    pub created_at:    DateTime<Utc>,
    pub updated_at:    DateTime<Utc>,
}

#[derive(Debug, Serialize, Clone)]
pub struct ExternalLink {
    pub id:            Uuid,
    pub school_id:     Uuid,
    pub category_id:   Uuid,
    pub title:         String,
    pub url:           String,
    pub display_order: i32,
    pub created_at:    DateTime<Utc>,
    pub updated_at:    DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateCategoryRequest {
    pub school_id: Uuid,
    pub name:      String,
}

#[derive(Debug, Deserialize)]
pub struct CreateLinkRequest {
    pub school_id:   Uuid,
    pub category_id: Uuid,
    pub title:       String,
    pub url:         String,
}

#[derive(Debug, Deserialize)]
pub struct ReorderItem {
    pub id:            Uuid,
    pub display_order: i32,
}

#[derive(Debug, Deserialize)]
pub struct ReorderRequest {
    pub school_id: Uuid,
    pub items:     Vec<ReorderItem>,
}

#[derive(Debug, Deserialize)]
pub struct ExternalLinkQuery {
    pub school_id:   Uuid,
    pub category_id: Option<Uuid>,
}
