use deadpool_postgres::Pool;
use uuid::Uuid;
use crate::models::employee::{EmployeeFormAssignment, EmployeeFormAssignmentWithTemplate, RevokeEmployeeFormAssignmentRequest, UpdateEmployeeFormMetadataRequest, ListEmployeeFormsByTemplateQuery, EmployeeFormAssignmentDetailItem};
use crate::models::form_review_queue::EmployeeFormReviewQueueItem;
use crate::models::vendor::VendorFormReviewQueueItem;
use crate::error::error_types::AppError;

#[derive(Clone)]
pub struct EmployeeFormAssignmentDao {
    pool: Pool,
}

impl EmployeeFormAssignmentDao {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }

    fn row_to_assignment(row: &tokio_postgres::Row) -> EmployeeFormAssignment {
        EmployeeFormAssignment {
            id: row.get("id"),
            school_id: row.get("school_id"),
            employee_id: row.try_get("employee_id").ok().flatten(),
            vendor_id: row.try_get("vendor_id").ok().flatten(),
            user_id: row.get("user_id"),
            employee_form_template_id: row.get("employee_form_template_id"),
            assignment_source: row.get("assignment_source"),
            status: row.get("status"),
            is_required: row.get("is_required"),
            assigned_by: row.get("assigned_by"),
            assigned_at: row.get("assigned_at"),
            approved_by: row.get("approved_by"),
            approved_on: row.get("approved_on"),
            notes: row.get("notes"),
            recent_edit_link: row.get("recent_edit_link"),
            recent_pdf_link: row.get("recent_pdf_link"),
            is_active: row.get("is_active"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            submission_source: row.try_get("submission_source").ok(),
            manual_pdf_storage_key: row.try_get("manual_pdf_storage_key").ok().flatten(),
            manual_pdf_file_name: row.try_get("manual_pdf_file_name").ok().flatten(),
            manual_pdf_content_type: row.try_get("manual_pdf_content_type").ok().flatten(),
            manual_pdf_file_size_bytes: row.try_get("manual_pdf_file_size_bytes").ok().flatten(),
            manual_pdf_uploaded_at: row.try_get("manual_pdf_uploaded_at").ok().flatten(),
            manual_pdf_uploaded_by: row.try_get("manual_pdf_uploaded_by").ok().flatten(),
            approved_form_name: row.try_get("approved_form_name").ok().flatten(),
        }
    }

    fn row_to_assignment_with_template(row: &tokio_postgres::Row) -> EmployeeFormAssignmentWithTemplate {
        EmployeeFormAssignmentWithTemplate {
            id: row.get("id"),
            school_id: row.get("school_id"),
            employee_id: row.try_get("employee_id").ok().flatten(),
            vendor_id: row.try_get("vendor_id").ok().flatten(),
            user_id: row.get("user_id"),
            employee_form_template_id: row.get("employee_form_template_id"),
            form_name: row.get("form_name"),
            fillout_form_id: row.get("fillout_form_id"),
            due_date: row.get("due_date"),
            assignment_source: row.get("assignment_source"),
            status: row.get("status"),
            is_required: row.get("is_required"),
            assigned_by: row.get("assigned_by"),
            assigned_at: row.get("assigned_at"),
            approved_by: row.get("approved_by"),
            approved_on: row.get("approved_on"),
            notes: row.get("notes"),
            recent_edit_link: row.get("recent_edit_link"),
            recent_pdf_link: row.get("recent_pdf_link"),
            employee_first_name: row.get("employee_first_name"),
            employee_last_name: row.get("employee_last_name"),
            employee_email: row.try_get("employee_email").ok().flatten(),
            submission_source: row.try_get("submission_source").ok(),
            manual_pdf_storage_key: row.try_get("manual_pdf_storage_key").ok().flatten(),
            manual_pdf_file_name: row.try_get("manual_pdf_file_name").ok().flatten(),
            manual_pdf_content_type: row.try_get("manual_pdf_content_type").ok().flatten(),
            manual_pdf_file_size_bytes: row.try_get("manual_pdf_file_size_bytes").ok().flatten(),
            manual_pdf_uploaded_at: row.try_get("manual_pdf_uploaded_at").ok().flatten(),
            manual_pdf_uploaded_by: row.try_get("manual_pdf_uploaded_by").ok().flatten(),
            approved_form_name: row.try_get("approved_form_name").ok().flatten(),
            user_role: row.try_get("user_role").ok().flatten(),
            is_secure: row.try_get("is_secure").unwrap_or(false),
        }
    }

    pub async fn create_assignment(
        &self,
        employee_id: Uuid,
        user_id: Uuid,
        school_id: Uuid,
        template_id: Uuid,
        assigned_by: Uuid,
        is_required: bool,
    ) -> Result<EmployeeFormAssignment, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_one(
            "INSERT INTO employee_form_assignments
             (id, school_id, employee_id, user_id, employee_form_template_id,
              assignment_source, status, is_required, assigned_by, assigned_at, is_active, is_secure, created_at, updated_at)
             SELECT gen_random_uuid(), $1, $2, $3, $4, 'manual', 'incomplete', $5, $6, NOW(), true,
                    (SELECT is_secure FROM employee_form_templates WHERE id=$4), NOW(), NOW()
             RETURNING id, school_id, employee_id, user_id, employee_form_template_id,
                       assignment_source, status, is_required, assigned_by, assigned_at,
                       approved_by, approved_on, notes, recent_edit_link, recent_pdf_link,
                       is_active, created_at, updated_at",
            &[&school_id, &employee_id, &user_id, &template_id, &is_required, &assigned_by],
        ).await.map_err(|e| AppError::Database(format!("Failed to create employee form assignment: {}", e)))?;

        Ok(Self::row_to_assignment(&row))
    }

    pub async fn assign_default_templates_to_employee(
        &self,
        school_id: Uuid,
        employee_id: Uuid,
        user_id: Uuid,
        templates: &[(Uuid, bool)], // (template_id, is_required)
    ) -> Result<(), AppError> {
        if templates.is_empty() {
            return Ok(());
        }
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;
        for (template_id, is_required) in templates {
            client.execute(
                "INSERT INTO employee_form_assignments
                 (id, school_id, employee_id, user_id, employee_form_template_id,
                  assignment_source, status, is_required, assigned_at, is_active, is_secure, created_at, updated_at)
                 SELECT gen_random_uuid(), $1, $2, $3, $4, 'school_default', 'incomplete', $5, NOW(), true,
                        (SELECT is_secure FROM employee_form_templates WHERE id=$4), NOW(), NOW()
                 ON CONFLICT (employee_id, employee_form_template_id) DO NOTHING",
                &[&school_id, &employee_id, &user_id, template_id, is_required],
            ).await.map_err(|e| AppError::Database(format!("Failed to auto-assign default employee form: {}", e)))?;
        }
        Ok(())
    }

    pub async fn create_admin_assignment(
        &self,
        admin_user_id: Uuid,
        school_id: Uuid,
        template_id: Uuid,
        assigned_by: Uuid,
        is_required: bool,
    ) -> Result<EmployeeFormAssignment, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let opt = client.query_opt(
            "INSERT INTO employee_form_assignments
             (id, school_id, employee_id, user_id, employee_form_template_id,
              assignment_source, status, is_required, assigned_by, assigned_at, is_active, is_secure, created_at, updated_at)
             SELECT gen_random_uuid(), $1, NULL, $2, $3, 'manual', 'incomplete', $4, $5, NOW(), true,
                    (SELECT is_secure FROM employee_form_templates WHERE id=$3), NOW(), NOW()
             WHERE NOT EXISTS (
                 SELECT 1 FROM employee_form_assignments a
                 WHERE a.school_id = $1
                   AND a.employee_form_template_id = $3
                   AND (a.is_active = true OR a.is_active IS NULL)
                   AND (
                       (a.user_id = $2 AND a.employee_id IS NULL)
                       OR EXISTS (
                           SELECT 1 FROM employees e
                           WHERE e.id = a.employee_id AND e.user_id = $2
                       )
                   )
             )
             ON CONFLICT DO NOTHING
             RETURNING id, school_id, employee_id, user_id, employee_form_template_id,
                       assignment_source, status, is_required, assigned_by, assigned_at,
                       approved_by, approved_on, notes, recent_edit_link, recent_pdf_link,
                       is_active, created_at, updated_at",
            &[&school_id, &admin_user_id, &template_id, &is_required, &assigned_by],
        ).await.map_err(|e| AppError::Database(format!("Failed to create admin form assignment: {}", e)))?;

        if let Some(row) = opt {
            return Ok(Self::row_to_assignment(&row));
        }

        // Conflict: admin already has this form assigned (via either path) — fetch and return existing
        let row = client.query_one(
            "SELECT a.id, a.school_id, a.employee_id, a.user_id, a.employee_form_template_id,
                    a.assignment_source, a.status, a.is_required, a.assigned_by, a.assigned_at,
                    a.approved_by, a.approved_on, a.notes, a.recent_edit_link, a.recent_pdf_link,
                    a.is_active, a.created_at, a.updated_at
             FROM employee_form_assignments a
             WHERE a.school_id = $3
               AND a.employee_form_template_id = $2
               AND (a.is_active = true OR a.is_active IS NULL)
               AND (
                   (a.user_id = $1 AND a.employee_id IS NULL)
                   OR EXISTS (SELECT 1 FROM employees e WHERE e.id = a.employee_id AND e.user_id = $1)
               )
             LIMIT 1",
            &[&admin_user_id, &template_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch existing admin form assignment: {}", e)))?;

        Ok(Self::row_to_assignment(&row))
    }

    pub async fn create_vendor_assignment(
        &self,
        vendor_id: Uuid,
        school_id: Uuid,
        template_id: Uuid,
        assigned_by: Uuid,
        is_required: bool,
    ) -> Result<EmployeeFormAssignment, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        // Look up vendor's user_id
        let vendor_row = client.query_opt(
            "SELECT v.user_id FROM vendors v WHERE v.id = $1 AND v.school_id = $2",
            &[&vendor_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to look up vendor: {}", e)))?
         .ok_or_else(|| AppError::NotFound("Vendor not found".to_string()))?;
        let user_id: Uuid = vendor_row.get("user_id");

        let opt = client.query_opt(
            "INSERT INTO employee_form_assignments
             (id, school_id, vendor_id, user_id, employee_form_template_id,
              assignment_source, status, is_required, assigned_by, assigned_at, is_active, is_secure, created_at, updated_at)
             SELECT gen_random_uuid(), $1, $2, $3, $4, 'manual', 'incomplete', $5, $6, NOW(), true,
                    (SELECT is_secure FROM employee_form_templates WHERE id=$4), NOW(), NOW()
             WHERE NOT EXISTS (
                 SELECT 1 FROM employee_form_assignments
                 WHERE school_id = $1 AND vendor_id = $2 AND employee_form_template_id = $4
                   AND (is_active = true OR is_active IS NULL)
             )
             ON CONFLICT DO NOTHING
             RETURNING id, school_id, employee_id, user_id, employee_form_template_id,
                       assignment_source, status, is_required, assigned_by, assigned_at,
                       approved_by, approved_on, notes, recent_edit_link, recent_pdf_link,
                       is_active, created_at, updated_at",
            &[&school_id, &vendor_id, &user_id, &template_id, &is_required, &assigned_by],
        ).await.map_err(|e| AppError::Database(format!("Failed to create vendor form assignment: {}", e)))?;

        if let Some(row) = opt {
            return Ok(Self::row_to_assignment(&row));
        }

        // Already assigned — return existing
        let row = client.query_one(
            "SELECT id, school_id, employee_id, user_id, employee_form_template_id,
                    assignment_source, status, is_required, assigned_by, assigned_at,
                    approved_by, approved_on, notes, recent_edit_link, recent_pdf_link,
                    is_active, created_at, updated_at
             FROM employee_form_assignments
             WHERE school_id = $1 AND vendor_id = $2 AND employee_form_template_id = $3
               AND (is_active = true OR is_active IS NULL)
             LIMIT 1",
            &[&school_id, &vendor_id, &template_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch existing vendor form assignment: {}", e)))?;

        Ok(Self::row_to_assignment(&row))
    }

    /// Fetch all active form assignments for a given user (works for both employees and admins).
    pub async fn get_assignments_by_user_id(&self, user_id: Uuid) -> Result<Vec<EmployeeFormAssignmentWithTemplate>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let rows = client.query(
            "SELECT a.id, a.school_id, a.employee_id, a.user_id, a.employee_form_template_id,
                    t.form_name, t.fillout_form_id, t.due_date,
                    a.assignment_source, a.status, a.is_required, a.assigned_by, a.assigned_at,
                    a.approved_by, a.approved_on, a.notes, a.recent_edit_link, a.recent_pdf_link,
                    u.first_name as employee_first_name, u.last_name as employee_last_name,
                    a.submission_source, a.manual_pdf_storage_key, a.manual_pdf_file_name,
                    a.manual_pdf_content_type, a.manual_pdf_file_size_bytes, a.manual_pdf_uploaded_at, a.manual_pdf_uploaded_by,
                    a.approved_form_name, a.is_secure
             FROM employee_form_assignments a
             JOIN employee_form_templates t ON a.employee_form_template_id = t.id
             JOIN users u ON a.user_id = u.id
             WHERE a.user_id = $1 AND (a.is_active = true OR a.is_active IS NULL)
             ORDER BY a.assigned_at DESC",
            &[&user_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch assignments by user: {}", e)))?;

        Ok(rows.iter().map(Self::row_to_assignment_with_template).collect())
    }

    pub async fn assign_template_to_school_employees(
        &self,
        school_id: Uuid,
        template_id: Uuid,
        assigned_by: Uuid,
        is_required: bool,
    ) -> Result<(i64, i64, i64), AppError> {
        let mut client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;
        let transaction = client.transaction().await
            .map_err(|e| AppError::Database(format!("Failed to start transaction: {}", e)))?;

        let total_row = transaction.query_one(
            "SELECT COUNT(*) FROM employees e JOIN users u ON u.id = e.user_id WHERE e.school_id = $1 AND (e.is_active = true OR e.is_active IS NULL) AND u.role NOT IN ('Admin', 'Owner', 'SuperAdmin')",
            &[&school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to count active employees: {}", e)))?;
        let total_active_employees: i64 = total_row.get(0);

        let total_admin_row = transaction.query_one(
            "SELECT COUNT(*) FROM users WHERE school_id = $1 AND role IN ('Admin', 'Owner', 'SuperAdmin') AND COALESCE(is_active, true) = true",
            &[&school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to count active admins: {}", e)))?;
        let total_active_admins: i64 = total_admin_row.get(0);
        let total_active_staff: i64 = total_active_employees + total_active_admins;

        let assigned_row = transaction.query_one(
            "SELECT COUNT(DISTINCT e.id)
             FROM employees e
             JOIN users u ON u.id = e.user_id
             JOIN employee_form_assignments a ON a.employee_id = e.id
             WHERE e.school_id = $1
               AND u.role NOT IN ('Admin', 'Owner', 'SuperAdmin')
               AND a.employee_form_template_id = $2
               AND (e.is_active = true OR e.is_active IS NULL)
               AND (a.is_active = true OR a.is_active IS NULL)",
            &[&school_id, &template_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to count existing employee assignments: {}", e)))?;
        let employees_already_assigned: i64 = assigned_row.get(0);

        let admin_assigned_row = transaction.query_one(
            "SELECT COUNT(DISTINCT u.id)
             FROM users u
             WHERE u.school_id = $1
               AND u.role IN ('Admin', 'Owner', 'SuperAdmin')
               AND COALESCE(u.is_active, true) = true
               AND EXISTS (
                   SELECT 1 FROM employee_form_assignments a
                   WHERE a.school_id = $1
                     AND a.employee_form_template_id = $2
                     AND (a.is_active = true OR a.is_active IS NULL)
                     AND (
                         (a.user_id = u.id AND a.employee_id IS NULL)
                         OR EXISTS (SELECT 1 FROM employees e WHERE e.id = a.employee_id AND e.user_id = u.id)
                     )
               )",
            &[&school_id, &template_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to count assigned admins: {}", e)))?;
        let admins_already_assigned: i64 = admin_assigned_row.get(0);
        let already_assigned: i64 = employees_already_assigned + admins_already_assigned;

        let rows = transaction.query(
            "INSERT INTO employee_form_assignments
             (id, school_id, employee_id, user_id, employee_form_template_id,
              assignment_source, status, is_required, assigned_by, assigned_at, is_active, is_secure, created_at, updated_at)
             SELECT gen_random_uuid(), e.school_id, e.id, e.user_id, $2,
                    'school_default', 'incomplete', $3, $4, NOW(), true,
                    (SELECT is_secure FROM employee_form_templates WHERE id=$2), NOW(), NOW()
             FROM employees e
             JOIN users u ON u.id = e.user_id
             WHERE e.school_id = $1
               AND (e.is_active = true OR e.is_active IS NULL)
               AND u.role NOT IN ('Admin', 'Owner', 'SuperAdmin')
               AND NOT EXISTS (
                   SELECT 1 FROM employee_form_assignments a
                   WHERE a.employee_id = e.id
                     AND a.employee_form_template_id = $2
                     AND (a.is_active = true OR a.is_active IS NULL)
               )
             ON CONFLICT (employee_id, employee_form_template_id) DO NOTHING
             RETURNING id",
            &[&school_id, &template_id, &is_required, &assigned_by],
        ).await.map_err(|e| AppError::Database(format!("Failed to assign form to employees: {}", e)))?;

        let newly_assigned_employees = rows.len() as i64;

        // Also assign all active admins in the school atomically in the same transaction
        let admin_rows = transaction.query(
            "INSERT INTO employee_form_assignments
             (id, school_id, employee_id, user_id, employee_form_template_id,
              assignment_source, status, is_required, assigned_by, assigned_at, is_active, is_secure, created_at, updated_at)
             SELECT gen_random_uuid(), $1, NULL, u.id, $2,
                    'school_default', 'incomplete', $3, $4, NOW(), true,
                    (SELECT is_secure FROM employee_form_templates WHERE id=$2), NOW(), NOW()
             FROM users u
             WHERE u.school_id = $1
               AND u.role IN ('Admin', 'Owner', 'SuperAdmin')
               AND COALESCE(u.is_active, true) = true
               AND NOT EXISTS (
                   SELECT 1 FROM employee_form_assignments a
                   WHERE a.school_id = $1
                     AND a.employee_form_template_id = $2
                     AND (a.is_active = true OR a.is_active IS NULL)
                     AND (
                         (a.user_id = u.id AND a.employee_id IS NULL)
                         OR EXISTS (
                             SELECT 1 FROM employees e
                             WHERE e.id = a.employee_id AND e.user_id = u.id
                         )
                     )
               )
             ON CONFLICT DO NOTHING
             RETURNING id",
            &[&school_id, &template_id, &is_required, &assigned_by],
        ).await.map_err(|e| AppError::Database(format!("Failed to assign form to admins: {}", e)))?;

        let newly_assigned = newly_assigned_employees + admin_rows.len() as i64;
        transaction.commit().await
            .map_err(|e| AppError::Database(format!("Failed to commit employee form assignments: {}", e)))?;

        Ok((total_active_staff, already_assigned, newly_assigned))
    }

    pub async fn get_assignments_by_employee(&self, employee_id: Uuid) -> Result<Vec<EmployeeFormAssignmentWithTemplate>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let rows = client.query(
            "SELECT a.id, a.school_id, a.employee_id, a.user_id, a.employee_form_template_id,
                    t.form_name, t.fillout_form_id, t.due_date,
                    a.assignment_source, a.status, a.is_required, a.assigned_by, a.assigned_at,
                    a.approved_by, a.approved_on, a.notes, a.recent_edit_link, a.recent_pdf_link,
                    u.first_name as employee_first_name, u.last_name as employee_last_name,
                    a.submission_source, a.manual_pdf_storage_key, a.manual_pdf_file_name,
                    a.manual_pdf_content_type, a.manual_pdf_file_size_bytes, a.manual_pdf_uploaded_at, a.manual_pdf_uploaded_by,
                    a.approved_form_name, a.is_secure
             FROM employee_form_assignments a
             JOIN employee_form_templates t ON a.employee_form_template_id = t.id
             JOIN users u ON a.user_id = u.id
             WHERE a.employee_id = $1 AND (a.is_active = true OR a.is_active IS NULL)
             ORDER BY a.assigned_at DESC",
            &[&employee_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch assignments by employee: {}", e)))?;

        Ok(rows.iter().map(Self::row_to_assignment_with_template).collect())
    }

    pub async fn get_assignments_by_school(&self, school_id: Uuid, is_elevated: bool) -> Result<Vec<EmployeeFormAssignmentWithTemplate>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let rows = client.query(
            "SELECT a.id, a.school_id, a.employee_id, a.user_id, a.employee_form_template_id,
                    t.form_name, t.fillout_form_id, t.due_date, a.is_secure,
                    a.assignment_source, a.status, a.is_required, a.assigned_by, a.assigned_at,
                    a.approved_by, a.approved_on, a.notes, a.recent_edit_link, a.recent_pdf_link,
                    u.first_name as employee_first_name, u.last_name as employee_last_name,
                    u.email as employee_email,
                    a.vendor_id, u.role AS user_role,
                    a.submission_source, a.manual_pdf_storage_key, a.manual_pdf_file_name,
                    a.manual_pdf_content_type, a.manual_pdf_file_size_bytes, a.manual_pdf_uploaded_at, a.manual_pdf_uploaded_by,
                    a.approved_form_name
             FROM employee_form_assignments a
             JOIN employee_form_templates t ON a.employee_form_template_id = t.id
             JOIN users u ON a.user_id = u.id
             WHERE a.school_id = $1 AND (a.is_active = true OR a.is_active IS NULL)
               AND (a.is_secure = false OR $2 = true)
             ORDER BY a.assigned_at DESC",
            &[&school_id, &is_elevated],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch assignments by school: {}", e)))?;

        Ok(rows.iter().map(Self::row_to_assignment_with_template).collect())
    }

    pub async fn get_review_queue(&self, school_id: Uuid, is_elevated: bool) -> Result<Vec<EmployeeFormReviewQueueItem>, AppError> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;
        let rows = client.query(
            r#"
            SELECT a.id AS assignment_id, a.school_id, a.employee_id, a.employee_form_template_id AS form_template_id,
                   t.form_name, t.fillout_form_id, a.is_secure, a.status,
                   COALESCE(s.submitted_at, a.updated_at, a.assigned_at) AS submitted_at,
                   COALESCE(s.edit_link, a.recent_edit_link) AS recent_edit_link,
                   COALESCE(s.pdf_link, a.recent_pdf_link) AS recent_pdf_link,
                   u.first_name AS employee_first_name, u.last_name AS employee_last_name, u.email AS employee_email,
                   a.submission_source, a.manual_pdf_uploaded_at, u.role AS user_role
            FROM employee_form_assignments a
            JOIN employee_form_templates t ON t.id = a.employee_form_template_id
            JOIN users u ON u.id = a.user_id
            LEFT JOIN LATERAL (
                SELECT submitted_at, edit_link, pdf_link
                FROM employee_form_submissions
                WHERE employee_form_assignment_id = a.id
                  AND (is_active = true OR is_active IS NULL)
                ORDER BY submitted_at DESC
                LIMIT 1
            ) s ON true
            WHERE a.school_id = $1
              AND a.status IN ('in_progress', 'manually_uploaded')
              AND (a.is_active = true OR a.is_active IS NULL)
              AND (a.is_secure = false OR $2 = true)
            ORDER BY COALESCE(s.submitted_at, a.updated_at, a.assigned_at) DESC
            "#,
            &[&school_id, &is_elevated],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch employee review queue: {}", e)))?;
        Ok(rows.into_iter().map(|row| EmployeeFormReviewQueueItem {
            assignment_id: row.get("assignment_id"), school_id: row.get("school_id"), employee_id: row.get::<_, Option<Uuid>>("employee_id"),
            form_template_id: row.get("form_template_id"), form_name: row.get("form_name"), fillout_form_id: row.get("fillout_form_id"),
            is_secure: row.try_get("is_secure").unwrap_or(false),
            status: row.get("status"), submitted_at: row.get("submitted_at"), recent_edit_link: row.get("recent_edit_link"),
            recent_pdf_link: row.get("recent_pdf_link"), employee_first_name: row.get("employee_first_name"),
            employee_last_name: row.get("employee_last_name"), employee_email: row.get("employee_email"),
            submission_source: row.try_get("submission_source").ok(),
            manual_pdf_uploaded_at: row.try_get("manual_pdf_uploaded_at").ok(),
            assignee_type: { let r: String = row.get("user_role"); match r.as_str() { "Admin" => "admin", "SuperAdmin" => "super_admin", "Owner" => "owner", "Vendor" => "vendor", _ => "employee" }.to_string() },
        }).collect())
    }

    pub async fn update_assignment_status(
        &self,
        assignment_id: Uuid,
        status: &str,
        edit_link: Option<&str>,
        pdf_link: Option<&str>,
    ) -> Result<(), AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        // Always reset manual_pdf_* fields — a new digital submission supersedes any prior manual upload.
        client.execute(
            "UPDATE employee_form_assignments
             SET status = $2, recent_edit_link = COALESCE($3, recent_edit_link),
                 recent_pdf_link = COALESCE($4, recent_pdf_link),
                 submission_source = 'digital',
                 manual_pdf_storage_key = NULL,
                 manual_pdf_file_name = NULL,
                 manual_pdf_content_type = NULL,
                 manual_pdf_file_size_bytes = NULL,
                 manual_pdf_uploaded_at = NULL,
                 manual_pdf_uploaded_by = NULL,
                 updated_at = NOW()
             WHERE id = $1",
            &[&assignment_id, &status, &edit_link, &pdf_link],
        ).await.map_err(|e| AppError::Database(format!("Failed to update assignment status: {}", e)))?;

        Ok(())
    }

    pub async fn review_assignment(
        &self,
        assignment_id: Uuid,
        school_id: Uuid,
        status: &str,
        approved_by: Uuid,
        notes: Option<&str>,
        approved_form_name: Option<&str>,
    ) -> Result<EmployeeFormAssignment, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let rows = client.query(
            "UPDATE employee_form_assignments
             SET status = $3, approved_by = $4, approved_on = NOW(), notes = $5,
                 approved_form_name = COALESCE($6, approved_form_name), updated_at = NOW()
             WHERE id = $1 AND school_id = $2
             RETURNING id, school_id, employee_id, user_id, employee_form_template_id,
                       assignment_source, status, is_required, assigned_by, assigned_at,
                       approved_by, approved_on, notes, recent_edit_link, recent_pdf_link,
                       is_active, created_at, updated_at, approved_form_name",
            &[&assignment_id, &school_id, &status, &approved_by, &notes, &approved_form_name],
        ).await.map_err(|e| AppError::Database(format!("Failed to review assignment: {}", e)))?;

        if rows.is_empty() {
            return Err(AppError::NotFound("Employee form assignment not found".to_string()));
        }
        Ok(Self::row_to_assignment(&rows[0]))
    }

    pub async fn bulk_review_employee_form_assignments(
        &self,
        request: &crate::models::employee::BulkReviewEmployeeFormAssignmentRequest,
        approved_by: uuid::Uuid,
    ) -> Result<u64, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;
        let now = chrono::Utc::now().naive_utc();

        let sql_approve =
            "UPDATE employee_form_assignments \
             SET status=$1, notes=$2, approved_by=$3, approved_on=$4, updated_at=$4, \
                 approved_form_name=\
                     (SELECT eft.form_name FROM employee_form_templates eft \
                      WHERE eft.id=employee_form_assignments.employee_form_template_id LIMIT 1) \
                     || ' - ' \
                     || COALESCE(\
                         (SELECT u.first_name || ' ' || u.last_name FROM users u \
                          WHERE u.id=employee_form_assignments.user_id LIMIT 1), \
                         'Unknown'\
                     ) \
             WHERE id=ANY($5) AND school_id=$6 AND status <> 'incomplete'";

        let sql_reject =
            "UPDATE employee_form_assignments \
             SET status=$1, notes=$2, approved_by=$3, approved_on=$4, updated_at=$4 \
             WHERE id=ANY($5) AND school_id=$6 AND status <> 'incomplete'";

        let sql = if request.status == "approved" { sql_approve } else { sql_reject };
        let n = client.execute(sql,
            &[&request.status, &request.notes, &approved_by, &now,
              &request.assignment_ids, &request.school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to bulk review: {}", e)))?;

        Ok(n)
    }

    pub async fn get_assignment_details(&self, assignment_id: Uuid) -> Result<Option<(Uuid, Option<Uuid>, Option<Uuid>, Uuid)>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT school_id, employee_id, vendor_id, employee_form_template_id
             FROM employee_form_assignments WHERE id = $1 LIMIT 1",
            &[&assignment_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to get assignment details: {}", e)))?;

        Ok(row.map(|r| (r.get("school_id"), r.get::<_, Option<Uuid>>("employee_id"), r.get::<_, Option<Uuid>>("vendor_id"), r.get("employee_form_template_id"))))
    }

    pub async fn revoke_assignment(&self, req: &RevokeEmployeeFormAssignmentRequest) -> Result<EmployeeFormAssignment, AppError> {
        let target = req.target_status.as_deref().unwrap_or("in_progress");
        if !matches!(target, "in_progress" | "rejected") {
            return Err(AppError::Validation("target_status must be in_progress or rejected".into()));
        }
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;
        let rows = client.query(
            "UPDATE employee_form_assignments
             SET status=$2, notes=$3, approved_by=NULL, approved_on=NULL, updated_at=NOW()
             WHERE id=$1
             RETURNING id, school_id, employee_id, user_id, employee_form_template_id,
                       assignment_source, status, is_required, assigned_by, assigned_at,
                       approved_by, approved_on, notes, recent_edit_link, recent_pdf_link,
                       is_active, created_at, updated_at, submission_source, manual_pdf_storage_key,
                       manual_pdf_file_name, manual_pdf_content_type, manual_pdf_file_size_bytes,
                       manual_pdf_uploaded_at, manual_pdf_uploaded_by, approved_form_name",
            &[&req.assignment_id, &target, &req.notes],
        ).await.map_err(|e| AppError::Database(format!("Failed to revoke assignment: {}", e)))?;
        if rows.is_empty() { return Err(AppError::NotFound("Employee form assignment not found".into())); }
        Ok(Self::row_to_assignment(&rows[0]))
    }

    pub async fn update_approved_metadata(&self, id: Uuid, school_id: Uuid, req: &UpdateEmployeeFormMetadataRequest) -> Result<EmployeeFormAssignment, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;
        let rows = client.query(
            "UPDATE employee_form_assignments
             SET approved_form_name=COALESCE($3,approved_form_name), updated_at=NOW()
             WHERE id=$1 AND school_id=$2
             RETURNING id, school_id, employee_id, user_id, employee_form_template_id,
                       assignment_source, status, is_required, assigned_by, assigned_at,
                       approved_by, approved_on, notes, recent_edit_link, recent_pdf_link,
                       is_active, created_at, updated_at, submission_source, manual_pdf_storage_key,
                       manual_pdf_file_name, manual_pdf_content_type, manual_pdf_file_size_bytes,
                       manual_pdf_uploaded_at, manual_pdf_uploaded_by, approved_form_name",
            &[&id, &school_id, &req.approved_form_name],
        ).await.map_err(|e| AppError::Database(format!("Failed to update form metadata: {}", e)))?;
        if rows.is_empty() { return Err(AppError::NotFound("Employee form assignment not found".into())); }
        Ok(Self::row_to_assignment(&rows[0]))
    }

    pub async fn delete_assignment(&self, assignment_id: Uuid, school_id: Uuid) -> Result<(), AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let n = client.execute(
            "UPDATE employee_form_assignments SET is_active = false, updated_at = NOW() WHERE id = $1 AND school_id = $2",
            &[&assignment_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to delete assignment: {}", e)))?;

        if n == 0 { return Err(AppError::NotFound("Employee form assignment not found".to_string())); }
        Ok(())
    }

    pub async fn bulk_delete(
        &self,
        request: &crate::models::employee::BulkDeleteEmployeeFormAssignmentRequest,
    ) -> Result<u64, AppError> {
        let mut client = self.pool.get().await
            .map_err(|e| AppError::Database(e.to_string()))?;
        let transaction = client.transaction().await
            .map_err(|e| AppError::Database(format!("Failed to start transaction: {}", e)))?;

        transaction.execute(
            "DELETE FROM employee_form_submissions WHERE employee_form_assignment_id = ANY($1)",
            &[&request.assignment_ids],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        let n = transaction.execute(
            "DELETE FROM employee_form_assignments WHERE id = ANY($1) AND school_id = $2",
            &[&request.assignment_ids, &request.school_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        transaction.commit().await
            .map_err(|e| AppError::Database(format!("Failed to commit transaction: {}", e)))?;
        Ok(n)
    }

    pub async fn hard_delete(
        &self,
        assignment_id: Uuid,
        school_id: Uuid,
        revoked_by: Uuid,
        reason: &str,
    ) -> Result<(), AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;
        client.execute(
            "INSERT INTO employee_form_assignment_history \
             (original_id, school_id, employee_id, user_id, employee_form_template_id, \
              assignment_source, status, is_required, assigned_by, assigned_at, \
              approved_by, approved_on, notes, recent_edit_link, recent_pdf_link, \
              submission_source, manual_pdf_storage_key, manual_pdf_file_name, \
              approved_form_name, created_at, updated_at, revoked_by, revoke_reason) \
             SELECT id, school_id, employee_id, user_id, employee_form_template_id, \
                    assignment_source, status, is_required, assigned_by, assigned_at, \
                    approved_by, approved_on, notes, recent_edit_link, recent_pdf_link, \
                    submission_source, manual_pdf_storage_key, manual_pdf_file_name, \
                    approved_form_name, created_at, updated_at, $3, $4 \
             FROM employee_form_assignments WHERE id = $1 AND school_id = $2",
            &[&assignment_id, &school_id, &revoked_by, &reason],
        ).await.map_err(|e| AppError::Database(format!("Failed to copy assignment to history: {}", e)))?;
        let n = client.execute(
            "DELETE FROM employee_form_assignments WHERE id = $1 AND school_id = $2",
            &[&assignment_id, &school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to hard delete assignment: {}", e)))?;
        if n == 0 { return Err(AppError::NotFound("Employee form assignment not found".to_string())); }
        Ok(())
    }

    pub async fn complete_manual_pdf_upload(
        &self,
        assignment_id: Uuid,
        school_id: Uuid,
        storage_key: &str,
        file_name: &str,
        content_type: &str,
        file_size_bytes: i64,
        uploaded_by: &str,
        approved_by: Uuid,
        approved_form_name: Option<&str>,
    ) -> Result<EmployeeFormAssignment, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_one(
            r#"
            UPDATE employee_form_assignments
            SET status = 'approved',
                manual_pdf_storage_key = $3,
                manual_pdf_file_name = $4,
                manual_pdf_content_type = $5,
                manual_pdf_file_size_bytes = $6,
                manual_pdf_uploaded_at = NOW(),
                manual_pdf_uploaded_by = $7,
                submission_source = 'manual_upload',
                approved_by = $8,
                approved_on = NOW(),
                approved_form_name = COALESCE($9, approved_form_name),
                updated_at = NOW()
            WHERE id = $1 AND school_id = $2
            RETURNING id, school_id, employee_id, user_id, employee_form_template_id,
                      assignment_source, status, is_required, assigned_by, assigned_at,
                      approved_by, approved_on, notes, recent_edit_link, recent_pdf_link,
                      is_active, created_at, updated_at,
                      submission_source, manual_pdf_storage_key, manual_pdf_file_name,
                      manual_pdf_content_type, manual_pdf_file_size_bytes, manual_pdf_uploaded_at,
                      manual_pdf_uploaded_by, approved_form_name
            "#,
            &[
                &assignment_id,
                &school_id,
                &storage_key,
                &file_name,
                &content_type,
                &file_size_bytes,
                &uploaded_by,
                &approved_by,
                &approved_form_name,
            ],
        )
        .await
        .map_err(|e| AppError::Database(format!("Failed to complete manual PDF upload: {}", e)))?;

        Ok(Self::row_to_assignment(&row))
    }

    pub async fn get_manual_pdf_storage_key(
        &self,
        assignment_id: Uuid,
        school_id: Uuid,
    ) -> Result<Option<String>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_opt(
            "SELECT manual_pdf_storage_key FROM employee_form_assignments WHERE id = $1 AND school_id = $2",
            &[&assignment_id, &school_id],
        )
        .await
        .map_err(|e| AppError::Database(format!("Failed to get manual PDF storage key: {}", e)))?;

        Ok(row.and_then(|r| r.try_get("manual_pdf_storage_key").ok()))
    }

    pub async fn remove_manual_pdf(
        &self,
        assignment_id: Uuid,
        school_id: Uuid,
    ) -> Result<EmployeeFormAssignment, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;

        let row = client.query_one(
            r#"
            UPDATE employee_form_assignments
            SET status = 'incomplete',
                manual_pdf_storage_key = NULL,
                manual_pdf_file_name = NULL,
                manual_pdf_content_type = NULL,
                manual_pdf_file_size_bytes = NULL,
                manual_pdf_uploaded_at = NULL,
                manual_pdf_uploaded_by = NULL,
                submission_source = 'digital',
                approved_by = NULL,
                approved_on = NULL,
                updated_at = NOW()
            WHERE id = $1 AND school_id = $2
            RETURNING id, school_id, employee_id, user_id, employee_form_template_id,
                      assignment_source, status, is_required, assigned_by, assigned_at,
                      approved_by, approved_on, notes, recent_edit_link, recent_pdf_link,
                      is_active, created_at, updated_at,
                      submission_source, manual_pdf_storage_key, manual_pdf_file_name,
                      manual_pdf_content_type, manual_pdf_file_size_bytes, manual_pdf_uploaded_at,
                      manual_pdf_uploaded_by
            "#,
            &[&assignment_id, &school_id],
        )
        .await
        .map_err(|e| AppError::Database(format!("Failed to remove manual PDF upload: {}", e)))?;

        Ok(Self::row_to_assignment(&row))
    }

    pub async fn get_assignments_by_vendor_id(&self, vendor_id: Uuid) -> Result<Vec<EmployeeFormAssignmentWithTemplate>, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;
        let rows = client.query(
            "SELECT a.id, a.school_id, a.employee_id, a.vendor_id, a.user_id, a.employee_form_template_id,
                    t.form_name, t.fillout_form_id, t.due_date,
                    a.assignment_source, a.status, a.is_required, a.assigned_by, a.assigned_at,
                    a.approved_by, a.approved_on, a.notes, a.recent_edit_link, a.recent_pdf_link,
                    u.first_name as employee_first_name, u.last_name as employee_last_name,
                    a.submission_source, a.manual_pdf_storage_key, a.manual_pdf_file_name,
                    a.manual_pdf_content_type, a.manual_pdf_file_size_bytes, a.manual_pdf_uploaded_at, a.manual_pdf_uploaded_by,
                    a.approved_form_name, a.is_secure
             FROM employee_form_assignments a
             JOIN employee_form_templates t ON a.employee_form_template_id = t.id
             JOIN users u ON a.user_id = u.id
             WHERE a.vendor_id = $1 AND (a.is_active = true OR a.is_active IS NULL)
             ORDER BY a.assigned_at DESC",
            &[&vendor_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch assignments by vendor: {}", e)))?;
        Ok(rows.iter().map(Self::row_to_assignment_with_template).collect())
    }

    pub async fn assign_default_templates_to_vendor(
        &self,
        school_id: Uuid,
        vendor_id: Uuid,
        user_id: Uuid,
        templates: &[(Uuid, bool)],
    ) -> Result<(), AppError> {
        if templates.is_empty() {
            return Ok(());
        }
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;
        for (template_id, is_required) in templates {
            client.execute(
                "INSERT INTO employee_form_assignments
                 (id, school_id, vendor_id, user_id, employee_form_template_id,
                  assignment_source, status, is_required, assigned_at, is_active, is_secure, created_at, updated_at)
                 SELECT gen_random_uuid(), $1, $2, $3, $4, 'school_default', 'incomplete', $5, NOW(), true,
                        (SELECT is_secure FROM employee_form_templates WHERE id=$4), NOW(), NOW()
                 WHERE NOT EXISTS (
                     SELECT 1 FROM employee_form_assignments
                     WHERE vendor_id = $2 AND employee_form_template_id = $4
                       AND (is_active = true OR is_active IS NULL)
                 )
                 ON CONFLICT DO NOTHING",
                &[&school_id, &vendor_id, &user_id, template_id, is_required],
            ).await.map_err(|e| AppError::Database(format!("Failed to auto-assign default vendor form: {}", e)))?;
        }
        Ok(())
    }

    pub async fn assign_template_to_school_vendors(
        &self,
        school_id: Uuid,
        template_id: Uuid,
        assigned_by: Uuid,
        is_required: bool,
    ) -> Result<(i64, i64, i64), AppError> {
        let mut client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;
        let transaction = client.transaction().await
            .map_err(|e| AppError::Database(format!("Failed to start transaction: {}", e)))?;

        let total_row = transaction.query_one(
            "SELECT COUNT(*) FROM vendors v JOIN users u ON u.id = v.user_id WHERE v.school_id = $1 AND (v.is_active = true OR v.is_active IS NULL) AND u.role NOT IN ('Admin', 'Owner', 'SuperAdmin')",
            &[&school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to count active vendors: {}", e)))?;
        let total_active_vendors: i64 = total_row.get(0);

        let total_admin_row = transaction.query_one(
            "SELECT COUNT(*) FROM users WHERE school_id = $1 AND role IN ('Admin', 'Owner', 'SuperAdmin') AND COALESCE(is_active, true) = true",
            &[&school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to count active admins: {}", e)))?;
        let total_active_admins: i64 = total_admin_row.get(0);
        let total_active_staff: i64 = total_active_vendors + total_active_admins;

        let assigned_row = transaction.query_one(
            "SELECT COUNT(DISTINCT v.id)
             FROM vendors v
             JOIN users u ON u.id = v.user_id
             JOIN employee_form_assignments a ON a.vendor_id = v.id
             WHERE v.school_id = $1
               AND u.role NOT IN ('Admin', 'Owner', 'SuperAdmin')
               AND a.employee_form_template_id = $2
               AND (v.is_active = true OR v.is_active IS NULL)
               AND (a.is_active = true OR a.is_active IS NULL)",
            &[&school_id, &template_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to count existing vendor assignments: {}", e)))?;
        let vendors_already_assigned: i64 = assigned_row.get(0);

        let admin_assigned_row = transaction.query_one(
            "SELECT COUNT(DISTINCT u.id)
             FROM users u
             WHERE u.school_id = $1
               AND u.role IN ('Admin', 'Owner', 'SuperAdmin')
               AND COALESCE(u.is_active, true) = true
               AND EXISTS (
                   SELECT 1 FROM employee_form_assignments a
                   WHERE a.school_id = $1
                     AND a.employee_form_template_id = $2
                     AND (a.is_active = true OR a.is_active IS NULL)
                     AND (
                         (a.user_id = u.id AND a.vendor_id IS NULL AND a.employee_id IS NULL)
                         OR EXISTS (SELECT 1 FROM vendors v WHERE v.id = a.vendor_id AND v.user_id = u.id)
                     )
               )",
            &[&school_id, &template_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to count assigned admins: {}", e)))?;
        let admins_already_assigned: i64 = admin_assigned_row.get(0);
        let already_assigned: i64 = vendors_already_assigned + admins_already_assigned;

        let rows = transaction.query(
            "INSERT INTO employee_form_assignments
             (id, school_id, vendor_id, user_id, employee_form_template_id,
              assignment_source, status, is_required, assigned_by, assigned_at, is_active, is_secure, created_at, updated_at)
             SELECT gen_random_uuid(), v.school_id, v.id, v.user_id, $2,
                    'school_default', 'incomplete', $3, $4, NOW(), true,
                    (SELECT is_secure FROM employee_form_templates WHERE id=$2), NOW(), NOW()
             FROM vendors v
             JOIN users u ON u.id = v.user_id
             WHERE v.school_id = $1
               AND (v.is_active = true OR v.is_active IS NULL)
               AND u.role NOT IN ('Admin', 'Owner', 'SuperAdmin')
               AND NOT EXISTS (
                   SELECT 1 FROM employee_form_assignments a
                   WHERE a.vendor_id = v.id
                     AND a.employee_form_template_id = $2
                     AND (a.is_active = true OR a.is_active IS NULL)
               )
             ON CONFLICT DO NOTHING
             RETURNING id",
            &[&school_id, &template_id, &is_required, &assigned_by],
        ).await.map_err(|e| AppError::Database(format!("Failed to assign form to vendors: {}", e)))?;
        let newly_assigned_vendors = rows.len() as i64;

        let admin_rows = transaction.query(
            "INSERT INTO employee_form_assignments
             (id, school_id, vendor_id, user_id, employee_form_template_id,
              assignment_source, status, is_required, assigned_by, assigned_at, is_active, is_secure, created_at, updated_at)
             SELECT gen_random_uuid(), $1, NULL, u.id, $2,
                    'school_default', 'incomplete', $3, $4, NOW(), true,
                    (SELECT is_secure FROM employee_form_templates WHERE id=$2), NOW(), NOW()
             FROM users u
             WHERE u.school_id = $1
               AND u.role IN ('Admin', 'Owner', 'SuperAdmin')
               AND COALESCE(u.is_active, true) = true
               AND NOT EXISTS (
                   SELECT 1 FROM employee_form_assignments a
                   WHERE a.school_id = $1
                     AND a.employee_form_template_id = $2
                     AND (a.is_active = true OR a.is_active IS NULL)
                     AND (
                         (a.user_id = u.id AND a.vendor_id IS NULL AND a.employee_id IS NULL)
                         OR EXISTS (SELECT 1 FROM vendors v WHERE v.id = a.vendor_id AND v.user_id = u.id)
                     )
               )
             ON CONFLICT DO NOTHING
             RETURNING id",
            &[&school_id, &template_id, &is_required, &assigned_by],
        ).await.map_err(|e| AppError::Database(format!("Failed to assign form to admins: {}", e)))?;
        let newly_assigned = newly_assigned_vendors + admin_rows.len() as i64;
        transaction.commit().await
            .map_err(|e| AppError::Database(format!("Failed to commit vendor form assignments: {}", e)))?;
        Ok((total_active_staff, already_assigned, newly_assigned))
    }

    pub async fn assign_template_to_all_staff(
        &self,
        school_id: Uuid,
        template_id: Uuid,
        assigned_by: Uuid,
        is_required: bool,
    ) -> Result<(i64, i64, i64), AppError> {
        let mut client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;
        let transaction = client.transaction().await
            .map_err(|e| AppError::Database(format!("Failed to start transaction: {}", e)))?;

        let emp_total: i64 = transaction.query_one(
            "SELECT COUNT(*) FROM employees e JOIN users u ON u.id=e.user_id WHERE e.school_id=$1 AND COALESCE(e.is_active,true)=true AND u.role NOT IN ('Admin','Owner','SuperAdmin')",
            &[&school_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?.get(0);
        let admin_total: i64 = transaction.query_one(
            "SELECT COUNT(*) FROM users WHERE school_id=$1 AND role IN ('Admin','Owner','SuperAdmin') AND COALESCE(is_active,true)=true",
            &[&school_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?.get(0);
        let vendor_total: i64 = transaction.query_one(
            "SELECT COUNT(*) FROM vendors v JOIN users u ON u.id=v.user_id WHERE v.school_id=$1 AND COALESCE(v.is_active,true)=true AND u.role NOT IN ('Admin','Owner','SuperAdmin')",
            &[&school_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?.get(0);
        let total_active_staff = emp_total + admin_total + vendor_total;

        let emp_already: i64 = transaction.query_one(
            "SELECT COUNT(DISTINCT e.id) FROM employees e JOIN users u ON u.id=e.user_id JOIN employee_form_assignments a ON a.employee_id=e.id WHERE e.school_id=$1 AND u.role NOT IN ('Admin','Owner','SuperAdmin') AND a.employee_form_template_id=$2 AND COALESCE(e.is_active,true)=true AND COALESCE(a.is_active,true)=true",
            &[&school_id, &template_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?.get(0);
        let admin_already: i64 = transaction.query_one(
            "SELECT COUNT(DISTINCT u.id) FROM users u WHERE u.school_id=$1 AND u.role IN ('Admin','Owner','SuperAdmin') AND COALESCE(u.is_active,true)=true AND EXISTS (SELECT 1 FROM employee_form_assignments a WHERE a.school_id=$1 AND a.employee_form_template_id=$2 AND COALESCE(a.is_active,true)=true AND ((a.user_id=u.id AND a.employee_id IS NULL AND a.vendor_id IS NULL) OR EXISTS (SELECT 1 FROM employees e WHERE e.id=a.employee_id AND e.user_id=u.id) OR EXISTS (SELECT 1 FROM vendors v WHERE v.id=a.vendor_id AND v.user_id=u.id)))",
            &[&school_id, &template_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?.get(0);
        let vendor_already: i64 = transaction.query_one(
            "SELECT COUNT(DISTINCT v.id) FROM vendors v JOIN users u ON u.id=v.user_id JOIN employee_form_assignments a ON a.vendor_id=v.id WHERE v.school_id=$1 AND u.role NOT IN ('Admin','Owner','SuperAdmin') AND a.employee_form_template_id=$2 AND COALESCE(v.is_active,true)=true AND COALESCE(a.is_active,true)=true",
            &[&school_id, &template_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?.get(0);
        let already_assigned = emp_already + admin_already + vendor_already;

        let emp_rows = transaction.query(
            "INSERT INTO employee_form_assignments (id, school_id, employee_id, user_id, employee_form_template_id, assignment_source, status, is_required, assigned_by, assigned_at, is_active, is_secure, created_at, updated_at) SELECT gen_random_uuid(), e.school_id, e.id, e.user_id, $2, 'school_default', 'incomplete', $3, $4, NOW(), true, (SELECT is_secure FROM employee_form_templates WHERE id=$2), NOW(), NOW() FROM employees e JOIN users u ON u.id=e.user_id WHERE e.school_id=$1 AND COALESCE(e.is_active,true)=true AND u.role NOT IN ('Admin','Owner','SuperAdmin') AND NOT EXISTS (SELECT 1 FROM employee_form_assignments a WHERE a.employee_id=e.id AND a.employee_form_template_id=$2 AND COALESCE(a.is_active,true)=true) ON CONFLICT (employee_id, employee_form_template_id) DO NOTHING RETURNING id",
            &[&school_id, &template_id, &is_required, &assigned_by],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        let admin_rows = transaction.query(
            "INSERT INTO employee_form_assignments (id, school_id, employee_id, user_id, employee_form_template_id, assignment_source, status, is_required, assigned_by, assigned_at, is_active, is_secure, created_at, updated_at) SELECT gen_random_uuid(), $1, NULL, u.id, $2, 'school_default', 'incomplete', $3, $4, NOW(), true, (SELECT is_secure FROM employee_form_templates WHERE id=$2), NOW(), NOW() FROM users u WHERE u.school_id=$1 AND u.role IN ('Admin','Owner','SuperAdmin') AND COALESCE(u.is_active,true)=true AND NOT EXISTS (SELECT 1 FROM employee_form_assignments a WHERE a.school_id=$1 AND a.employee_form_template_id=$2 AND COALESCE(a.is_active,true)=true AND ((a.user_id=u.id AND a.employee_id IS NULL AND a.vendor_id IS NULL) OR EXISTS (SELECT 1 FROM employees e WHERE e.id=a.employee_id AND e.user_id=u.id) OR EXISTS (SELECT 1 FROM vendors v WHERE v.id=a.vendor_id AND v.user_id=u.id))) ON CONFLICT DO NOTHING RETURNING id",
            &[&school_id, &template_id, &is_required, &assigned_by],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        let vendor_rows = transaction.query(
            "INSERT INTO employee_form_assignments (id, school_id, vendor_id, user_id, employee_form_template_id, assignment_source, status, is_required, assigned_by, assigned_at, is_active, is_secure, created_at, updated_at) SELECT gen_random_uuid(), v.school_id, v.id, v.user_id, $2, 'school_default', 'incomplete', $3, $4, NOW(), true, (SELECT is_secure FROM employee_form_templates WHERE id=$2), NOW(), NOW() FROM vendors v JOIN users u ON u.id=v.user_id WHERE v.school_id=$1 AND COALESCE(v.is_active,true)=true AND u.role NOT IN ('Admin','Owner','SuperAdmin') AND NOT EXISTS (SELECT 1 FROM employee_form_assignments a WHERE a.vendor_id=v.id AND a.employee_form_template_id=$2 AND COALESCE(a.is_active,true)=true) ON CONFLICT DO NOTHING RETURNING id",
            &[&school_id, &template_id, &is_required, &assigned_by],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        let newly_assigned = emp_rows.len() as i64 + admin_rows.len() as i64 + vendor_rows.len() as i64;
        transaction.commit().await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok((total_active_staff, already_assigned, newly_assigned))
    }

    pub async fn get_vendor_review_queue(&self, school_id: Uuid) -> Result<Vec<VendorFormReviewQueueItem>, AppError> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;
        let rows = client.query(
            r#"
            SELECT a.id AS assignment_id, a.school_id, a.vendor_id, a.employee_form_template_id AS form_template_id,
                   t.form_name, t.fillout_form_id, a.status,
                   COALESCE(s.submitted_at, a.updated_at, a.assigned_at) AS submitted_at,
                   COALESCE(s.edit_link, a.recent_edit_link) AS recent_edit_link,
                   COALESCE(s.pdf_link, a.recent_pdf_link) AS recent_pdf_link,
                   u.first_name AS vendor_first_name, u.last_name AS vendor_last_name, u.email AS vendor_email,
                   a.submission_source, a.manual_pdf_uploaded_at, u.role AS user_role
            FROM employee_form_assignments a
            JOIN employee_form_templates t ON t.id = a.employee_form_template_id
            JOIN users u ON u.id = a.user_id
            LEFT JOIN LATERAL (
                SELECT submitted_at, edit_link, pdf_link
                FROM employee_form_submissions
                WHERE employee_form_assignment_id = a.id
                  AND (is_active = true OR is_active IS NULL)
                ORDER BY submitted_at DESC
                LIMIT 1
            ) s ON true
            WHERE a.school_id = $1
              AND a.vendor_id IS NOT NULL
              AND a.status IN ('in_progress', 'manually_uploaded')
              AND (a.is_active = true OR a.is_active IS NULL)
            ORDER BY COALESCE(s.submitted_at, a.updated_at, a.assigned_at) DESC
            "#,
            &[&school_id],
        ).await.map_err(|e| AppError::Database(format!("Failed to fetch vendor review queue: {}", e)))?;
        Ok(rows.into_iter().map(|row| VendorFormReviewQueueItem {
            assignment_id: row.get("assignment_id"),
            school_id: row.get("school_id"),
            vendor_id: row.get::<_, Option<Uuid>>("vendor_id"),
            form_template_id: row.get("form_template_id"),
            form_name: row.get("form_name"),
            fillout_form_id: row.get("fillout_form_id"),
            status: row.get("status"),
            submitted_at: row.get("submitted_at"),
            recent_edit_link: row.get("recent_edit_link"),
            recent_pdf_link: row.get("recent_pdf_link"),
            vendor_first_name: row.get("vendor_first_name"),
            vendor_last_name: row.get("vendor_last_name"),
            vendor_email: row.get("vendor_email"),
            submission_source: row.try_get("submission_source").ok(),
            manual_pdf_uploaded_at: row.try_get("manual_pdf_uploaded_at").ok(),
            assignee_type: { let r: String = row.get("user_role"); if r == "Admin" || r == "SuperAdmin" { "admin".to_string() } else { "vendor".to_string() } },
        }).collect())
    }

    pub async fn list_by_template(&self, q: &ListEmployeeFormsByTemplateQuery, is_elevated: bool) -> Result<Vec<EmployeeFormAssignmentDetailItem>, AppError> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let rows = client.query(
            r#"
            SELECT efa.id, efa.employee_id, efa.employee_form_template_id,
                   eft.form_name, efa.status::text,
                   COALESCE(u.first_name || ' ' || u.last_name, vu.first_name || ' ' || vu.last_name) AS employee_name,
                   COALESCE(u.email, vu.email) AS employee_email,
                   efa.assigned_at,
                   COALESCE(u.role, 'Vendor'::text) AS user_role,
                   efa.vendor_id,
                   efa.is_secure
            FROM employee_form_assignments efa
            LEFT JOIN employees e ON e.id = efa.employee_id
            LEFT JOIN users u ON u.id = efa.user_id AND efa.vendor_id IS NULL
            LEFT JOIN vendors v ON v.id = efa.vendor_id
            LEFT JOIN users vu ON vu.id = v.user_id
            JOIN employee_form_templates eft ON eft.id = efa.employee_form_template_id
            WHERE efa.school_id = $1
              AND ($2::uuid IS NULL OR efa.employee_form_template_id = $2)
              AND ($3::text IS NULL OR efa.status::text = $3)
              AND ($4::text IS NULL OR (COALESCE(u.first_name || ' ' || u.last_name, vu.first_name || ' ' || vu.last_name)) ILIKE '%' || $4 || '%')
              AND (efa.is_active = true OR efa.is_active IS NULL)
              AND (efa.is_secure = false OR $5 = true)
            ORDER BY efa.assigned_at DESC
            "#,
            &[&q.school_id, &q.form_template_id, &q.status, &q.search, &is_elevated],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(rows.iter().map(|row| {
            let user_role: String = row.get("user_role");
            let vendor_id: Option<Uuid> = row.try_get("vendor_id").ok().flatten();
            EmployeeFormAssignmentDetailItem {
                id: row.get("id"),
                employee_id: row.try_get("employee_id").ok().flatten(),
                vendor_id,
                employee_form_template_id: row.get("employee_form_template_id"),
                form_name: row.get("form_name"),
                status: row.get("status"),
                employee_name: row.get("employee_name"),
                employee_email: row.get("employee_email"),
                assigned_at: row.get("assigned_at"),
                assignee_type: if vendor_id.is_some() {
                    "vendor".to_string()
                } else {
                    match user_role.as_str() {
                        "SuperAdmin" => "super_admin".to_string(),
                        "Owner"      => "owner".to_string(),
                        "Admin"      => "admin".to_string(),
                        _            => "employee".to_string(),
                    }
                },
                is_secure: row.try_get("is_secure").unwrap_or(false),
            }
        }).collect())
    }

    pub async fn update_secure(&self, id: Uuid, school_id: Uuid, is_secure: bool) -> Result<(), AppError> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        client.execute(
            "UPDATE employee_form_assignments SET is_secure = $1 WHERE id = $2 AND school_id = $3",
            &[&is_secure, &id, &school_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub async fn get_assignment_is_secure(&self, id: Uuid, school_id: Uuid) -> Result<bool, AppError> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let row = client.query_opt(
            "SELECT is_secure FROM employee_form_assignments WHERE id = $1 AND school_id = $2",
            &[&id, &school_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(row.map(|r| r.try_get::<_, bool>("is_secure").unwrap_or(false)).unwrap_or(false))
    }

    pub async fn get_assignment_user_id(&self, id: Uuid, school_id: Uuid) -> Result<Option<Uuid>, AppError> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let row = client.query_opt(
            "SELECT user_id FROM employee_form_assignments WHERE id = $1 AND school_id = $2",
            &[&id, &school_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(row.and_then(|r| r.try_get::<_, Uuid>("user_id").ok()))
    }

    pub async fn bulk_update_secure(&self, assignment_ids: &[Uuid], school_id: Uuid, is_secure: bool) -> Result<u64, AppError> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let n = client.execute(
            "UPDATE employee_form_assignments SET is_secure = $1 WHERE id = ANY($2) AND school_id = $3",
            &[&is_secure, &assignment_ids, &school_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(n)
    }

    pub async fn bulk_review_employee_form_assignments_elevated(
        &self,
        request: &crate::models::employee::BulkReviewEmployeeFormAssignmentRequest,
        approved_by: uuid::Uuid,
        is_elevated: bool,
    ) -> Result<u64, AppError> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get connection: {}", e)))?;
        let now = chrono::Utc::now().naive_utc();

        let sql_approve =
            "UPDATE employee_form_assignments \
             SET status=$1, notes=$2, approved_by=$3, approved_on=$4, updated_at=$4, \
                 approved_form_name=\
                     (SELECT eft.form_name FROM employee_form_templates eft \
                      WHERE eft.id=employee_form_assignments.employee_form_template_id LIMIT 1) \
                     || ' - ' \
                     || COALESCE(\
                         (SELECT u.first_name || ' ' || u.last_name FROM users u \
                          WHERE u.id=employee_form_assignments.user_id LIMIT 1), \
                         'Unknown'\
                     ) \
             WHERE id=ANY($5) AND school_id=$6 AND status <> 'incomplete' AND (is_secure = false OR $7 = true)";

        let sql_reject =
            "UPDATE employee_form_assignments \
             SET status=$1, notes=$2, approved_by=$3, approved_on=$4, updated_at=$4 \
             WHERE id=ANY($5) AND school_id=$6 AND status <> 'incomplete' AND (is_secure = false OR $7 = true)";

        let sql = if request.status == "approved" { sql_approve } else { sql_reject };
        let n = client.execute(sql,
            &[&request.status, &request.notes, &approved_by, &now,
              &request.assignment_ids, &request.school_id, &is_elevated],
        ).await.map_err(|e| AppError::Database(format!("Failed to bulk review: {}", e)))?;

        Ok(n)
    }

    pub async fn has_any_secure(&self, assignment_ids: &[Uuid]) -> Result<bool, AppError> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let row = client.query_opt(
            "SELECT 1 FROM employee_form_assignments WHERE id = ANY($1) AND is_secure = true LIMIT 1",
            &[&assignment_ids],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(row.is_some())
    }
}
