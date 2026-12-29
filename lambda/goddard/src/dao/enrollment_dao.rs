use deadpool_postgres::{Pool, Client};
use uuid::Uuid;
use chrono::NaiveDate;
use std::time::Duration;

use crate::models::parent_details::{ParentDetailsRow};
use crate::models::enrollment::{
    CreatedUser, CreatedChild, CreatedEnrollment, FormTemplate,
    ClassFormOverride, CreatedFormAssignment,
    ParentWithChildren, ChildWithForms, FormStatus,
    EnrollmentChildWithForms, SchoolFormDetails, ClassWiseCount,
    DeactivateParentResponse, ActivateParentResponse
};
use crate::error::AppError;

type ApiResult<T> = Result<T, AppError>;

pub struct EnrollmentDao {
    pool: Pool,
}

#[derive(Debug)]
pub struct EnrollmentWithClassroom {
    pub enrollment_id: Uuid,
    pub child_id: Uuid,
    pub classroom_id: Uuid,
    pub child_first_name: String,
    pub child_last_name: String,
}

#[derive(Debug)]
pub struct ClassroomInfo {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug)]
pub struct ChildNotificationContext {
    pub child_first_name: String,
    pub child_last_name: String,
    pub school_id: Uuid,
    pub parent_id: Uuid,
    pub parent_first_name: String,
    pub parent_last_name: String,
    pub parent_email: String,
    pub secondary_parent_id: Option<Uuid>,
    pub secondary_parent_email: Option<String>,
    pub classroom_name: Option<String>,
}

#[derive(Debug)]
pub struct ReviewNotificationContext {
    pub parent_id: Uuid,
    pub secondary_parent_id: Option<Uuid>,
    pub school_id: Uuid,
    pub child_id: Uuid,
    pub parent_first_name: String,
    pub parent_last_name: String,
    pub parent_email: String,
    pub secondary_parent_email: Option<String>,
    pub child_full_name: String,
    pub form_name: String,
    pub reviewer_first_name: String,
    pub reviewer_last_name: String,
}

#[derive(Debug)]
pub struct AssignmentNotificationContext {
    pub parent_id: Uuid,
    pub secondary_parent_id: Option<Uuid>,
    pub school_id: Uuid,
    pub parent_first_name: String,
    pub parent_last_name: String,
    pub parent_email: String,
    pub secondary_parent_email: Option<String>,
    pub child_full_name: String,
    pub form_name: String,
    pub school_name: String,
    pub classroom_name: Option<String>,
    pub is_required: bool,
    pub due_date: Option<NaiveDate>,
}

impl EnrollmentDao {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }

    // Helper function to get database connection with timeout (same as school DAO)
    async fn get_connection(&self) -> ApiResult<Client> {
        let timeout_duration = Duration::from_secs(5);
        let get_connection = self.pool.get();

        match tokio::time::timeout(timeout_duration, get_connection).await {
            Ok(Ok(client)) => {
                Ok(client)
            },
            Ok(Err(e)) => {
                Err(AppError::Database(format!("Failed to get connection from pool: {}", e)))
            },
            Err(_) => {
                Err(AppError::Database("Database connection timeout (5s) - database may be unreachable".to_string()))
            }
        }
    }

    // Execute query with automatic connection cleanup (same as school DAO)
    async fn execute_with_connection<T, F, Fut>(&self, operation: F) -> ApiResult<T>
    where
        F: FnOnce(Client) -> Fut,
        Fut: std::future::Future<Output = ApiResult<T>>,
    {
        let client = self.get_connection().await?;
        let result = operation(client).await;
        // Connection is automatically dropped here, returning to pool
        result
    }

    // Step 1: Verify classroom belongs to school
    pub async fn verify_classroom_belongs_to_school(&self, classroom_id: Uuid, school_id: Uuid) -> ApiResult<bool> {
        // If school_id is nil (API key with SuperAdmin), skip school verification
        if school_id.is_nil() {
            return Ok(true);
        }

        self.execute_with_connection(|client| async move {
            let query = "SELECT COUNT(*) as count FROM classrooms WHERE id = $1 AND school_id = $2";
            let row = client.query_one(query, &[&classroom_id, &school_id]).await
                .map_err(|e| AppError::Database(format!("Failed to verify classroom belongs to school: {}", e)))?;
            let count: i64 = row.get("count");
            Ok(count > 0)
        }).await
    }

    // Step 1.1: Verify enrollment belongs to school
    pub async fn verify_enrollment_belongs_to_school(&self, enrollment_id: Uuid, school_id: Uuid) -> ApiResult<bool> {
        // If school_id is nil (API key with SuperAdmin), skip school verification
        if school_id.is_nil() {
            return Ok(true);
        }

        self.execute_with_connection(|client| async move {
            let query = "SELECT COUNT(*) as count FROM enrollments WHERE id = $1 AND school_id = $2 AND is_active = true";
            let row = client.query_one(query, &[&enrollment_id, &school_id]).await
                .map_err(|e| AppError::Database(format!("Failed to verify enrollment: {}", e)))?;
            let count: i64 = row.get("count");
            Ok(count > 0)
        }).await
    }

    // Step 2: Check if parent email already exists for this school
    pub async fn check_email_exists(&self, email: &str, school_id: Uuid) -> ApiResult<bool> {
        let email = email.to_string(); // Clone for move
        self.execute_with_connection(|client| async move {
            let query = "SELECT COUNT(*) as count FROM users WHERE email = $1 AND school_id = $2 AND (is_active = true OR is_active IS NULL)";
            let row = client.query_one(query, &[&email, &school_id]).await
                .map_err(|e| AppError::Database(format!("Failed to check email existence: {}", e)))?;
            let count: i64 = row.get("count");
            Ok(count > 0)
        }).await
    }

    // Step 4: Get parent by ID (should be created by DB trigger)
    pub async fn get_parent_by_id(&self, parent_id: Uuid, school_id: Uuid) -> ApiResult<CreatedUser> {
        let query = "SELECT id, school_id, first_name, last_name, email, role, is_verified, address, phone_number, relation_type, created_at FROM users WHERE id = $1 AND school_id = $2";
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        let row = client.query_one(query, &[&parent_id, &school_id]).await
            .map_err(|e| AppError::Database(format!("Failed to get parent by id: {}", e)))?;

        Ok(CreatedUser {
            id: row.get("id"),
            school_id: row.get("school_id"),
            first_name: row.get("first_name"),
            last_name: row.get("last_name"),
            email: row.get("email"),
            role: row.get("role"),
            is_verified: row.get("is_verified"),
            address: row.get("address"),
            phone_number: row.get("phone_number"),
            relation_type: row.get("relation_type"),
            created_at: row.get("created_at"),
        })
    }

    pub async fn get_user_by_id(&self, user_id: Uuid) -> ApiResult<CreatedUser> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;
        let row = client
            .query_one(
                "SELECT id, school_id, first_name, last_name, email, role, is_verified, address, phone_number, relation_type, created_at FROM users WHERE id = $1",
                &[&user_id],
            )
            .await
            .map_err(|e| AppError::Database(format!("Failed to get user by id: {}", e)))?;
        Ok(CreatedUser {
            id: row.get("id"),
            school_id: row.get("school_id"),
            first_name: row.get("first_name"),
            last_name: row.get("last_name"),
            email: row.get("email"),
            role: row.get("role"),
            is_verified: row.get("is_verified"),
            address: row.get("address"),
            phone_number: row.get("phone_number"),
            relation_type: row.get("relation_type"),
            created_at: row.get("created_at"),
        })
    }

    // Create parent in users table
    pub async fn create_parent(
        &self,
        parent_id: Uuid,
        school_id: Uuid,
        first_name: &str,
        last_name: &str,
        email: &str,
        role: &str,
        address: Option<&str>,
        phone_number: Option<&str>,
        relation_type: Option<&str>,
    ) -> ApiResult<CreatedUser> {
        let query = "INSERT INTO users (id, school_id, first_name, last_name, email, role, address, phone_number, relation_type) \
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
                     RETURNING id, school_id, first_name, last_name, email, role, is_verified, address, phone_number, relation_type, created_at";
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        let row = client.query_one(query, &[&parent_id, &school_id, &first_name, &last_name, &email, &role, &address, &phone_number, &relation_type]).await
            .map_err(|e| AppError::Database(format!("Failed to create parent: {}", e)))?;

        Ok(CreatedUser {
            id: row.get("id"),
            school_id: row.get("school_id"),
            first_name: row.get("first_name"),
            last_name: row.get("last_name"),
            email: row.get("email"),
            role: row.get("role"),
            is_verified: row.get("is_verified"),
            address: row.get("address"),
            phone_number: row.get("phone_number"),
            relation_type: row.get("relation_type"),
            created_at: row.get("created_at"),
        })
    }

    // Update optional profile fields on an existing user row (used after Supabase trigger creates the row)
    pub async fn update_parent_optional_fields(
        &self,
        user_id: Uuid,
        address: Option<&str>,
        phone_number: Option<&str>,
        relation_type: Option<&str>,
    ) -> ApiResult<()> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;
        client.execute(
            "UPDATE users SET \
                address       = COALESCE($2, address), \
                phone_number  = COALESCE($3, phone_number), \
                relation_type = COALESCE($4, relation_type), \
                updated_at    = NOW() \
             WHERE id = $1",
            &[&user_id, &address, &phone_number, &relation_type],
        ).await
        .map_err(|e| AppError::Database(format!("Failed to update parent optional fields: {}", e)))?;
        Ok(())
    }

    // Resolve classroom name to UUID for a given school (used by bulk import)
    pub async fn get_classroom_id_by_name(&self, name: &str, school_id: Uuid) -> ApiResult<Option<Uuid>> {
        let name = name.to_string();
        self.execute_with_connection(|client| async move {
            let row = client.query_opt(
                "SELECT id FROM classrooms WHERE LOWER(name) = LOWER($1) AND school_id = $2 AND (is_active = true OR is_active IS NULL) LIMIT 1",
                &[&name, &school_id],
            ).await
            .map_err(|e| AppError::Database(format!("Failed to lookup classroom by name: {}", e)))?;
            Ok(row.map(|r| r.get("id")))
        }).await
    }

    pub async fn get_parent_by_email_and_school(&self, email: &str, school_id: Uuid) -> ApiResult<Option<CreatedUser>> {
        let email = email.to_string();
        self.execute_with_connection(|client| async move {
            let row = client.query_opt(
                "SELECT id, school_id, first_name, last_name, email, role, \
                 COALESCE(is_verified, false) as is_verified, address, phone_number, relation_type, created_at \
                 FROM users WHERE LOWER(email) = LOWER($1) AND school_id = $2 \
                 AND (is_active = true OR is_active IS NULL) LIMIT 1",
                &[&email, &school_id],
            ).await
            .map_err(|e| AppError::Database(format!("Failed to lookup parent by email: {}", e)))?;
            Ok(row.map(|r| CreatedUser {
                id: r.get("id"),
                school_id: r.get("school_id"),
                first_name: r.get("first_name"),
                last_name: r.get("last_name"),
                email: r.get("email"),
                role: r.get("role"),
                is_verified: r.get("is_verified"),
                address: r.get("address"),
                phone_number: r.get("phone_number"),
                relation_type: r.get("relation_type"),
                created_at: r.get("created_at"),
            }))
        }).await
    }

    pub async fn create_classroom_for_school(&self, name: &str, school_id: Uuid) -> ApiResult<Uuid> {
        let name = name.to_string();
        self.execute_with_connection(|client| async move {
            let row = client.query_one(
                "INSERT INTO classrooms (id, school_id, name, age_group, capacity, enrolled_count, is_active, created_at, updated_at)
                 VALUES (gen_random_uuid(), $1, $2, null, null, 0, true, NOW(), NOW())
                 RETURNING id",
                &[&school_id, &name],
            ).await
            .map_err(|e| AppError::Database(format!("Failed to create classroom '{}': {}", name, e)))?;
            Ok(row.get("id"))
        }).await
    }

    // Single transaction method to create child with explicit parent verification
    pub async fn create_child(&self, parent_id: Uuid, school_id: Uuid, first_name: &str, last_name: &str, birth_date: Option<NaiveDate>, gender: Option<&str>, secondary_parent_id: Option<Uuid>) -> ApiResult<CreatedChild> {

        use tokio::time::{timeout, Duration};

        let client_result = timeout(Duration::from_secs(5), self.pool.get()).await;
        let mut client = match client_result {
            Ok(client) => client.map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?,
            Err(_) => return Err(AppError::Database("Timeout getting database connection for child creation".to_string()))
        };

        // Single transaction with parent verification to avoid foreign key issues
        let transaction = client.transaction().await
            .map_err(|e| AppError::Database(format!("Failed to start transaction: {}", e)))?;

        // First verify parent exists in transaction
        let parent_check_query = "SELECT id FROM users WHERE id = $1 AND school_id = $2 LIMIT 1";

        let parent_check_result = timeout(Duration::from_secs(5),
            transaction.query_opt(parent_check_query, &[&parent_id, &school_id])
        ).await;

        let parent_exists = match parent_check_result {
            Ok(result) => {
                match result.map_err(|e| AppError::Database(format!("Failed to verify parent: {}", e)))? {
                    Some(_) => {
                        true
                    },
                    None => {
                        false
                    }
                }
            },
            Err(_) => return Err(AppError::Database("Timeout verifying parent exists".to_string()))
        };

        if !parent_exists {
            transaction.rollback().await.ok();
            return Err(AppError::Database(format!("Parent with id {} not found in school {}", parent_id, school_id)));
        }

        // Verify secondary parent exists if provided
        if let Some(sec_parent_id) = secondary_parent_id {
            let sec_parent_check_result = timeout(Duration::from_secs(5),
                transaction.query_opt(parent_check_query, &[&sec_parent_id, &school_id])
            ).await;

            let sec_parent_exists = match sec_parent_check_result {
                Ok(result) => {
                    match result.map_err(|e| AppError::Database(format!("Failed to verify secondary parent: {}", e)))? {
                        Some(_) => {
                            true
                        },
                        None => {
                            false
                        }
                    }
                },
                Err(_) => return Err(AppError::Database("Timeout verifying secondary parent exists".to_string()))
            };

            if !sec_parent_exists {
                transaction.rollback().await.ok();
                return Err(AppError::Database(format!("Secondary parent with id {} not found in school {}", sec_parent_id, school_id)));
            }
        }

        // Now insert child in same transaction
        let child_insert_query = "INSERT INTO children (id, parent_id, secondary_parent_id, school_id, first_name, last_name, birth_date, gender, status, is_active, created_at, updated_at) VALUES (gen_random_uuid(), $1, $2, $3, $4, $5, $6, $7, 'active', true, NOW(), NOW()) RETURNING id, parent_id, secondary_parent_id, school_id, first_name, last_name, birth_date, gender, status, created_at";

        let child_result = timeout(Duration::from_secs(10),
            transaction.query_one(child_insert_query, &[&parent_id, &secondary_parent_id, &school_id, &first_name, &last_name, &birth_date, &gender])
        ).await;

        let row = match child_result {
            Ok(result) => result.map_err(|e| AppError::Database(format!("Failed to create child: {}", e)))?,
            Err(_) => {
                transaction.rollback().await.ok();
                return Err(AppError::Database("Timeout during child creation INSERT query".to_string()));
            }
        };

        // Commit transaction
        transaction.commit().await
            .map_err(|e| AppError::Database(format!("Failed to commit child creation: {}", e)))?;


        Ok(CreatedChild {
            id: row.get("id"),
            parent_id: row.get("parent_id"),
            secondary_parent_id: row.get("secondary_parent_id"),
            school_id: row.get("school_id"),
            first_name: row.get("first_name"),
            last_name: row.get("last_name"),
            birth_date: row.get("birth_date"),
            gender: row.get("gender"),
            status: row.get("status"),
            created_at: row.get("created_at"),
        })
    }

    // Step 6: Create enrollment
    pub async fn create_enrollment(&self, child_id: Uuid, school_id: Uuid, classroom_id: Uuid) -> ApiResult<CreatedEnrollment> {
        // Use timeout to prevent hanging - school controller pattern consistency
        use tokio::time::{timeout, Duration};

        let query = "INSERT INTO enrollments (id, child_id, school_id, classroom_id, status, application_status, is_active, created_at, updated_at) VALUES (gen_random_uuid(), $1, $2, $3, 'incomplete', NULL, true, NOW(), NOW()) RETURNING id, child_id, school_id, classroom_id, status, application_status, created_at";

        let client_result = timeout(Duration::from_secs(5), self.pool.get()).await;
        let client = match client_result {
            Ok(client) => client.map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?,
            Err(_) => return Err(AppError::Database("Timeout getting database connection for enrollment creation".to_string()))
        };

        let query_result = timeout(Duration::from_secs(10),
            client.query_one(query, &[&child_id, &school_id, &classroom_id])
        ).await;

        let row = match query_result {
            Ok(result) => result.map_err(|e| AppError::Database(format!("Failed to create enrollment: {}", e)))?,
            Err(_) => return Err(AppError::Database("Timeout during enrollment creation INSERT query".to_string()))
        };

        Ok(CreatedEnrollment {
            id: row.get("id"),
            child_id: row.get("child_id"),
            school_id: row.get("school_id"),
            classroom_id: row.get("classroom_id"),
            status: row.get("status"), // Always returns 'pending' due to COALESCE in query
            application_status: row.get("application_status"),
            created_at: row.get("created_at"),
        })
    }

    // Step 7: Get school default forms
    pub async fn get_school_default_forms(&self, school_id: Uuid) -> ApiResult<Vec<FormTemplate>> {
        let query = "SELECT id, form_name, is_required FROM form_templates WHERE school_id = $1 AND is_active = true AND status = 'school_default' ORDER BY form_name ASC";
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        let rows = client.query(query, &[&school_id]).await
            .map_err(|e| AppError::Database(format!("Failed to get school default forms: {}", e)))?;

        Ok(rows.into_iter().map(|row| FormTemplate {
            id: row.get("id"),
            form_name: row.get("form_name"),
            is_required: row.get::<_, Option<bool>>("is_required").unwrap_or(false),
        }).collect())
    }

    // Step 8: Get classroom form overrides
    pub async fn get_classroom_form_overrides(&self, classroom_id: Uuid, school_id: Uuid) -> ApiResult<Vec<ClassFormOverride>> {
        let query = "SELECT cfo.id, cfo.form_template_id, ft.form_name, cfo.action, cfo.is_required FROM class_form_overrides cfo JOIN form_templates ft ON cfo.form_template_id = ft.id WHERE cfo.classroom_id = $1 AND cfo.school_id = $2 AND cfo.is_active = true AND ft.is_active = true";
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        let rows = client.query(query, &[&classroom_id, &school_id]).await
            .map_err(|e| AppError::Database(format!("Failed to get classroom form overrides: {}", e)))?;

        Ok(rows.into_iter().map(|row| ClassFormOverride {
            id: row.get("id"),
            form_template_id: row.get("form_template_id"),
            form_name: row.get("form_name"),
            action: row.get("action"),
            is_required: row.get::<_, Option<bool>>("is_required").unwrap_or(false),
        }).collect())
    }

    // Step 9: Create student form assignment (optimized to avoid N+1)
    pub async fn create_student_form_assignment(&self, enrollment_id: Uuid, child_id: Uuid, school_id: Uuid, form_template_id: Uuid, assignment_source: &str, is_required: bool) -> ApiResult<CreatedFormAssignment> {
        let query = "INSERT INTO student_form_assignments (enrollment_id, child_id, school_id, form_template_id, assignment_source, is_required) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id, form_template_id, assignment_source, status, is_required, recent_edit_link, recent_pdf_link";
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        let row = client.query_one(query, &[&enrollment_id, &child_id, &school_id, &form_template_id, &assignment_source, &is_required]).await
            .map_err(|e| AppError::Database(format!("Failed to create student form assignment: {}", e)))?;

        // Get form name separately to avoid N+1 in the main query
        let form_name = self.get_form_name(form_template_id).await?;

        Ok(CreatedFormAssignment {
            id: row.get("id"),
            form_template_id: row.get("form_template_id"),
            form_name,
            assignment_source: row.get("assignment_source"),
            status: row.get("status"),
            is_required: row.get("is_required"),
            recent_edit_link: row.get("recent_edit_link"),
            recent_pdf_link: row.get("recent_pdf_link"),
        })
    }

    // Helper method to get form name (used in create_student_form_assignment)
    async fn get_form_name(&self, form_template_id: Uuid) -> ApiResult<String> {
        let query = "SELECT form_name FROM form_templates WHERE id = $1";
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        let row = client.query_one(query, &[&form_template_id]).await
            .map_err(|e| AppError::Database(format!("Failed to get form name: {}", e)))?;

        Ok(row.get("form_name"))
    }

    // Batch form assignment creation (school controller pattern - single DB operation)
    pub async fn create_student_form_assignments_batch(
        &self,
        enrollment_id: Uuid,
        child_id: Uuid,
        school_id: Uuid,
        final_forms: std::collections::HashMap<Uuid, (crate::models::enrollment::FormTemplate, String)>,
    ) -> ApiResult<Vec<CreatedFormAssignment>> {
        if final_forms.is_empty() {
            return Ok(Vec::new());
        }

        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        // Build batch insert query with form names included (avoiding N+1)
        let mut query_values = Vec::new();
        let mut params: Vec<&(dyn tokio_postgres::types::ToSql + Sync)> = Vec::new();
        let mut param_idx = 1;

        let status_incomplete = "incomplete";
        for (form_template_id, (form_template, assignment_source)) in &final_forms {
            query_values.push(format!(
                "(${}::uuid, ${}::uuid, ${}::uuid, ${}::uuid, ${}, ${}::boolean, ${})",
                param_idx, param_idx + 1, param_idx + 2, param_idx + 3, param_idx + 4, param_idx + 5, param_idx + 6
            ));
            params.push(&enrollment_id);
            params.push(&child_id);
            params.push(&school_id);
            params.push(form_template_id);
            params.push(assignment_source);
            params.push(&form_template.is_required);
            params.push(&status_incomplete);
            param_idx += 7;
        }

        let query = format!(
            "INSERT INTO student_form_assignments (enrollment_id, child_id, school_id, form_template_id, assignment_source, is_required, status)
             VALUES {}
             RETURNING id, form_template_id, assignment_source, status, is_required, recent_edit_link, recent_pdf_link",
            query_values.join(", ")
        );

        let rows = client.query(&query, &params).await
            .map_err(|e| AppError::Database(format!("Failed to create student form assignments batch: {}", e)))?;

        // Build result with form names from HashMap (no additional DB queries)
        let mut assigned_forms = Vec::new();
        for row in rows {
            let form_template_id: Uuid = row.get("form_template_id");
            let form_name = final_forms.get(&form_template_id)
                .map(|(template, _)| template.form_name.clone())
                .unwrap_or_else(|| "Unknown Form".to_string());

            assigned_forms.push(CreatedFormAssignment {
                id: row.get("id"),
                form_template_id,
                form_name,
                assignment_source: row.get("assignment_source"),
                status: row.get("status"),
                is_required: row.get("is_required"),
                recent_edit_link: row.get("recent_edit_link"),
                recent_pdf_link: row.get("recent_pdf_link"),
            });
        }

        Ok(assigned_forms)
    }

    // Additional method for getting parents by school (used in get_parent_details_by_school)
    pub async fn get_parents_by_school(&self, school_id: Uuid) -> ApiResult<Vec<CreatedUser>> {
        let query = "SELECT id, school_id, first_name, last_name, email, role, is_verified, address, phone_number, relation_type, created_at FROM users WHERE school_id = $1 AND role = 'Parent' AND (is_active = true OR is_active IS NULL) ORDER BY created_at DESC";
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        let rows = client.query(query, &[&school_id]).await
            .map_err(|e| AppError::Database(format!("Failed to get parents by school: {}", e)))?;

        Ok(rows.into_iter().map(|row| CreatedUser {
            id: row.get("id"),
            school_id: row.get("school_id"),
            first_name: row.get("first_name"),
            last_name: row.get("last_name"),
            email: row.get("email"),
            role: row.get("role"),
            is_verified: row.get("is_verified"),
            address: row.get("address"),
            phone_number: row.get("phone_number"),
            relation_type: row.get("relation_type"),
            created_at: row.get("created_at"),
        }).collect())
    }

    // New method to get parent details with children and forms
    pub async fn get_parent_details_with_children_and_forms(&self, school_id: Uuid) -> ApiResult<(Vec<ParentWithChildren>, Vec<ParentWithChildren>)> {
        let query = "
            WITH parent_children_forms AS (
                SELECT
                    u.id as parent_id,
                    u.email as parent_email,
                    u.first_name as parent_first_name,
                    u.last_name as parent_last_name,
                    u.address as parent_address,
                    u.phone_number as parent_phone_number,
                    u.relation_type as parent_relation_type,
                    u.is_active as parent_is_active,
                    u.profile_pic_url as profile_pic_url,
                    CASE WHEN au.raw_user_meta_data->>'password_set' = 'true' OR au.raw_app_meta_data->>'provider' = 'google' THEN 'signed' ELSE 'not signed' END as signed_status,
                    c.id as child_id,
                    CONCAT(c.first_name, ' ', c.last_name) as child_full_name,
                    c.birth_date as child_dob,
                    c.status as child_status,
                    c.gender as child_gender,
                    e.id as enrollment_id,
                    cl.id as classroom_id,
                    cl.name as classroom_name,
                    -- Primary parent info
                    c.parent_id as primary_parent_id,
                    pu.first_name as primary_parent_first_name,
                    pu.last_name as primary_parent_last_name,
                    pu.email as primary_parent_email,
                    -- Secondary parent info
                    c.secondary_parent_id as secondary_parent_id,
                    su.first_name as secondary_parent_first_name,
                    su.last_name as secondary_parent_last_name,
                    su.email as secondary_parent_email,
                    sfa.id as student_form_assignment_id,
                    sfa.form_template_id,
                    ft.form_name,
                    ft.fillout_form_id,
                    ft.due_date,
                    COALESCE(sfa.status, 'incomplete') as form_status,
                    COALESCE(sfa.is_required, false) as is_required,
                    sfa.recent_edit_link,
                    sfa.recent_pdf_link,
                    sfa.approved_by,
                    sfa.approved_on,
                    sfa.submission_source,
                    sfa.manual_pdf_storage_key,
                    sfa.manual_pdf_uploaded_at,
                    sfa.approved_form_name,
                    sfa.form_academic_year,
                    COALESCE(sfa.is_secure, false) as is_secure
                FROM users u
                LEFT JOIN auth.users au ON au.email = u.email
                INNER JOIN children c ON (c.parent_id = u.id OR c.secondary_parent_id = u.id)
                INNER JOIN users pu ON pu.id = c.parent_id
                LEFT JOIN users su ON su.id = c.secondary_parent_id
                INNER JOIN enrollments e ON e.child_id = c.id
                INNER JOIN classrooms cl ON cl.id = e.classroom_id
                LEFT JOIN student_form_assignments sfa ON sfa.child_id = c.id
                LEFT JOIN form_templates ft ON ft.id = sfa.form_template_id
                WHERE u.school_id = $1
                    AND u.role IN ('Parent', 'secondary-parent')
                ORDER BY u.email, c.id, sfa.form_template_id
            )
            SELECT
                parent_id,
                parent_email,
                parent_first_name,
                parent_last_name,
                parent_address,
                parent_phone_number,
                parent_relation_type,
                parent_is_active,
                signed_status,
                profile_pic_url,
                child_id,
                child_full_name,
                child_dob,
                child_status,
                child_gender,
                enrollment_id,
                classroom_id,
                classroom_name,
                primary_parent_id,
                primary_parent_first_name,
                primary_parent_last_name,
                primary_parent_email,
                secondary_parent_id,
                secondary_parent_first_name,
                secondary_parent_last_name,
                secondary_parent_email,
                COALESCE(
                    json_agg(
                        CASE WHEN form_template_id IS NOT NULL THEN
                            json_build_object(
                                'form_id', 'form_' || COALESCE(form_template_id::text, ''),
                                'student_form_assignment_id', student_form_assignment_id,
                                'fillout_form_id',
                                CASE
                                    WHEN fillout_form_id IS NOT NULL AND student_form_assignment_id IS NOT NULL
                                    THEN REPLACE(fillout_form_id, 'xxxxx', student_form_assignment_id::text)
                                    ELSE fillout_form_id
                                END,
                                'form_name', form_name,
                                'due_date', TO_CHAR(due_date, 'DD-MM-YYYY'),
                                'status', form_status,
                                'is_required', is_required,
                                'recent_edit_link', recent_edit_link,
                                'recent_pdf_link', recent_pdf_link,
                                'approved_by', approved_by,
                                'approved_on', approved_on,
                                'submission_source', submission_source,
                                'manual_pdf_storage_key', manual_pdf_storage_key,
                                'manual_pdf_uploaded_at', manual_pdf_uploaded_at,
                                'approved_form_name', approved_form_name,
                                'form_academic_year', form_academic_year,
                                'is_secure', is_secure
                            )
                        ELSE NULL END
                    ) FILTER (WHERE form_template_id IS NOT NULL),
                    '[]'::json
                ) as forms
            FROM parent_children_forms
            GROUP BY parent_id, parent_email, parent_first_name, parent_last_name, parent_address, parent_phone_number, parent_relation_type, parent_is_active, signed_status, profile_pic_url,
                     child_id, child_full_name, child_dob, child_status, child_gender, enrollment_id,
                     classroom_id, classroom_name,
                     primary_parent_id, primary_parent_first_name, primary_parent_last_name, primary_parent_email,
                     secondary_parent_id, secondary_parent_first_name, secondary_parent_last_name, secondary_parent_email
            ORDER BY parent_email, child_full_name
        ";

        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        let rows = client.query(query, &[&school_id]).await
            .map_err(|e| AppError::Database(format!("Failed to get parent details with children: {}", e)))?;

        // Group results by parent
        let mut parents_map: std::collections::HashMap<Uuid, (ParentWithChildren, bool)> = std::collections::HashMap::new();

        for row in rows {
            let parent_id: Uuid = row.get("parent_id");
            let parent_is_active: bool = row.get("parent_is_active");
            let forms_json: serde_json::Value = row.get("forms");

            // Parse forms from JSON
            let mut forms: Vec<FormStatus> = serde_json::from_value(forms_json)
                .unwrap_or_else(|_| vec![]);

            // Process each form to handle manual uploads
            let s3_base_url = std::env::var("S3_BASE_URL").unwrap_or_default();
            for form in &mut forms {
                let is_manual = form.submission_source.as_deref() == Some("manual_upload");
                if is_manual {
                    if let Some(key) = &form.manual_pdf_storage_key {
                        form.recent_pdf_link = Some(format!("{}/{}", s3_base_url.trim_end_matches('/'), key));
                    }
                    form.approved_on = None;
                }
            }

            let child = ChildWithForms {
                child_id: row.get("child_id"),
                child_full_name: row.get("child_full_name"),
                child_dob: row.get("child_dob"),
                child_status: row.get("child_status"),
                gender: row.get("child_gender"),
                enrollment_id: row.get("enrollment_id"),
                classroom_id: row.get("classroom_id"),
                classroom_name: row.get("classroom_name"),
                forms,
                primary_parent_id: row.get("primary_parent_id"),
                primary_parent_first_name: row.get("primary_parent_first_name"),
                primary_parent_last_name: row.get("primary_parent_last_name"),
                primary_parent_email: row.get("primary_parent_email"),
                secondary_parent_id: row.get("secondary_parent_id"),
                secondary_parent_first_name: row.get("secondary_parent_first_name"),
                secondary_parent_last_name: row.get("secondary_parent_last_name"),
                secondary_parent_email: row.get("secondary_parent_email"),
            };

            // Add to parent or create new parent entry
            parents_map.entry(parent_id)
                .and_modify(|(parent, _)| parent.children.push(child.clone()))
                .or_insert_with(|| (ParentWithChildren {
                    parent_id,
                    parent_email: row.get("parent_email"),
                    parent_first_name: row.get("parent_first_name"),
                    parent_last_name: row.get("parent_last_name"),
                    parent_address: row.get("parent_address"),
                    parent_phone_number: row.get("parent_phone_number"),
                    parent_relation_type: row.get("parent_relation_type"),
                    signed_status: row.get("signed_status"),
                    profile_pic_url: row.try_get("profile_pic_url").ok().flatten(),
                    children: vec![child],
                }, parent_is_active));
        }

        // Separate into active and inactive parents
        let mut active_parents: Vec<ParentWithChildren> = Vec::new();
        let mut inactive_parents: Vec<ParentWithChildren> = Vec::new();

        for (parent, is_active) in parents_map.into_values() {
            if is_active {
                active_parents.push(parent);
            } else {
                inactive_parents.push(parent);
            }
        }

        // Sort both lists
        active_parents.sort_by(|a, b| a.parent_email.cmp(&b.parent_email));
        inactive_parents.sort_by(|a, b| a.parent_email.cmp(&b.parent_email));

        Ok((active_parents, inactive_parents))
    }

    // Method for getting enrollment children with form assignments
    pub async fn get_enrollment_children_with_forms(&self, school_id: Uuid) -> ApiResult<Vec<EnrollmentChildWithForms>> {
        let query = "
            SELECT
                c.id as child_id,
                c.first_name as child_first_name,
                c.last_name as child_last_name,
                cl.name as class_name,
                u.email as primary_email,
                'active' as form_status,
                '{}' as forms,
                NULL as additional_parent_email
            FROM enrollments e
            JOIN children c ON e.child_id = c.id
            JOIN users u ON c.parent_id = u.id
            JOIN classrooms cl ON e.classroom_id = cl.id
            WHERE e.school_id = $1
                AND u.is_active = true
            ORDER BY e.created_at DESC
        ";

        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        let rows = client.query(query, &[&school_id]).await
            .map_err(|e| AppError::Database(format!("Failed to get enrollment children with forms: {}", e)))?;

        Ok(rows.into_iter().map(|row| EnrollmentChildWithForms {
            child_id: row.get("child_id"),
            child_first_name: row.get("child_first_name"),
            child_last_name: row.get("child_last_name"),
            class_name: row.get("class_name"),
            primary_email: row.get("primary_email"),
            form_status: row.get("form_status"),
            forms: serde_json::from_str(&row.get::<_, String>("forms")).unwrap_or_default(),
            additional_parent_email: row.get("additional_parent_email"),
        }).collect())
    }

    // Method for getting school forms (enrollment form details)
    pub async fn get_school_forms(&self, school_id: Uuid) -> ApiResult<Vec<SchoolFormDetails>> {
        let query = "
            SELECT
                e.id as enrollment_id,
                c.parent_id as parent_id,
                u.first_name as parent_first_name,
                u.last_name as parent_last_name,
                u.address as parent_address,
                u.phone_number as parent_phone_number,
                u.relation_type as parent_relation_type,
                c.id as child_id,
                c.first_name as child_first_name,
                c.last_name as child_last_name,
                c.gender as child_gender,
                c.birth_date as child_dob,
                c.status as child_status,
                cl.name as class_name,
                u.email as primary_email,
                COALESCE(e.status, 'pending') as form_status,
                COALESCE(
                    (
                        SELECT jsonb_object_agg(
                            ft.form_name,
                            jsonb_build_object(
                                'status', COALESCE(sfa.status, 'incomplete'),
                                'assigned_at', TO_CHAR(sfa.assigned_at, 'DD-MM-YYYY'),
                                'due_date', TO_CHAR(ft.due_date, 'DD-MM-YYYY'),
                                'assignment_id', sfa.id,
                                'is_secure', COALESCE(sfa.is_secure, false)
                            )
                        )
                        FROM student_form_assignments sfa
                        INNER JOIN form_templates ft ON sfa.form_template_id = ft.id
                        WHERE sfa.enrollment_id = e.id
                        AND sfa.child_id = c.id
                        AND (sfa.is_active = true OR sfa.is_active IS NULL)
                    ),
                    '{}'::jsonb
                ) as forms,
                NULL as additional_parent_email,
                c.secondary_parent_id as secondary_parent_id,
                sp.first_name as secondary_parent_first_name,
                sp.last_name as secondary_parent_last_name,
                sp.email as secondary_parent_email,
                sp.address as secondary_parent_address,
                sp.phone_number as secondary_parent_phone_number,
                sp.relation_type as secondary_parent_relation_type
            FROM enrollments e
            JOIN children c ON e.child_id = c.id
            JOIN users u ON c.parent_id = u.id
            LEFT JOIN users sp ON c.secondary_parent_id = sp.id
            JOIN classrooms cl ON e.classroom_id = cl.id
            WHERE e.school_id = $1
                AND u.is_active = true
            ORDER BY e.created_at DESC
        ";

        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        let rows = client.query(query, &[&school_id]).await
            .map_err(|e| AppError::Database(format!("Failed to get school forms: {}", e)))?;

        Ok(rows.into_iter().map(|row| SchoolFormDetails {
            enrollment_id: row.get("enrollment_id"),
            parent_id: row.get("parent_id"),
            parent_first_name: row.get("parent_first_name"),
            parent_last_name: row.get("parent_last_name"),
            parent_address: row.get("parent_address"),
            parent_phone_number: row.get("parent_phone_number"),
            parent_relation_type: row.get("parent_relation_type"),
            child_id: row.get("child_id"),
            child_first_name: row.get("child_first_name"),
            child_last_name: row.get("child_last_name"),
            child_gender: row.get("child_gender"),
            child_dob: row.get("child_dob"),
            child_status: row.get("child_status"),
            class_name: row.get("class_name"),
            primary_email: row.get("primary_email"),
            form_status: row.get("form_status"),
            forms: row.get("forms"),
            additional_parent_email: row.get("additional_parent_email"),
            secondary_parent_id: row.get("secondary_parent_id"),
            secondary_parent_first_name: row.get("secondary_parent_first_name"),
            secondary_parent_last_name: row.get("secondary_parent_last_name"),
            secondary_parent_email: row.get("secondary_parent_email"),
            secondary_parent_address: row.get("secondary_parent_address"),
            secondary_parent_phone_number: row.get("secondary_parent_phone_number"),
            secondary_parent_relation_type: row.get("secondary_parent_relation_type"),
        }).collect())
    }

    // Method for getting class-based enrollments (filtered by both school_id and class_id)
    pub async fn get_class_based_enrollments(&self, school_id: Uuid, class_id: Uuid) -> ApiResult<Vec<SchoolFormDetails>> {
        let query = "
            SELECT
                e.id as enrollment_id,
                c.parent_id as parent_id,
                u.first_name as parent_first_name,
                u.last_name as parent_last_name,
                u.address as parent_address,
                u.phone_number as parent_phone_number,
                u.relation_type as parent_relation_type,
                c.id as child_id,
                c.first_name as child_first_name,
                c.last_name as child_last_name,
                c.gender as child_gender,
                c.birth_date as child_dob,
                c.status as child_status,
                cl.name as class_name,
                u.email as primary_email,
                COALESCE(e.status, 'pending') as form_status,
                COALESCE(e.application_status, '{}') as forms,
                NULL as additional_parent_email,
                c.secondary_parent_id as secondary_parent_id,
                sp.first_name as secondary_parent_first_name,
                sp.last_name as secondary_parent_last_name,
                sp.email as secondary_parent_email,
                sp.address as secondary_parent_address,
                sp.phone_number as secondary_parent_phone_number,
                sp.relation_type as secondary_parent_relation_type
            FROM enrollments e
            JOIN children c ON e.child_id = c.id
            JOIN users u ON c.parent_id = u.id
            LEFT JOIN users sp ON c.secondary_parent_id = sp.id
            JOIN classrooms cl ON e.classroom_id = cl.id
            WHERE e.school_id = $1
                AND e.classroom_id = $2
                AND u.is_active = true
            ORDER BY e.created_at DESC
        ";

        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        let rows = client.query(query, &[&school_id, &class_id]).await
            .map_err(|e| AppError::Database(format!("Failed to get class-based enrollments: {}", e)))?;

        Ok(rows.into_iter().map(|row| SchoolFormDetails {
            enrollment_id: row.get("enrollment_id"),
            parent_id: row.get("parent_id"),
            parent_first_name: row.get("parent_first_name"),
            parent_last_name: row.get("parent_last_name"),
            parent_address: row.get("parent_address"),
            parent_phone_number: row.get("parent_phone_number"),
            parent_relation_type: row.get("parent_relation_type"),
            child_id: row.get("child_id"),
            child_first_name: row.get("child_first_name"),
            child_last_name: row.get("child_last_name"),
            child_gender: row.get("child_gender"),
            child_dob: row.get("child_dob"),
            child_status: row.get("child_status"),
            class_name: row.get("class_name"),
            primary_email: row.get("primary_email"),
            form_status: row.get("form_status"),
            forms: row.get("forms"),
            additional_parent_email: row.get("additional_parent_email"),
            secondary_parent_id: row.get("secondary_parent_id"),
            secondary_parent_first_name: row.get("secondary_parent_first_name"),
            secondary_parent_last_name: row.get("secondary_parent_last_name"),
            secondary_parent_email: row.get("secondary_parent_email"),
            secondary_parent_address: row.get("secondary_parent_address"),
            secondary_parent_phone_number: row.get("secondary_parent_phone_number"),
            secondary_parent_relation_type: row.get("secondary_parent_relation_type"),
        }).collect())
    }

    // Method for getting class-wise child count
    pub async fn get_class_wise_count(&self, school_id: Uuid) -> ApiResult<Vec<ClassWiseCount>> {
        let query = "
            SELECT
                cl.id as class_id,
                cl.name as class_name,
                COUNT(DISTINCT e.id) as count,
                COALESCE(
                    (
                        SELECT json_object_agg(cfo.form_template_id, ft.form_name)
                        FROM class_form_overrides cfo
                        JOIN form_templates ft ON ft.id = cfo.form_template_id AND ft.is_active = true
                        WHERE cfo.classroom_id = cl.id
                          AND cfo.school_id = cl.school_id
                          AND cfo.is_active = true
                    ),
                    '{}'::json
                ) as forms
            FROM classrooms cl
            LEFT JOIN enrollments e ON e.classroom_id = cl.id
            WHERE cl.school_id = $1 AND (cl.is_active = true OR cl.is_active IS NULL)
            GROUP BY cl.id, cl.name
            ORDER BY cl.name
        ";

        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        let rows = client.query(query, &[&school_id]).await
            .map_err(|e| AppError::Database(format!("Failed to get class-wise count: {}", e)))?;

        Ok(rows.into_iter().map(|row| ClassWiseCount {
            class_id: row.get("class_id"),
            class_name: row.get("class_name"),
            count: row.get("count"),
            forms: row.get("forms"),
        }).collect())
    }

    // Get parent details by parent ID with children and forms
    pub async fn get_parent_details_by_id(&self, parent_id: Uuid) -> ApiResult<Vec<ParentDetailsRow>> {
        let query = "
            SELECT
                u.id as parent_id,
                u.email as parent_email,
                u.first_name as parent_first_name,
                u.last_name as parent_last_name,
                u.phone_number as parent_phone_number,
                u.address as parent_address,
                u.relation_type as parent_relation_type,
                CASE WHEN au.raw_user_meta_data->>'password_set' = 'true' OR au.raw_app_meta_data->>'provider' = 'google' THEN 'signed' ELSE 'not signed' END as signed_status,
                c.id as child_id,
                c.first_name as child_first_name,
                c.last_name as child_last_name,
                c.birth_date as child_dob,
                c.status as child_status,
                c.gender as child_gender,
                c.parent_id as child_parent_id,
                c.secondary_parent_id as child_secondary_parent_id,
                e.id as enrollment_id,
                cl.id as classroom_id,
                cl.name as classroom_name,
                sfa.id as student_form_assignment_id,
                ft.id as form_template_id,
                ft.form_name,
                ft.fillout_form_id,
                ft.due_date,
                sfa.status,
                sfa.is_required,
                sfa.is_secure,
                sfa.recent_edit_link,
                sfa.recent_pdf_link,
                sfa.approved_by,
                sfa.approved_on,
                sfa.assigned_at,
                sfa.submission_source,
                sfa.manual_pdf_storage_key,
                sfa.manual_pdf_uploaded_at,
                sfa.approved_form_name,
                sfa.form_academic_year
            FROM users u
            LEFT JOIN auth.users au ON au.email = u.email
            LEFT JOIN children c ON c.parent_id = u.id OR c.secondary_parent_id = u.id
            LEFT JOIN enrollments e ON e.child_id = c.id AND (e.is_active = true OR e.is_active IS NULL)
            LEFT JOIN classrooms cl ON cl.id = e.classroom_id
            LEFT JOIN student_form_assignments sfa ON sfa.enrollment_id = e.id AND (sfa.is_active = true OR sfa.is_active IS NULL)
            LEFT JOIN form_templates ft ON ft.id = sfa.form_template_id
            WHERE u.id = $1
                AND u.role IN ('Parent', 'primary-parent', 'secondary-parent')
                AND (u.is_active = true OR u.is_active IS NULL)
            ORDER BY c.id, CASE WHEN e.is_active = true THEN 0 ELSE 1 END, sfa.id";

        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        let rows = client.query(query, &[&parent_id]).await
            .map_err(|e| AppError::Database(format!("Failed to get parent details: {}", e)))?;

        if rows.is_empty() {
            return Err(AppError::NotFound(format!("Parent with ID {} not found", parent_id)));
        }

        Ok(rows.into_iter().map(|row| ParentDetailsRow {
            parent_id: row.get("parent_id"),
            parent_email: row.get("parent_email"),
            parent_first_name: row.get("parent_first_name"),
            parent_last_name: row.get("parent_last_name"),
            parent_phone_number: row.get("parent_phone_number"),
            parent_address: row.get("parent_address"),
            parent_relation_type: row.get("parent_relation_type"),
            signed_status: row.get("signed_status"),
            child_id: row.get("child_id"),
            child_first_name: row.get("child_first_name"),
            child_last_name: row.get("child_last_name"),
            child_dob: row.get("child_dob"),
            child_status: row.get("child_status"),
            child_gender: row.get("child_gender"),
            child_parent_id: row.get("child_parent_id"),
            child_secondary_parent_id: row.get("child_secondary_parent_id"),
            enrollment_id: row.get("enrollment_id"),
            classroom_id: row.get("classroom_id"),
            classroom_name: row.get("classroom_name"),
            student_form_assignment_id: row.get("student_form_assignment_id"),
            form_template_id: row.get("form_template_id"),
            form_name: row.get("form_name"),
            fillout_form_id: row.get("fillout_form_id"),
            due_date: row.get("due_date"),
            status: row.get("status"),
            is_required: row.get("is_required"),
            is_secure: row.get("is_secure"),
            recent_edit_link: row.get("recent_edit_link"),
            recent_pdf_link: row.get("recent_pdf_link"),
            approved_by: row.get("approved_by"),
            approved_on: row.get("approved_on"),
            assigned_at: row.get("assigned_at"),
            submission_source: row.get("submission_source"),
            manual_pdf_storage_key: row.get("manual_pdf_storage_key"),
            manual_pdf_uploaded_at: row.get("manual_pdf_uploaded_at"),
            approved_form_name: row.get("approved_form_name"),
            form_academic_year: row.get("form_academic_year"),
        }).collect())
    }

    // Deactivate parent and all related children and enrollments
    pub async fn deactivate_parent(&self, parent_id: Uuid) -> ApiResult<DeactivateParentResponse> {
        let mut client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        // Start transaction
        let transaction = client.transaction().await
            .map_err(|e| AppError::Database(format!("Failed to start transaction: {}", e)))?;

        // Step 1: Deactivate enrollments for all children of this parent
        let enrollment_query = "
            UPDATE enrollments e
            SET is_active = false, updated_at = NOW()
            FROM children c
            WHERE e.child_id = c.id AND c.parent_id = $1
            RETURNING e.id
        ";

        let enrollment_rows = transaction.query(enrollment_query, &[&parent_id]).await
            .map_err(|e| AppError::Database(format!("Failed to deactivate enrollments: {}", e)))?;

        let deactivated_enrollments_count = enrollment_rows.len();

        // Step 2: Deactivate all children of this parent
        let children_query = "
            UPDATE children
            SET is_active = false, updated_at = NOW()
            WHERE parent_id = $1
            RETURNING id
        ";

        let children_rows = transaction.query(children_query, &[&parent_id]).await
            .map_err(|e| AppError::Database(format!("Failed to deactivate children: {}", e)))?;

        let deactivated_children_count = children_rows.len();

        // Step 3: Deactivate the parent user
        let parent_query = "
            UPDATE users
            SET is_active = false, updated_at = NOW()
            WHERE id = $1 AND role = 'Parent'
            RETURNING id
        ";

        let parent_rows = transaction.query(parent_query, &[&parent_id]).await
            .map_err(|e| AppError::Database(format!("Failed to deactivate parent: {}", e)))?;

        if parent_rows.is_empty() {
            return Err(AppError::NotFound(format!("Parent with ID {} not found", parent_id)));
        }

        // Commit transaction
        transaction.commit().await
            .map_err(|e| AppError::Database(format!("Failed to commit transaction: {}", e)))?;

        Ok(DeactivateParentResponse {
            parent_id,
            deactivated_children_count,
            deactivated_enrollments_count,
            message: "Parent and related records deactivated successfully".to_string(),
        })
    }

    // Activate parent and all related children and enrollments
    pub async fn activate_parent(&self, parent_id: Uuid) -> ApiResult<ActivateParentResponse> {
        let mut client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        // Start transaction
        let transaction = client.transaction().await
            .map_err(|e| AppError::Database(format!("Failed to start transaction: {}", e)))?;

        // Step 1: Activate enrollments for all children of this parent
        let enrollment_query = "
            UPDATE enrollments e
            SET is_active = true, updated_at = NOW()
            FROM children c
            WHERE e.child_id = c.id AND c.parent_id = $1
            RETURNING e.id
        ";

        let enrollment_rows = transaction.query(enrollment_query, &[&parent_id]).await
            .map_err(|e| AppError::Database(format!("Failed to activate enrollments: {}", e)))?;

        let activated_enrollments_count = enrollment_rows.len();

        // Step 2: Activate all children of this parent
        let children_query = "
            UPDATE children
            SET is_active = true, updated_at = NOW()
            WHERE parent_id = $1
            RETURNING id
        ";

        let children_rows = transaction.query(children_query, &[&parent_id]).await
            .map_err(|e| AppError::Database(format!("Failed to activate children: {}", e)))?;

        let activated_children_count = children_rows.len();

        // Step 3: Activate the parent user
        let parent_query = "
            UPDATE users
            SET is_active = true, updated_at = NOW()
            WHERE id = $1 AND role = 'Parent'
            RETURNING id
        ";

        let parent_rows = transaction.query(parent_query, &[&parent_id]).await
            .map_err(|e| AppError::Database(format!("Failed to activate parent: {}", e)))?;

        if parent_rows.is_empty() {
            return Err(AppError::NotFound(format!("Parent with ID {} not found", parent_id)));
        }

        // Commit transaction
        transaction.commit().await
            .map_err(|e| AppError::Database(format!("Failed to commit transaction: {}", e)))?;

        Ok(ActivateParentResponse {
            parent_id,
            activated_children_count,
            activated_enrollments_count,
            message: "Parent and related records activated successfully".to_string(),
        })
    }

    // Update child status (admin only - no validation, accepts any status value)
    pub async fn update_child_status(&self, child_id: Uuid, status: &str) -> ApiResult<crate::models::enrollment::UpdateChildStatusResponse> {
        self.execute_with_connection(|client| async move {
            let query = "
                UPDATE children
                SET status = $1, updated_at = NOW()
                WHERE id = $2
                RETURNING id, status, updated_at
            ";

            let row = client.query_one(query, &[&status, &child_id]).await
                .map_err(|e| AppError::Database(format!("Failed to update child status: {}", e)))?;

            Ok(crate::models::enrollment::UpdateChildStatusResponse {
                child_id: row.get("id"),
                status: row.get("status"),
                updated_at: row.get("updated_at"),
                message: "Child status updated successfully".to_string(),
            })
        }).await
    }

    pub async fn update_child_info(
        &self,
        child_id: Uuid,
        school_id: Uuid,
        first_name: Option<&str>,
        last_name: Option<&str>,
        gender: Option<&str>,
        birth_date: Option<chrono::NaiveDate>,
    ) -> ApiResult<()> {
        self.execute_with_connection(|client| async move {
            client.execute(
                "UPDATE public.children \
                 SET first_name = COALESCE($3, first_name), \
                     last_name  = COALESCE($4, last_name), \
                     gender     = COALESCE($5, gender), \
                     birth_date = COALESCE($6, birth_date), \
                     updated_at = NOW() \
                 WHERE id = $1 AND school_id = $2",
                &[&child_id, &school_id, &first_name, &last_name, &gender, &birth_date],
            ).await
            .map_err(|e| AppError::Database(format!("Failed to update child info: {}", e)))?;
            Ok(())
        }).await
    }

    // ==========================================
    // EMAIL NOTIFICATION CONTEXT HELPERS
    // See docs/EMAIL_NOTIFICATIONS.md
    // ==========================================

    /// Returns the classroom's name for a given classroom_id. Used to enrich notification emails.
    pub async fn get_classroom_name(&self, classroom_id: Uuid) -> ApiResult<String> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;
        let row = client
            .query_one("SELECT name FROM classrooms WHERE id = $1", &[&classroom_id])
            .await
            .map_err(|e| AppError::Database(format!("Failed to fetch classroom name: {}", e)))?;
        Ok(row.get("name"))
    }

    /// Returns the school's name for a given school_id. Used to enrich notification emails.
    pub async fn get_school_name(&self, school_id: Uuid) -> ApiResult<String> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;
        let row = client
            .query_one("SELECT name FROM schools WHERE id = $1", &[&school_id])
            .await
            .map_err(|e| AppError::Database(format!("Failed to fetch school name: {}", e)))?;
        Ok(row.get("name"))
    }

    /// Returns (parent_first_name, parent_last_name, parent_email, secondary_email_opt,
    /// child_first_name, child_last_name, school_id) for a child.
    /// Used by the archive-child notification flow where the controller only has child_id.
    pub async fn get_child_notification_context(
        &self,
        child_id: Uuid,
    ) -> ApiResult<ChildNotificationContext> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;
        let row = client
            .query_one(
                r#"
                SELECT
                    c.first_name AS child_first_name,
                    c.last_name AS child_last_name,
                    c.school_id AS school_id,
                    p.id AS parent_id,
                    p.first_name AS parent_first_name,
                    p.last_name AS parent_last_name,
                    p.email AS parent_email,
                    sp.id AS secondary_parent_id,
                    sp.email AS secondary_parent_email,
                    cl.name AS classroom_name
                FROM children c
                INNER JOIN users p ON p.id = c.parent_id
                LEFT JOIN users sp ON sp.id = c.secondary_parent_id
                LEFT JOIN enrollments e ON e.child_id = c.id AND COALESCE(e.is_active, true) = true
                LEFT JOIN classrooms cl ON cl.id = e.classroom_id
                WHERE c.id = $1
                LIMIT 1
                "#,
                &[&child_id],
            )
            .await
            .map_err(|e| AppError::Database(format!("Failed to fetch child context: {}", e)))?;

        Ok(ChildNotificationContext {
            child_first_name: row.get("child_first_name"),
            child_last_name: row.get("child_last_name"),
            school_id: row.get("school_id"),
            parent_id: row.get("parent_id"),
            parent_first_name: row.get("parent_first_name"),
            parent_last_name: row.get("parent_last_name"),
            parent_email: row.get("parent_email"),
            secondary_parent_id: row.get("secondary_parent_id"),
            secondary_parent_email: row.get("secondary_parent_email"),
            classroom_name: row.get("classroom_name"),
        })
    }

    // ==========================================
    // CLASS TRANSITIONS DAO METHODS
    // ==========================================

    /// Get enrollment with classroom and child details
    pub async fn get_enrollment_with_classroom(
        &self,
        enrollment_id: Uuid,
        school_id: Uuid,
    ) -> ApiResult<EnrollmentWithClassroom> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        // If school_id is nil (API key access with SuperAdmin), skip school check
        let (query, params): (&str, Vec<&(dyn tokio_postgres::types::ToSql + Sync)>) = if school_id.is_nil() {
            (
                r#"
                    SELECT
                        e.id AS enrollment_id,
                        e.child_id,
                        e.classroom_id,
                        c.first_name AS child_first_name,
                        c.last_name AS child_last_name
                    FROM enrollments e
                    INNER JOIN children c ON e.child_id = c.id
                    WHERE e.id = $1
                        AND e.is_active = true
                "#,
                vec![&enrollment_id],
            )
        } else {
            (
                r#"
                    SELECT
                        e.id AS enrollment_id,
                        e.child_id,
                        e.classroom_id,
                        c.first_name AS child_first_name,
                        c.last_name AS child_last_name
                    FROM enrollments e
                    INNER JOIN children c ON e.child_id = c.id
                    WHERE e.id = $1
                        AND e.school_id = $2
                        AND e.is_active = true
                "#,
                vec![&enrollment_id, &school_id],
            )
        };

        let row = client
            .query_one(query, &params[..])
            .await
            .map_err(|_| AppError::NotFound("Enrollment not found".to_string()))?;

        Ok(EnrollmentWithClassroom {
            enrollment_id: row.get("enrollment_id"),
            child_id: row.get("child_id"),
            classroom_id: row.get("classroom_id"),
            child_first_name: row.get("child_first_name"),
            child_last_name: row.get("child_last_name"),
        })
    }

    /// Get classroom by ID
    pub async fn get_classroom_by_id(&self, classroom_id: Uuid) -> ApiResult<ClassroomInfo> {
        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        let query = r#"
            SELECT id, name
            FROM classrooms
            WHERE id = $1 AND is_active = true
        "#;

        let row = client
            .query_one(query, &[&classroom_id])
            .await
            .map_err(|_| AppError::NotFound("Classroom not found".to_string()))?;

        Ok(ClassroomInfo {
            id: row.get("id"),
            name: row.get("name"),
        })
    }

    /// Update enrollment classroom (trigger will create transition record)
    pub async fn update_enrollment_classroom(
        &self,
        enrollment_id: Uuid,
        new_classroom_id: Uuid,
        effective_date: Option<chrono::NaiveDateTime>,
    ) -> ApiResult<()> {
        let query = "UPDATE enrollments
                     SET classroom_id = $1, updated_at = COALESCE($2, NOW())
                     WHERE id = $3";

        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        client.execute(query, &[&new_classroom_id, &effective_date, &enrollment_id]).await
            .map_err(|e| AppError::Database(format!("Failed to update enrollment classroom: {}", e)))?;

        Ok(())
    }

    /// Update enrollment classroom with user context in a single transaction
    /// This ensures the database trigger can capture the changed_by user
    pub async fn update_enrollment_classroom_with_user_context(
        &self,
        enrollment_id: Uuid,
        new_classroom_id: Uuid,
        _effective_date: Option<chrono::NaiveDateTime>,
        changed_by_user_id: Uuid,
    ) -> ApiResult<()> {
        self.execute_with_connection(|mut client| async move {
            // Start transaction
            let transaction = client.transaction().await
                .map_err(|e| AppError::Database(format!("Failed to start transaction: {}", e)))?;

            // SET LOCAL - must use string formatting because PostgreSQL doesn't support $N in SET commands
            // Safe: UUID is validated type, no SQL injection possible
            let set_context_query = format!("SET LOCAL app.current_user_id = '{}'", changed_by_user_id);
            transaction.execute(&set_context_query, &[]).await
                .map_err(|e| AppError::Database(format!("Failed to set user context: {}", e)))?;

            // UPDATE enrollments - trigger will fire and read app.current_user_id
            // Note: updated_at always uses NOW() as it represents when the record was modified
            let update_query = "UPDATE enrollments
                               SET classroom_id = $1, updated_at = NOW()
                               WHERE id = $2";

            transaction.execute(update_query, &[&new_classroom_id, &enrollment_id]).await
                .map_err(|e| AppError::Database(format!("Failed to update enrollment classroom: {}", e)))?;

            // Commit transaction
            transaction.commit().await
                .map_err(|e| AppError::Database(format!("Failed to commit transaction: {}", e)))?;

            Ok(())
        }).await
    }

    /// Get latest transition for enrollment
    pub async fn get_latest_transition_for_enrollment(
        &self,
        enrollment_id: Uuid
    ) -> ApiResult<crate::models::enrollment::ClassTransition> {
        let query = "SELECT id, enrollment_id, child_id, school_id,
                            from_classroom_id, to_classroom_id, changed_by, reason,
                            transitioned_at, created_at
                     FROM class_transitions
                     WHERE enrollment_id = $1 AND is_active = true
                     ORDER BY transitioned_at DESC, created_at DESC, id DESC
                     LIMIT 1";

        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        let rows = client.query(query, &[&enrollment_id]).await
            .map_err(|e| AppError::Database(format!("Failed to query transitions: {}", e)))?;

        if rows.is_empty() {
            return Err(AppError::NotFound(format!(
                "No class transitions found for enrollment {}",
                enrollment_id
            )));
        }

        // If multiple rows exist, log warning but continue with first (most recent)
        if rows.len() > 1 {
            println!("[WARN] Found {} active transitions for enrollment {}. Using most recent.",
                rows.len(), enrollment_id);
        }

        let row = &rows[0];

        Ok(crate::models::enrollment::ClassTransition {
            id: row.get("id"),
            enrollment_id: row.get("enrollment_id"),
            child_id: row.get("child_id"),
            school_id: row.get("school_id"),
            from_classroom_id: row.get("from_classroom_id"),
            to_classroom_id: row.get("to_classroom_id"),
            changed_by: row.get("changed_by"),
            reason: row.get("reason"),
            transitioned_at: row.get("transitioned_at"),
            created_at: row.get("created_at"),
        })
    }

    /// Check if any active transitions exist for an enrollment
    /// Used to determine if we should allow promoting to the same classroom (backfilling scenario)
    pub async fn has_any_transitions_for_enrollment(
        &self,
        enrollment_id: Uuid
    ) -> ApiResult<bool> {
        let query = "SELECT EXISTS(
            SELECT 1 FROM class_transitions
            WHERE enrollment_id = $1 AND is_active = true
        ) as has_transitions";

        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        let row = client.query_one(query, &[&enrollment_id]).await
            .map_err(|e| AppError::Database(format!("Failed to check transitions: {}", e)))?;

        Ok(row.get("has_transitions"))
    }

    /// Update transition reason
    pub async fn update_transition_reason(
        &self,
        transition_id: Uuid,
        reason: &str
    ) -> ApiResult<()> {
        let query = "UPDATE class_transitions SET reason = $1 WHERE id = $2";

        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        client.execute(query, &[&reason, &transition_id]).await
            .map_err(|e| AppError::Database(format!("Failed to update transition reason: {}", e)))?;

        Ok(())
    }

    /// Get transition by ID
    pub async fn get_transition_by_id(
        &self,
        transition_id: Uuid,
        school_id: Uuid
    ) -> ApiResult<crate::models::enrollment::ClassTransition> {
        let query = "SELECT id, enrollment_id, child_id, school_id,
                            from_classroom_id, to_classroom_id, changed_by, reason,
                            transitioned_at, created_at
                     FROM class_transitions
                     WHERE id = $1 AND school_id = $2 AND is_active = true";

        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        let row = client.query_opt(query, &[&transition_id, &school_id]).await
            .map_err(|e| AppError::Database(format!("Failed to get transition: {}", e)))?
            .ok_or_else(|| AppError::NotFound("Transition record not found".to_string()))?;

        Ok(crate::models::enrollment::ClassTransition {
            id: row.get("id"),
            enrollment_id: row.get("enrollment_id"),
            child_id: row.get("child_id"),
            school_id: row.get("school_id"),
            from_classroom_id: row.get("from_classroom_id"),
            to_classroom_id: row.get("to_classroom_id"),
            changed_by: row.get("changed_by"),
            reason: row.get("reason"),
            transitioned_at: row.get("transitioned_at"),
            created_at: row.get("created_at"),
        })
    }

    /// Update transition record fields (NO trigger, direct UPDATE)
    pub async fn update_transition_record(
        &self,
        transition_id: Uuid,
        to_classroom_id: Option<Uuid>,
        reason: Option<String>,
        transitioned_at: Option<chrono::NaiveDateTime>,
    ) -> ApiResult<crate::models::enrollment::ClassTransition> {
        let query = "UPDATE class_transitions
                     SET to_classroom_id = COALESCE($1, to_classroom_id),
                         reason = COALESCE($2, reason),
                         transitioned_at = COALESCE($3, transitioned_at)
                     WHERE id = $4
                     RETURNING id, enrollment_id, child_id, school_id,
                               from_classroom_id, to_classroom_id, changed_by, reason,
                               transitioned_at, created_at";

        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        let row = client.query_one(query, &[&to_classroom_id, &reason, &transitioned_at, &transition_id]).await
            .map_err(|e| AppError::Database(format!("Failed to update transition record: {}", e)))?;

        Ok(crate::models::enrollment::ClassTransition {
            id: row.get("id"),
            enrollment_id: row.get("enrollment_id"),
            child_id: row.get("child_id"),
            school_id: row.get("school_id"),
            from_classroom_id: row.get("from_classroom_id"),
            to_classroom_id: row.get("to_classroom_id"),
            changed_by: row.get("changed_by"),
            reason: row.get("reason"),
            transitioned_at: row.get("transitioned_at"),
            created_at: row.get("created_at"),
        })
    }

    /// Update enrollment classroom WITHOUT creating a class_transitions record (direct correction).
    /// Uses SET LOCAL app.skip_transition = 'true' so the DB trigger skips the insert.
    pub async fn update_enrollment_classroom_direct(
        &self,
        enrollment_id: Uuid,
        new_classroom_id: Uuid,
    ) -> ApiResult<()> {
        self.execute_with_connection(|mut client| async move {
            let tx = client.transaction().await
                .map_err(|e| AppError::Database(format!("Failed to start transaction: {}", e)))?;

            tx.execute("SET LOCAL app.skip_transition = 'true'", &[]).await
                .map_err(|e| AppError::Database(format!("Failed to set skip flag: {}", e)))?;

            tx.execute(
                "UPDATE enrollments SET classroom_id = $1, updated_at = NOW() WHERE id = $2",
                &[&new_classroom_id, &enrollment_id],
            ).await
                .map_err(|e| AppError::Database(format!("Failed to update enrollment classroom: {}", e)))?;

            tx.commit().await
                .map_err(|e| AppError::Database(format!("Failed to commit: {}", e)))?;

            Ok(())
        }).await
    }

    /// Store a 7-day invite token for any user (parent, admin, teacher, superadmin)
    pub async fn create_invite_token(&self, email: &str, role: &str, school_id: Uuid) -> ApiResult<Uuid> {
        use tokio::time::{timeout, Duration};

        let client_result = timeout(Duration::from_secs(5), self.pool.get()).await;
        let client = match client_result {
            Ok(c) => c.map_err(|e| AppError::Database(format!("Failed to get db connection for invite token: {}", e)))?,
            Err(_) => return Err(AppError::Database("Timeout getting db connection for invite token".to_string())),
        };

        let row = client
            .query_one(
                "INSERT INTO user_invitations (user_email, role, school_id) VALUES ($1, $2, $3) RETURNING token",
                &[&email, &role, &school_id],
            )
            .await
            .map_err(|e| AppError::Database(format!("Failed to create invite token: {}", e)))?;

        Ok(row.get("token"))
    }

    /// Look up an invite by its token.
    /// Returns Some((email, is_valid)) where is_valid=true means within the 7-day window.
    /// Returns None if the token does not exist.
    /// Returns (user_email, is_valid, is_used).
    /// is_valid = token not yet expired; is_used = user has set their password (trigger set used_at).
    pub async fn get_invite_by_token(&self, token: Uuid) -> ApiResult<Option<(String, bool, bool)>> {
        use tokio::time::{timeout, Duration};

        let client_result = timeout(Duration::from_secs(5), self.pool.get()).await;
        let client = match client_result {
            Ok(c) => c.map_err(|e| AppError::Database(format!("Failed to get db connection for invite lookup: {}", e)))?,
            Err(_) => return Err(AppError::Database("Timeout getting db connection for invite lookup".to_string())),
        };

        let row = client
            .query_opt(
                "SELECT user_email, \
                        (expires_at > NOW()) AS is_valid, \
                        (used_at IS NOT NULL) AS is_used \
                 FROM user_invitations WHERE token = $1",
                &[&token],
            )
            .await
            .map_err(|e| AppError::Database(format!("Failed to look up invite token: {}", e)))?;

        match row {
            None => Ok(None),
            Some(r) => Ok(Some((r.get("user_email"), r.get("is_valid"), r.get("is_used")))),
        }
    }

    /// Get child by ID
    pub async fn get_child_by_id(&self, child_id: Uuid) -> ApiResult<crate::models::enrollment::ChildDetails> {
        let query = "SELECT id, parent_id, secondary_parent_id, school_id, first_name, last_name, birth_date, gender, status, created_at
                     FROM children
                     WHERE id = $1 AND is_active = true";

        let client = self.pool.get().await
            .map_err(|e| AppError::Database(format!("Failed to get database connection: {}", e)))?;

        let row = client.query_opt(query, &[&child_id]).await
            .map_err(|e| AppError::Database(format!("Failed to get child: {}", e)))?
            .ok_or_else(|| AppError::NotFound("Child not found".to_string()))?;

        Ok(crate::models::enrollment::ChildDetails {
            id: row.get("id"),
            parent_id: row.get("parent_id"),
            secondary_parent_id: row.get("secondary_parent_id"),
            school_id: row.get("school_id"),
            first_name: row.get("first_name"),
            last_name: row.get("last_name"),
            birth_date: row.get("birth_date"),
            gender: row.get("gender"),
            status: row.get("status"),
            created_at: row.get("created_at"),
        })
    }

    pub async fn get_child_by_name_and_school(
        &self,
        full_name: &str,
        school_id: Uuid,
    ) -> ApiResult<Option<Uuid>> {
        let full_name = full_name.to_string();
        self.execute_with_connection(|client| async move {
            let row = client.query_opt(
                "SELECT id FROM children \
                 WHERE LOWER(\
                   REPLACE(REPLACE(REPLACE(\
                     first_name || ' ' || last_name, \
                     chr(8217), chr(39)), chr(8216), chr(39)), chr(700), chr(39))\
                 ) = LOWER(\
                   REPLACE(REPLACE(REPLACE(\
                     $1::text, \
                     chr(8217), chr(39)), chr(8216), chr(39)), chr(700), chr(39))\
                 ) \
                   AND school_id = $2 \
                   AND (is_active = true OR is_active IS NULL) \
                 LIMIT 1",
                &[&full_name, &school_id],
            ).await
            .map_err(|e| AppError::Database(format!("Failed to look up child by name: {}", e)))?;
            Ok(row.map(|r| r.get("id")))
        }).await
    }

    pub async fn update_parent_full(
        &self,
        parent_id: Uuid,
        school_id: Uuid,
        first_name: Option<&str>,
        last_name: Option<&str>,
        phone_number: Option<&str>,
        address: Option<&str>,
        relation_type: Option<&str>,
    ) -> ApiResult<()> {
        self.execute_with_connection(|client| async move {
            client.execute(
                "UPDATE public.users \
                 SET first_name    = COALESCE($3, first_name), \
                     last_name     = COALESCE($4, last_name), \
                     phone_number  = COALESCE($5, phone_number), \
                     address       = COALESCE($6, address), \
                     relation_type = COALESCE(UPPER($7), relation_type), \
                     updated_at    = NOW() \
                 WHERE id = $1 AND school_id = $2",
                &[&parent_id, &school_id, &first_name, &last_name, &phone_number, &address, &relation_type],
            ).await
            .map_err(|e| AppError::Database(format!("Failed to update parent: {}", e)))?;
            Ok(())
        }).await
    }

    pub async fn get_child_info_by_enrollment(
        &self,
        enrollment_id: Uuid,
        school_id: Uuid,
    ) -> ApiResult<(Uuid, String)> {
        self.execute_with_connection(|client| async move {
            let row = client.query_opt(
                "SELECT ch.id as child_id, u.email as primary_email \
                 FROM enrollments e \
                 JOIN children ch ON ch.id = e.child_id \
                 JOIN users u ON u.id = ch.parent_id \
                 WHERE e.id = $1 AND e.school_id = $2 AND e.is_active = true \
                 LIMIT 1",
                &[&enrollment_id, &school_id],
            ).await
            .map_err(|e| AppError::Database(format!("Failed to get enrollment info: {}", e)))?;
            match row {
                Some(r) => Ok((r.get("child_id"), r.get("primary_email"))),
                None => Err(AppError::NotFound("Enrollment not found".to_string())),
            }
        }).await
    }

    pub async fn set_child_secondary_parent(
        &self,
        child_id: Uuid,
        secondary_parent_id: Uuid,
    ) -> ApiResult<()> {
        self.execute_with_connection(|client| async move {
            client.execute(
                "UPDATE children SET secondary_parent_id = $2, updated_at = NOW() WHERE id = $1",
                &[&child_id, &secondary_parent_id],
            ).await
            .map_err(|e| AppError::Database(format!("Failed to set secondary parent on child: {}", e)))?;
            Ok(())
        }).await
    }

    pub async fn update_user_profile_pic_url(&self, user_id: Uuid, url: &str) -> ApiResult<()> {
        self.execute_with_connection(|client| async move {
            client.execute(
                "UPDATE users SET profile_pic_url = $1 WHERE id = $2",
                &[&url, &user_id],
            ).await
            .map_err(|e| AppError::Database(format!("Failed to update profile pic url: {}", e)))?;
            Ok(())
        }).await
    }
}