use deadpool_postgres::Pool;
use uuid::Uuid;
use crate::models::employee::{Employee, EmployeeWithUser, SchoolMember, UpdateEmployeeRequest};
use crate::error::error_types::AppError;

#[derive(Clone)]
pub struct EmployeeDao {
    pool: Pool,
}

impl EmployeeDao {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }

    pub async fn create_employee(
        &self,
        user_id: Uuid,
        school_id: Uuid,
        phone: Option<&str>,
        address: Option<&str>,
        employee_type: Option<&str>,
        joined_on: Option<chrono::NaiveDate>,
    ) -> Result<Employee, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_one(
            "INSERT INTO employees (id, user_id, school_id, phone, address, employee_type, joined_on, is_active, created_at, updated_at)
             VALUES (gen_random_uuid(), $1, $2, $3, $4, $5, $6, true, NOW(), NOW())
             RETURNING id, user_id, school_id, phone, address, employee_type, joined_on, is_active, offer_status, created_at, updated_at",
            &[&user_id, &school_id, &phone, &address, &employee_type, &joined_on],
        ).await.map_err(|e| AppError::Database(format!("Failed to create employee: {}", e)))?;

        Ok(self.row_to_employee(&row))
    }

    pub async fn create_employee_pending_offer(
        &self,
        user_id: Uuid,
        school_id: Uuid,
        phone: Option<&str>,
        address: Option<&str>,
        employee_type: Option<&str>,
        joined_on: Option<chrono::NaiveDate>,
    ) -> Result<Employee, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_one(
            "INSERT INTO employees (id, user_id, school_id, phone, address, employee_type, joined_on, is_active, offer_status, created_at, updated_at)
             VALUES (gen_random_uuid(), $1, $2, $3, $4, $5, $6, false, 'pending_offer', NOW(), NOW())
             RETURNING id, user_id, school_id, phone, address, employee_type, joined_on, is_active, offer_status, created_at, updated_at",
            &[&user_id, &school_id, &phone, &address, &employee_type, &joined_on],
        ).await.map_err(|e| AppError::Database(format!("Failed to create employee (offer flow): {}", e)))?;

        Ok(self.row_to_employee(&row))
    }

    pub async fn set_offer_status(&self, employee_id: Uuid, school_id: Uuid, status: &str) -> Result<(), AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let n = client.execute(
            "UPDATE employees SET offer_status = $3, updated_at = NOW() WHERE id = $1 AND school_id = $2",
            &[&employee_id, &school_id, &status],
        ).await.map_err(|e| AppError::Database(format!("Failed to set offer_status: {}", e)))?;

        if n == 0 { return Err(AppError::NotFound("Employee not found".to_string())); }
        Ok(())
    }

    pub async fn activate_employee_offer_approved(&self, employee_id: Uuid, school_id: Uuid) -> Result<(), AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let n = client.execute(
            "UPDATE employees SET is_active = true, offer_status = 'active', updated_at = NOW() WHERE id = $1 AND school_id = $2",
            &[&employee_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to activate employee (offer approved): {}", e)))?;

        if n == 0 { return Err(AppError::NotFound("Employee not found".to_string())); }
        Ok(())
    }

    pub async fn create_employee_if_not_exists(
        &self,
        user_id: Uuid,
        school_id: Uuid,
    ) -> Result<(), AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        client.execute(
            "INSERT INTO employees (id, user_id, school_id, is_active, created_at, updated_at)
             VALUES (gen_random_uuid(), $1, $2, true, NOW(), NOW())
             ON CONFLICT (user_id, school_id) DO NOTHING",
            &[&user_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to create employee record: {}", e)))?;

        Ok(())
    }

    pub async fn get_employees_by_school(&self, school_id: Uuid) -> Result<Vec<EmployeeWithUser>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let rows = client.query(
            "SELECT e.id, e.user_id, e.school_id, u.first_name, u.last_name, u.email,
                    e.phone, e.address, e.employee_type, e.joined_on,
                    e.is_active, CASE WHEN au.raw_user_meta_data->>'password_set' = 'true' THEN true ELSE false END as is_verified,
                    e.offer_status, u.taptime_employee_id, u.taptime_pin, e.created_at,
                    ol.custom_fields AS offer_letter_custom_fields,
                    u.profile_pic_url
             FROM employees e
             JOIN users u ON e.user_id = u.id
             LEFT JOIN auth.users au ON au.id = u.id
             LEFT JOIN offer_letters ol ON ol.employee_id = e.id AND ol.school_id = e.school_id AND ol.is_current = TRUE
             WHERE e.school_id = $1 AND (e.is_active = true OR e.is_active IS NULL OR e.offer_status IS NOT NULL)
               AND (u.role IS NULL OR u.role NOT IN ('Admin', 'SuperAdmin'))
             ORDER BY u.first_name ASC",
            &[&school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch employees: {}", e)))?;

        Ok(rows.iter().map(|r| self.row_to_employee_with_user(r)).collect())
    }

    pub async fn get_employee_by_id(&self, employee_id: Uuid, school_id: Uuid) -> Result<Option<EmployeeWithUser>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT e.id, e.user_id, e.school_id, u.first_name, u.last_name, u.email,
                    e.phone, e.address, e.employee_type, e.joined_on,
                    e.is_active, CASE WHEN au.raw_user_meta_data->>'password_set' = 'true' THEN true ELSE false END as is_verified,
                    e.offer_status, u.taptime_employee_id, u.taptime_pin, e.created_at,
                    ol.custom_fields AS offer_letter_custom_fields,
                    u.profile_pic_url
             FROM employees e
             JOIN users u ON e.user_id = u.id
             LEFT JOIN auth.users au ON au.id = u.id
             LEFT JOIN offer_letters ol ON ol.employee_id = e.id AND ol.school_id = e.school_id AND ol.is_current = TRUE
             WHERE e.id = $1 AND e.school_id = $2",
            &[&employee_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch employee: {}", e)))?;

        Ok(row.map(|r| self.row_to_employee_with_user(&r)))
    }

    pub async fn get_employee_by_user_id(&self, user_id: Uuid, school_id: Uuid) -> Result<Option<Employee>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT id, user_id, school_id, phone, address, employee_type, joined_on, is_active, offer_status, created_at, updated_at
             FROM employees WHERE user_id = $1 AND school_id = $2",
            &[&user_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch employee by user_id: {}", e)))?;

        Ok(row.map(|r| self.row_to_employee(&r)))
    }

    pub async fn upsert_employee_fields_by_user_id(
        &self,
        user_id: Uuid,
        school_id: Uuid,
        address: Option<&str>,
        employee_type: Option<&str>,
        joined_on: Option<chrono::NaiveDate>,
    ) -> Result<(), AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        client.execute(
            "INSERT INTO employees (id, user_id, school_id, address, employee_type, joined_on, is_active, created_at, updated_at)
             VALUES (gen_random_uuid(), $1, $2, $3, $4, $5, TRUE, NOW(), NOW())
             ON CONFLICT (user_id, school_id) DO UPDATE SET
               address       = COALESCE(EXCLUDED.address, employees.address),
               employee_type = COALESCE(EXCLUDED.employee_type, employees.employee_type),
               joined_on     = COALESCE(EXCLUDED.joined_on, employees.joined_on),
               updated_at    = NOW()",
            &[&user_id, &school_id, &address, &employee_type, &joined_on],
        ).await.map_err(|e| AppError::Database(format!("Failed to upsert employee fields: {}", e)))?;

        Ok(())
    }

    pub async fn update_employee(&self, employee_id: Uuid, school_id: Uuid, req: &UpdateEmployeeRequest) -> Result<Employee, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_one(
            "UPDATE employees SET phone = COALESCE($3, phone), address = COALESCE($4, address),
             employee_type = COALESCE($5, employee_type), joined_on = COALESCE($6, joined_on), updated_at = NOW()
             WHERE id = $1 AND school_id = $2
             RETURNING id, user_id, school_id, phone, address, employee_type, joined_on, is_active, offer_status, created_at, updated_at",
            &[&employee_id, &school_id, &req.phone, &req.address, &req.employee_type, &req.joined_on],
        ).await.map_err(|e| AppError::Database(format!("Failed to update employee: {}", e)))?;

        Ok(self.row_to_employee(&row))
    }

    pub async fn deactivate_employee(&self, employee_id: Uuid, school_id: Uuid) -> Result<(), AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let n = client.execute(
            "UPDATE employees SET is_active = false, updated_at = NOW() WHERE id = $1 AND school_id = $2",
            &[&employee_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to deactivate employee: {}", e)))?;

        if n == 0 { return Err(AppError::NotFound("Employee not found".to_string())); }
        Ok(())
    }

    pub async fn get_employee_by_user_id_with_user(&self, user_id: Uuid, school_id: Uuid) -> Result<Option<EmployeeWithUser>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT e.id, e.user_id, e.school_id, u.first_name, u.last_name, u.email,
                    e.phone, e.address, e.employee_type, e.joined_on,
                    e.is_active, CASE WHEN au.raw_user_meta_data->>'password_set' = 'true' THEN true ELSE false END as is_verified,
                    e.offer_status, u.taptime_employee_id, u.taptime_pin, e.created_at,
                    u.profile_pic_url
             FROM employees e
             JOIN users u ON e.user_id = u.id
             LEFT JOIN auth.users au ON au.id = u.id
             WHERE e.user_id = $1 AND e.school_id = $2",
            &[&user_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch employee by user_id: {}", e)))?;

        Ok(row.map(|r| self.row_to_employee_with_user(&r)))
    }

    pub async fn get_employee_by_email_and_school(&self, email: &str, school_id: Uuid) -> Result<Option<Employee>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT e.id, e.user_id, e.school_id, e.phone, e.address, e.employee_type, e.joined_on, e.is_active, e.offer_status, e.created_at, e.updated_at
             FROM employees e
             JOIN users u ON e.user_id = u.id
             WHERE u.email = $1 AND e.school_id = $2
             LIMIT 1",
            &[&email, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch employee by email: {}", e)))?;

        Ok(row.map(|r| self.row_to_employee(&r)))
    }

    pub async fn activate_employee(&self, employee_id: Uuid, school_id: Uuid) -> Result<(), AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let n = client.execute(
            "UPDATE employees SET is_active = true, updated_at = NOW() WHERE id = $1 AND school_id = $2",
            &[&employee_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to activate employee: {}", e)))?;

        if n == 0 { return Err(AppError::NotFound("Employee not found".to_string())); }
        Ok(())
    }

    pub async fn get_school_members(&self, school_id: Uuid) -> Result<Vec<SchoolMember>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let rows = client.query(
            "SELECT u.id, u.first_name, u.last_name, u.email, 'Teacher'::text AS role, 'employee'::text AS member_type, u.profile_pic_url
             FROM employees e JOIN users u ON u.id = e.user_id
             WHERE e.school_id = $1 AND (e.is_active = true OR e.is_active IS NULL)
               AND u.role NOT IN ('Admin', 'SuperAdmin')
             UNION ALL
             SELECT u.id, u.first_name, u.last_name, u.email, u.role, 'admin'::text AS member_type, u.profile_pic_url
             FROM users u
             WHERE u.school_id = $1 AND u.role IN ('Admin', 'SuperAdmin') AND (u.is_active = true OR u.is_active IS NULL)
             UNION ALL
             SELECT u.id, u.first_name, u.last_name, u.email, 'Vendor'::text AS role, 'vendor'::text AS member_type, u.profile_pic_url
             FROM vendors v JOIN users u ON u.id = v.user_id
             WHERE v.school_id = $1 AND (v.is_active = true OR v.is_active IS NULL)
             ORDER BY first_name, last_name",
            &[&school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to get school members: {}", e)))?;

        Ok(rows.iter().map(|row| SchoolMember {
            id: row.get("id"),
            first_name: row.get("first_name"),
            last_name: row.get("last_name"),
            email: row.get("email"),
            role: row.get("role"),
            member_type: row.get("member_type"),
            profile_pic_url: row.try_get("profile_pic_url").ok().flatten(),
        }).collect())
    }

    fn row_to_employee(&self, row: &tokio_postgres::Row) -> Employee {
        Employee {
            id: row.get("id"),
            user_id: row.get("user_id"),
            school_id: row.get("school_id"),
            phone: row.get("phone"),
            address: row.get("address"),
            employee_type: row.get("employee_type"),
            joined_on: row.get("joined_on"),
            is_active: row.get("is_active"),
            offer_status: row.get("offer_status"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        }
    }

    fn row_to_employee_with_user(&self, row: &tokio_postgres::Row) -> EmployeeWithUser {
        EmployeeWithUser {
            id: row.get("id"),
            user_id: row.get("user_id"),
            school_id: row.get("school_id"),
            first_name: row.get("first_name"),
            last_name: row.get("last_name"),
            email: row.get("email"),
            phone: row.get("phone"),
            address: row.get("address"),
            employee_type: row.get("employee_type"),
            joined_on: row.get("joined_on"),
            is_active: row.get("is_active"),
            is_verified: row.get("is_verified"),
            offer_status: row.get("offer_status"),
            taptime_employee_id: row.get("taptime_employee_id"),
            taptime_pin: row.get("taptime_pin"),
            created_at: row.get("created_at"),
            offer_letter_custom_fields: row.try_get("offer_letter_custom_fields").unwrap_or(None),
            profile_pic_url: row.try_get("profile_pic_url").ok().flatten(),
        }
    }
}
