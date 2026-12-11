use deadpool_postgres::Pool;
use uuid::Uuid;
use crate::models::vendor::{Vendor, VendorWithUser, VendorSchoolMember, UpdateVendorRequest};
use crate::error::error_types::AppError;

#[derive(Clone)]
pub struct VendorDao {
    pool: Pool,
}

impl VendorDao {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }

    pub async fn create_vendor(
        &self,
        user_id: Uuid,
        school_id: Uuid,
        phone: Option<&str>,
        address: Option<&str>,
        vendor_type: Option<&str>,
        joined_on: Option<chrono::NaiveDate>,
    ) -> Result<Vendor, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_one(
            "INSERT INTO vendors (id, user_id, school_id, phone, address, vendor_type, joined_on, is_active, created_at, updated_at)
             VALUES (gen_random_uuid(), $1, $2, $3, $4, $5, $6, true, NOW(), NOW())
             RETURNING id, user_id, school_id, phone, address, vendor_type, joined_on, is_active, offer_status, created_at, updated_at",
            &[&user_id, &school_id, &phone, &address, &vendor_type, &joined_on],
        ).await.map_err(|e| AppError::Database(format!("Failed to create vendor: {}", e)))?;

        Ok(self.row_to_vendor(&row))
    }

    pub async fn create_vendor_pending_offer(
        &self,
        user_id: Uuid,
        school_id: Uuid,
        phone: Option<&str>,
        address: Option<&str>,
        vendor_type: Option<&str>,
        joined_on: Option<chrono::NaiveDate>,
    ) -> Result<Vendor, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_one(
            "INSERT INTO vendors (id, user_id, school_id, phone, address, vendor_type, joined_on, is_active, offer_status, created_at, updated_at)
             VALUES (gen_random_uuid(), $1, $2, $3, $4, $5, $6, false, 'pending_offer', NOW(), NOW())
             RETURNING id, user_id, school_id, phone, address, vendor_type, joined_on, is_active, offer_status, created_at, updated_at",
            &[&user_id, &school_id, &phone, &address, &vendor_type, &joined_on],
        ).await.map_err(|e| AppError::Database(format!("Failed to create vendor (offer flow): {}", e)))?;

        Ok(self.row_to_vendor(&row))
    }

    pub async fn set_offer_status(&self, vendor_id: Uuid, school_id: Uuid, status: &str) -> Result<(), AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let n = client.execute(
            "UPDATE vendors SET offer_status = $3, updated_at = NOW() WHERE id = $1 AND school_id = $2",
            &[&vendor_id, &school_id, &status],
        ).await.map_err(|e| AppError::Database(format!("Failed to set offer_status: {}", e)))?;

        if n == 0 { return Err(AppError::NotFound("Vendor not found".to_string())); }
        Ok(())
    }

    pub async fn activate_vendor_offer_approved(&self, vendor_id: Uuid, school_id: Uuid) -> Result<(), AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let n = client.execute(
            "UPDATE vendors SET is_active = true, offer_status = 'active', updated_at = NOW() WHERE id = $1 AND school_id = $2",
            &[&vendor_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to activate vendor (offer approved): {}", e)))?;

        if n == 0 { return Err(AppError::NotFound("Vendor not found".to_string())); }
        Ok(())
    }

    pub async fn create_vendor_if_not_exists(
        &self,
        user_id: Uuid,
        school_id: Uuid,
    ) -> Result<(), AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        client.execute(
            "INSERT INTO vendors (id, user_id, school_id, is_active, created_at, updated_at)
             VALUES (gen_random_uuid(), $1, $2, true, NOW(), NOW())
             ON CONFLICT (user_id, school_id) DO NOTHING",
            &[&user_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to create vendor record: {}", e)))?;

        Ok(())
    }

    pub async fn get_vendors_by_school(&self, school_id: Uuid) -> Result<Vec<VendorWithUser>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let rows = client.query(
            "SELECT v.id, v.user_id, v.school_id, u.first_name, u.last_name, u.email,
                    v.phone, v.address, v.vendor_type, v.joined_on,
                    v.is_active, CASE WHEN au.raw_user_meta_data->>'password_set' = 'true' THEN true ELSE false END as is_verified,
                    v.offer_status, v.created_at,
                    ol.custom_fields AS offer_letter_custom_fields
             FROM vendors v
             JOIN users u ON v.user_id = u.id
             LEFT JOIN auth.users au ON au.id = u.id
             LEFT JOIN vendor_offer_letters ol ON ol.vendor_id = v.id AND ol.school_id = v.school_id AND ol.is_current = TRUE
             WHERE v.school_id = $1 AND (v.is_active = true OR v.is_active IS NULL OR v.offer_status IS NOT NULL)
               AND (u.role IS NULL OR u.role NOT IN ('Admin', 'SuperAdmin', 'Owner'))
             ORDER BY u.first_name ASC",
            &[&school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch vendors: {}", e)))?;

        Ok(rows.iter().map(|r| self.row_to_vendor_with_user(r)).collect())
    }

    pub async fn get_vendor_by_id(&self, vendor_id: Uuid, school_id: Uuid) -> Result<Option<VendorWithUser>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT v.id, v.user_id, v.school_id, u.first_name, u.last_name, u.email,
                    v.phone, v.address, v.vendor_type, v.joined_on,
                    v.is_active, CASE WHEN au.raw_user_meta_data->>'password_set' = 'true' THEN true ELSE false END as is_verified,
                    v.offer_status, v.created_at,
                    ol.custom_fields AS offer_letter_custom_fields
             FROM vendors v
             JOIN users u ON v.user_id = u.id
             LEFT JOIN auth.users au ON au.id = u.id
             LEFT JOIN vendor_offer_letters ol ON ol.vendor_id = v.id AND ol.school_id = v.school_id AND ol.is_current = TRUE
             WHERE v.id = $1 AND v.school_id = $2",
            &[&vendor_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch vendor: {}", e)))?;

        Ok(row.map(|r| self.row_to_vendor_with_user(&r)))
    }

    pub async fn get_vendor_by_user_id(&self, user_id: Uuid, school_id: Uuid) -> Result<Option<Vendor>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT id, user_id, school_id, phone, address, vendor_type, joined_on, is_active, offer_status, created_at, updated_at
             FROM vendors WHERE user_id = $1 AND school_id = $2",
            &[&user_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch vendor by user_id: {}", e)))?;

        Ok(row.map(|r| self.row_to_vendor(&r)))
    }

    pub async fn get_vendor_by_user_id_with_user(&self, user_id: Uuid, school_id: Uuid) -> Result<Option<VendorWithUser>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT v.id, v.user_id, v.school_id, u.first_name, u.last_name, u.email,
                    v.phone, v.address, v.vendor_type, v.joined_on,
                    v.is_active, CASE WHEN au.raw_user_meta_data->>'password_set' = 'true' THEN true ELSE false END as is_verified,
                    v.offer_status, v.created_at
             FROM vendors v
             JOIN users u ON v.user_id = u.id
             LEFT JOIN auth.users au ON au.id = u.id
             WHERE v.user_id = $1 AND v.school_id = $2",
            &[&user_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch vendor by user_id: {}", e)))?;

        Ok(row.map(|r| self.row_to_vendor_with_user_no_custom_fields(&r)))
    }

    pub async fn get_vendor_by_email_and_school(&self, email: &str, school_id: Uuid) -> Result<Option<Vendor>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT v.id, v.user_id, v.school_id, v.phone, v.address, v.vendor_type, v.joined_on, v.is_active, v.offer_status, v.created_at, v.updated_at
             FROM vendors v
             JOIN users u ON v.user_id = u.id
             WHERE u.email = $1 AND v.school_id = $2
             LIMIT 1",
            &[&email, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch vendor by email: {}", e)))?;

        Ok(row.map(|r| self.row_to_vendor(&r)))
    }

    pub async fn update_vendor(&self, vendor_id: Uuid, school_id: Uuid, req: &UpdateVendorRequest) -> Result<Vendor, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_one(
            "UPDATE vendors SET phone = COALESCE($3, phone), address = COALESCE($4, address),
             vendor_type = COALESCE($5, vendor_type), joined_on = COALESCE($6, joined_on), updated_at = NOW()
             WHERE id = $1 AND school_id = $2
             RETURNING id, user_id, school_id, phone, address, vendor_type, joined_on, is_active, offer_status, created_at, updated_at",
            &[&vendor_id, &school_id, &req.phone, &req.address, &req.vendor_type, &req.joined_on],
        ).await.map_err(|e| AppError::Database(format!("Failed to update vendor: {}", e)))?;

        Ok(self.row_to_vendor(&row))
    }

    pub async fn deactivate_vendor(&self, vendor_id: Uuid, school_id: Uuid) -> Result<(), AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let n = client.execute(
            "UPDATE vendors SET is_active = false, updated_at = NOW() WHERE id = $1 AND school_id = $2",
            &[&vendor_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to deactivate vendor: {}", e)))?;

        if n == 0 { return Err(AppError::NotFound("Vendor not found".to_string())); }
        Ok(())
    }

    pub async fn activate_vendor(&self, vendor_id: Uuid, school_id: Uuid) -> Result<(), AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let n = client.execute(
            "UPDATE vendors SET is_active = true, updated_at = NOW() WHERE id = $1 AND school_id = $2",
            &[&vendor_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to activate vendor: {}", e)))?;

        if n == 0 { return Err(AppError::NotFound("Vendor not found".to_string())); }
        Ok(())
    }

    pub async fn get_school_vendor_members(&self, school_id: Uuid) -> Result<Vec<VendorSchoolMember>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let rows = client.query(
            "SELECT v.id, u.first_name, u.last_name, u.email, 'vendor'::text AS member_type
             FROM vendors v JOIN users u ON u.id = v.user_id
             WHERE v.school_id = $1 AND (v.is_active = true OR v.is_active IS NULL)
               AND u.role = 'Vendor'
             UNION ALL
             SELECT u.id, u.first_name, u.last_name, u.email, 'admin'::text AS member_type
             FROM users u
             WHERE u.school_id = $1 AND u.role = 'Admin' AND (u.is_active = true OR u.is_active IS NULL)
             ORDER BY first_name, last_name",
            &[&school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to get school vendor members: {}", e)))?;

        Ok(rows.iter().map(|row| VendorSchoolMember {
            id: row.get("id"),
            first_name: row.get("first_name"),
            last_name: row.get("last_name"),
            email: row.get("email"),
            member_type: row.get("member_type"),
        }).collect())
    }

    fn row_to_vendor(&self, row: &tokio_postgres::Row) -> Vendor {
        Vendor {
            id: row.get("id"),
            user_id: row.get("user_id"),
            school_id: row.get("school_id"),
            phone: row.get("phone"),
            address: row.get("address"),
            vendor_type: row.get("vendor_type"),
            joined_on: row.get("joined_on"),
            is_active: row.get("is_active"),
            offer_status: row.get("offer_status"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        }
    }

    fn row_to_vendor_with_user(&self, row: &tokio_postgres::Row) -> VendorWithUser {
        VendorWithUser {
            id: row.get("id"),
            user_id: row.get("user_id"),
            school_id: row.get("school_id"),
            first_name: row.get("first_name"),
            last_name: row.get("last_name"),
            email: row.get("email"),
            phone: row.get("phone"),
            address: row.get("address"),
            vendor_type: row.get("vendor_type"),
            joined_on: row.get("joined_on"),
            is_active: row.get("is_active"),
            is_verified: row.get("is_verified"),
            offer_status: row.get("offer_status"),
            created_at: row.get("created_at"),
            offer_letter_custom_fields: row.try_get("offer_letter_custom_fields").unwrap_or(None),
        }
    }

    fn row_to_vendor_with_user_no_custom_fields(&self, row: &tokio_postgres::Row) -> VendorWithUser {
        VendorWithUser {
            id: row.get("id"),
            user_id: row.get("user_id"),
            school_id: row.get("school_id"),
            first_name: row.get("first_name"),
            last_name: row.get("last_name"),
            email: row.get("email"),
            phone: row.get("phone"),
            address: row.get("address"),
            vendor_type: row.get("vendor_type"),
            joined_on: row.get("joined_on"),
            is_active: row.get("is_active"),
            is_verified: row.get("is_verified"),
            offer_status: row.get("offer_status"),
            created_at: row.get("created_at"),
            offer_letter_custom_fields: None,
        }
    }
}
