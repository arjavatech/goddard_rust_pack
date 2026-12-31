use std::sync::Arc;
use deadpool_postgres::Pool;
use uuid::Uuid;

use crate::error::{ApiResult, AppError};
use crate::models::external_link::{
    CreateCategoryRequest, CreateLinkRequest, ExternalLink, ExternalLinkCategory, ReorderItem,
};

pub struct ExternalLinkDao {
    pool: Arc<Pool>,
}

impl ExternalLinkDao {
    pub fn new(pool: Pool) -> Self {
        Self { pool: Arc::new(pool) }
    }

    async fn conn(&self) -> ApiResult<deadpool_postgres::Object> {
        self.pool
            .get()
            .await
            .map_err(|e| AppError::Database(format!("DB pool error: {e}")))
    }

    // ── Categories ────────────────────────────────────────────────────────────

    fn row_to_category(row: &tokio_postgres::Row) -> ExternalLinkCategory {
        ExternalLinkCategory {
            id:            row.get("id"),
            school_id:     row.get("school_id"),
            name:          row.get("name"),
            display_order: row.get("display_order"),
            created_at:    row.get("created_at"),
            updated_at:    row.get("updated_at"),
        }
    }

    pub async fn list_categories(&self, school_id: Uuid) -> ApiResult<Vec<ExternalLinkCategory>> {
        let client = self.conn().await?;
        let rows = client
            .query(
                "SELECT id, school_id, name, display_order, created_at, updated_at \
                 FROM external_link_categories \
                 WHERE school_id = $1 \
                 ORDER BY display_order ASC, created_at ASC",
                &[&school_id],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(rows.iter().map(Self::row_to_category).collect())
    }

    pub async fn create_category(
        &self,
        req: &CreateCategoryRequest,
        created_by: Uuid,
    ) -> ApiResult<ExternalLinkCategory> {
        let client = self.conn().await?;
        let row = client
            .query_one(
                "INSERT INTO external_link_categories \
                 (school_id, name, created_by) \
                 VALUES ($1, $2, $3) \
                 RETURNING id, school_id, name, display_order, created_at, updated_at",
                &[&req.school_id, &req.name, &created_by],
            )
            .await
            .map_err(|e| {
                if e.to_string().contains("unique") {
                    AppError::Conflict("A category with that name already exists".into())
                } else {
                    AppError::Database(e.to_string())
                }
            })?;
        Ok(Self::row_to_category(&row))
    }

    pub async fn delete_category(&self, id: Uuid, school_id: Uuid) -> ApiResult<bool> {
        let client = self.conn().await?;
        let n = client
            .execute(
                "DELETE FROM external_link_categories WHERE id = $1 AND school_id = $2",
                &[&id, &school_id],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(n > 0)
    }

    pub async fn reorder_categories(
        &self,
        school_id: Uuid,
        items: Vec<ReorderItem>,
    ) -> ApiResult<()> {
        let mut client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("DB pool error: {e}")))?;
        let txn = client.transaction().await
            .map_err(|e| AppError::Database(e.to_string()))?;
        for item in &items {
            txn.execute(
                "UPDATE external_link_categories \
                 SET display_order = $1, updated_at = NOW() \
                 WHERE id = $2 AND school_id = $3",
                &[&item.display_order, &item.id, &school_id],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        }
        txn.commit().await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    // ── Links ─────────────────────────────────────────────────────────────────

    fn row_to_link(row: &tokio_postgres::Row) -> ExternalLink {
        ExternalLink {
            id:            row.get("id"),
            school_id:     row.get("school_id"),
            category_id:   row.get("category_id"),
            title:         row.get("title"),
            url:           row.get("url"),
            display_order: row.get("display_order"),
            created_at:    row.get("created_at"),
            updated_at:    row.get("updated_at"),
        }
    }

    pub async fn list_links(
        &self,
        school_id: Uuid,
        category_id: Option<Uuid>,
    ) -> ApiResult<Vec<ExternalLink>> {
        let client = self.conn().await?;
        let rows = client
            .query(
                "SELECT id, school_id, category_id, title, url, display_order, created_at, updated_at \
                 FROM external_links \
                 WHERE school_id = $1 \
                   AND ($2::uuid IS NULL OR category_id = $2) \
                 ORDER BY display_order ASC, created_at ASC",
                &[&school_id, &category_id],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(rows.iter().map(Self::row_to_link).collect())
    }

    pub async fn create_link(
        &self,
        req: &CreateLinkRequest,
        created_by: Uuid,
    ) -> ApiResult<ExternalLink> {
        let client = self.conn().await?;
        let row = client
            .query_one(
                "INSERT INTO external_links \
                 (school_id, category_id, title, url, created_by) \
                 VALUES ($1, $2, $3, $4, $5) \
                 RETURNING id, school_id, category_id, title, url, display_order, created_at, updated_at",
                &[&req.school_id, &req.category_id, &req.title, &req.url, &created_by],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(Self::row_to_link(&row))
    }

    pub async fn delete_link(&self, id: Uuid, school_id: Uuid) -> ApiResult<bool> {
        let client = self.conn().await?;
        let n = client
            .execute(
                "DELETE FROM external_links WHERE id = $1 AND school_id = $2",
                &[&id, &school_id],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(n > 0)
    }

    pub async fn reorder_links(
        &self,
        school_id: Uuid,
        items: Vec<ReorderItem>,
    ) -> ApiResult<()> {
        let mut client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("DB pool error: {e}")))?;
        let txn = client.transaction().await
            .map_err(|e| AppError::Database(e.to_string()))?;
        for item in &items {
            txn.execute(
                "UPDATE external_links \
                 SET display_order = $1, updated_at = NOW() \
                 WHERE id = $2 AND school_id = $3",
                &[&item.display_order, &item.id, &school_id],
            )
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        }
        txn.commit().await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }
}
