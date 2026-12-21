use deadpool_postgres::Pool;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::nav_counts::{AdminNavCounts, MyNavCounts};

#[derive(Clone)]
pub struct NavCountsDao {
    pool: Pool,
}

impl NavCountsDao {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }

    /// Six COUNT(*) subqueries in one round-trip for admin badge counts.
    pub async fn get_admin_counts(&self, school_id: Uuid, user_id: Uuid) -> Result<AdminNavCounts, AppError> {
        let client = self.pool.get().await
            .map_err(|e: deadpool_postgres::PoolError| AppError::Database(e.to_string()))?;
        let row = client.query_one(
            r#"
            SELECT
              (SELECT COUNT(*) FROM student_form_assignments sfa
               JOIN children c ON c.id = sfa.child_id
               JOIN users u ON u.id = c.parent_id
               WHERE sfa.school_id = $1 AND sfa.status IN ('incomplete', 'rejected')
                 AND COALESCE(sfa.is_active, true) = true AND u.is_active = true)   AS student_forms_due,
              (SELECT COUNT(*) FROM student_form_assignments sfa
               JOIN children c ON c.id = sfa.child_id
               JOIN users u ON u.id = c.parent_id
               WHERE sfa.school_id = $1 AND sfa.status IN ('in_progress', 'manually_uploaded')
                 AND COALESCE(sfa.is_active, true) = true AND u.is_active = true)   AS student_forms_review,
              (SELECT COUNT(*) FROM employee_form_assignments efa
               LEFT JOIN employees emp ON emp.id = efa.employee_id
               LEFT JOIN users eu ON eu.id = emp.user_id
               LEFT JOIN users au ON au.id = efa.user_id
               LEFT JOIN vendors vnd ON vnd.id = efa.vendor_id
               LEFT JOIN users vu ON vu.id = vnd.user_id
               WHERE efa.school_id = $1 AND efa.status = 'incomplete'
                 AND COALESCE(efa.is_active, true) = true
                 AND (
                   (efa.employee_id IS NOT NULL AND eu.is_active = true)
                   OR (efa.employee_id IS NULL AND efa.vendor_id IS NULL AND au.is_active = true)
                   OR (efa.vendor_id IS NOT NULL AND vu.is_active = true)
                 ))                                                                  AS employee_forms_due,
              (SELECT COUNT(*) FROM employee_form_assignments efa
               LEFT JOIN employees emp ON emp.id = efa.employee_id
               LEFT JOIN users eu ON eu.id = emp.user_id
               LEFT JOIN users au ON au.id = efa.user_id
               LEFT JOIN vendors vnd ON vnd.id = efa.vendor_id
               LEFT JOIN users vu ON vu.id = vnd.user_id
               WHERE efa.school_id = $1 AND efa.status IN ('in_progress', 'manually_uploaded')
                 AND COALESCE(efa.is_active, true) = true
                 AND (
                   (efa.employee_id IS NOT NULL AND eu.is_active = true)
                   OR (efa.employee_id IS NULL AND efa.vendor_id IS NULL AND au.is_active = true)
                   OR (efa.vendor_id IS NOT NULL AND vu.is_active = true)
                 ))                                                                  AS employee_forms_review,
              (SELECT COUNT(*) FROM document_request_assignments dra
               JOIN document_requests dr ON dr.id = dra.document_request_id
               JOIN children c ON c.id = dra.child_id
               JOIN users u ON u.id = c.parent_id
               WHERE dra.school_id = $1 AND dr.audience = 'student'
                 AND dra.status IN ('pending', 'rejected') AND u.is_active = true)  AS student_docs_due,
              (SELECT COUNT(*) FROM document_request_assignments dra
               JOIN document_requests dr ON dr.id = dra.document_request_id
               JOIN children c ON c.id = dra.child_id
               JOIN users u ON u.id = c.parent_id
               WHERE dra.school_id = $1 AND dr.audience = 'student'
                 AND dra.status = 'submitted' AND u.is_active = true)               AS student_docs_review,
              (SELECT COUNT(*) FROM document_request_assignments dra
               JOIN document_requests dr ON dr.id = dra.document_request_id
               LEFT JOIN employees e ON e.id = dra.employee_id
               LEFT JOIN users eu ON eu.id = e.user_id
               LEFT JOIN users aduu ON aduu.id = dra.admin_user_id
               LEFT JOIN vendors vnd ON vnd.id = dra.vendor_id
               LEFT JOIN users vu ON vu.id = vnd.user_id
               WHERE dra.school_id = $1 AND dr.audience = 'employee'
                 AND dra.status IN ('pending', 'rejected')
                 AND (
                   (dra.employee_id IS NOT NULL AND e.is_active = true AND eu.is_active = true)
                   OR (dra.admin_user_id IS NOT NULL AND aduu.is_active = true)
                   OR (dra.vendor_id IS NOT NULL AND vu.is_active = true)
                 ))                                                                   AS employee_docs_due,
              (SELECT COUNT(*) FROM document_request_assignments dra
               JOIN document_requests dr ON dr.id = dra.document_request_id
               LEFT JOIN employees e ON e.id = dra.employee_id
               LEFT JOIN users eu ON eu.id = e.user_id
               LEFT JOIN users aduu ON aduu.id = dra.admin_user_id
               LEFT JOIN vendors vnd ON vnd.id = dra.vendor_id
               LEFT JOIN users vu ON vu.id = vnd.user_id
               WHERE dra.school_id = $1 AND dr.audience = 'employee'
                 AND dra.status = 'submitted'
                 AND (
                   (dra.employee_id IS NOT NULL AND e.is_active = true AND eu.is_active = true)
                   OR (dra.admin_user_id IS NOT NULL AND aduu.is_active = true)
                   OR (dra.vendor_id IS NOT NULL AND vu.is_active = true)
                 ))                                                                   AS employee_docs_review,
              (SELECT COUNT(*) FROM surveys
               WHERE school_id = $1 AND status = 'published' AND is_template = false
                 AND audience IN ('all_staff', 'everyone', 'admins')
                 AND is_anonymous = false
                 AND (expires_at IS NULL OR expires_at > school_local_now($1))
                 AND (SELECT created_at FROM users WHERE id = $2) <= published_at
                 AND NOT EXISTS (
                   SELECT 1 FROM survey_responses
                   WHERE survey_id = surveys.id AND respondent_id = $2
                 ))                                                                  AS surveys_pending,
              (SELECT CASE WHEN (SELECT offer_letter_enabled FROM schools WHERE id = $1)
                THEN (SELECT COUNT(*) FROM offer_letters
                      WHERE school_id = $1 AND status = 'employee_signed' AND is_current = true)
                ELSE NULL END)                                                       AS offer_letters_review,
              (SELECT COUNT(*) FROM surveys
               WHERE school_id = $1 AND status = 'published' AND is_template = false
                 AND audience IN ('parents', 'classroom')
                 AND (expires_at IS NULL OR expires_at > school_local_now($1)))      AS parent_surveys_active,
              (SELECT COUNT(*) FROM surveys
               WHERE school_id = $1 AND status = 'published' AND is_template = false
                 AND audience IN ('teachers', 'admins', 'all_staff')
                 AND (expires_at IS NULL OR expires_at > school_local_now($1)))      AS employee_surveys_active
            "#,
            &[&school_id, &user_id],
        ).await.map_err(|e: tokio_postgres::Error| AppError::Database(e.to_string()))?;

        Ok(AdminNavCounts {
            student_forms_due:     row.get::<_, i64>(0),
            student_forms_review:  row.get::<_, i64>(1),
            employee_forms_due:    row.get::<_, i64>(2),
            employee_forms_review: row.get::<_, i64>(3),
            student_docs_due:      row.get::<_, i64>(4),
            student_docs_review:   row.get::<_, i64>(5),
            employee_docs_due:     row.get::<_, i64>(6),
            employee_docs_review:  row.get::<_, i64>(7),
            surveys_pending:        row.get::<_, i64>(8),
            offer_letters_review:   row.get::<_, Option<i64>>(9),
            parent_surveys_active:  row.get::<_, i64>(10),
            employee_surveys_active: row.get::<_, i64>(11),
        })
    }

    /// Two COUNT(*) subqueries in one round-trip for a parent's badge counts.
    pub async fn get_parent_counts(&self, user_id: Uuid, school_id: Uuid) -> Result<MyNavCounts, AppError> {
        let client = self.pool.get().await
            .map_err(|e: deadpool_postgres::PoolError| AppError::Database(e.to_string()))?;
        let row = client.query_one(
            r#"
            SELECT
              (SELECT COUNT(*) FROM student_form_assignments sfa
               JOIN children c ON c.id = sfa.child_id
               WHERE (c.parent_id = $1 OR c.secondary_parent_id = $1)
                 AND sfa.school_id = $2 AND sfa.status IN ('incomplete', 'rejected')
                 AND COALESCE(sfa.is_active, true) = true)   AS forms_pending,
              (SELECT COUNT(*) FROM document_request_assignments dra
               JOIN children c ON c.id = dra.child_id
               WHERE (c.parent_id = $1 OR c.secondary_parent_id = $1)
                 AND dra.school_id = $2 AND dra.status = 'pending') AS docs_pending,
              (SELECT COUNT(*) FROM surveys
               WHERE school_id = $2 AND status = 'published' AND is_template = false
                 AND audience IN ('parents', 'everyone')
                 AND is_anonymous = false
                 AND (expires_at IS NULL OR expires_at > school_local_now($2))
                 AND (SELECT created_at FROM users WHERE id = $1) <= published_at
                 AND NOT EXISTS (
                   SELECT 1 FROM survey_responses
                   WHERE survey_id = surveys.id AND respondent_id = $1
                 ))                                                  AS surveys_pending,
              (SELECT COUNT(DISTINCT conf.id)
               FROM conferences conf
               JOIN conference_classrooms cc ON cc.conference_id = conf.id
               JOIN enrollments e ON e.classroom_id = cc.classroom_id
               JOIN children ch ON ch.id = e.child_id
               WHERE (ch.parent_id = $1 OR ch.secondary_parent_id = $1)
                 AND conf.school_id = $2
                 AND conf.conference_date >= CURRENT_DATE
                 AND ch.status = 'active'
                 AND NOT EXISTS (
                   SELECT 1 FROM conference_bookings cb
                   WHERE cb.conference_id = conf.id
                     AND cb.child_id = ch.id
                     AND cb.status = 'booked'
                 ))                                                  AS conferences_available
            "#,
            &[&user_id, &school_id],
        ).await.map_err(|e: tokio_postgres::Error| AppError::Database(e.to_string()))?;

        Ok(MyNavCounts {
            forms_pending: row.get::<_, i64>(0),
            docs_pending:  row.get::<_, i64>(1),
            surveys_pending: row.get::<_, i64>(2),
            conferences_available: row.get::<_, i64>(3),
        })
    }

    /// Two COUNT(*) subqueries in one round-trip for an employee's badge counts.
    pub async fn get_employee_counts(&self, user_id: Uuid, school_id: Uuid) -> Result<MyNavCounts, AppError> {
        let client = self.pool.get().await
            .map_err(|e: deadpool_postgres::PoolError| AppError::Database(e.to_string()))?;
        let row = client.query_one(
            r#"
            SELECT
              (SELECT COUNT(*) FROM employee_form_assignments
               WHERE user_id = $1 AND school_id = $2 AND status = 'incomplete'
                 AND COALESCE(is_active, true) = true)                AS forms_pending,
              (SELECT COUNT(*) FROM document_request_assignments dra
               JOIN employees e ON e.id = dra.employee_id
               WHERE e.user_id = $1 AND dra.school_id = $2
                 AND dra.status = 'pending')                          AS docs_pending,
              (SELECT COUNT(*) FROM surveys
               WHERE school_id = $2 AND status = 'published' AND is_template = false
                 AND audience IN ('teachers', 'all_staff', 'everyone')
                 AND is_anonymous = false
                 AND (expires_at IS NULL OR expires_at > school_local_now($2))
                 AND (SELECT created_at FROM users WHERE id = $1) <= published_at
                 AND NOT EXISTS (
                   SELECT 1 FROM survey_responses
                   WHERE survey_id = surveys.id AND respondent_id = $1
                 ))                                                    AS surveys_pending
            "#,
            &[&user_id, &school_id],
        ).await.map_err(|e: tokio_postgres::Error| AppError::Database(e.to_string()))?;

        Ok(MyNavCounts {
            forms_pending: row.get::<_, i64>(0),
            docs_pending:  row.get::<_, i64>(1),
            surveys_pending: row.get::<_, i64>(2),
            conferences_available: 0,
        })
    }

    /// Single COUNT subquery for a vendor's pending survey badge.
    pub async fn get_vendor_counts(&self, user_id: Uuid, school_id: Uuid) -> Result<MyNavCounts, AppError> {
        let client = self.pool.get().await
            .map_err(|e: deadpool_postgres::PoolError| AppError::Database(e.to_string()))?;
        let row = client.query_one(
            r#"
            SELECT
              (SELECT COUNT(*) FROM surveys
               WHERE school_id = $2 AND status = 'published' AND is_template = false
                 AND audience IN ('vendors', 'employee_vendors', 'everyone', 'all_staff_full')
                 AND is_anonymous = false
                 AND (expires_at IS NULL OR expires_at > school_local_now($2))
                 AND COALESCE((SELECT created_at FROM users WHERE id = $1), '-infinity'::timestamp) <= published_at
                 AND NOT EXISTS (
                   SELECT 1 FROM survey_responses
                   WHERE survey_id = surveys.id AND respondent_id = $1
                 ))                                                    AS surveys_pending
            "#,
            &[&user_id, &school_id],
        ).await.map_err(|e: tokio_postgres::Error| AppError::Database(e.to_string()))?;

        Ok(MyNavCounts {
            forms_pending: 0,
            docs_pending:  0,
            surveys_pending: row.get::<_, i64>(0),
            conferences_available: 0,
        })
    }
}
