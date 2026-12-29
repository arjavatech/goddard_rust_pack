use deadpool_postgres::Pool;
use tokio_postgres::Row;
use uuid::Uuid;
use crate::error::{ApiResult, AppError};
use crate::models::document_request::*;

#[derive(Clone)]
pub struct DocumentRequestDao { pool: Pool }

impl DocumentRequestDao {
    pub fn new(pool: Pool) -> Self { Self { pool } }

    async fn local_now(client: &tokio_postgres::Client, school_id: Uuid) -> ApiResult<chrono::NaiveDateTime> {
        Ok(client.query_one("SELECT school_local_now($1)", &[&school_id]).await
            .map_err(|e| AppError::Database(e.to_string()))?.get(0))
    }

    pub async fn create_request(&self, request: &CreateDocumentRequest, actor_id: Uuid) -> ApiResult<DocumentRequestSummary> {
        let mut client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let transaction = client.transaction().await.map_err(|e| AppError::Database(e.to_string()))?;
        let local_now: chrono::NaiveDateTime = transaction.query_one("SELECT school_local_now($1)", &[&request.school_id]).await.map_err(|e| AppError::Database(e.to_string()))?.get(0);
        let exists: bool = transaction.query_one(
            "SELECT EXISTS(SELECT 1 FROM document_requests WHERE school_id=$1 AND audience=$2 AND document_name=$3)",
            &[&request.school_id, &request.audience, &request.document_name]
        ).await.map_err(|e| AppError::Database(e.to_string()))?.get(0);
        if exists {
            return Err(AppError::Conflict("A document request with this name already exists for this audience".to_string()));
        }
        let row = transaction.query_one(
            "INSERT INTO document_requests (school_id, audience, target_scope, document_name, instructions, due_date, validity_period_value, validity_period_unit, expiry_reminder_days, status, created_by, created_at, updated_at)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,'draft',$10,$11,$11) RETURNING id",
            &[&request.school_id, &request.audience, &request.target, &request.document_name, &request.instructions, &request.due_date, &request.validity_period_value, &request.validity_period_unit, &request.expiry_reminder_days, &actor_id, &local_now]
        ).await.map_err(|e| AppError::Database(format!("Failed to create document request: {}", e)))?;
        let request_id: Uuid = row.get(0);
        transaction.execute("INSERT INTO document_audit_events (school_id, document_request_id, event_type, actor_id, created_at) VALUES ($1,$2,'created',$3,$4)", &[&request.school_id, &request_id, &actor_id, &local_now]).await.map_err(|e| AppError::Database(e.to_string()))?;
        transaction.commit().await.map_err(|e| AppError::Database(e.to_string()))?;
        self.get_request_summary(request_id).await
    }

    pub async fn publish_request(&self, request_id: Uuid, actor_id: Uuid) -> ApiResult<DocumentRequestSummary> {
        let mut client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let transaction = client.transaction().await.map_err(|e| AppError::Database(e.to_string()))?;
        let request = transaction.query_one("SELECT school_id, audience, target_scope, status FROM document_requests WHERE id=$1 FOR UPDATE", &[&request_id]).await.map_err(|e| AppError::Database(e.to_string()))?;
        let school_id: Uuid = request.get(0); let audience: String = request.get(1); let target_scope: String = request.get(2); let status: String = request.get(3);
        if status != "draft" { return Err(AppError::Validation("Only draft document requests can be published".to_string())); }
        let local_now: chrono::NaiveDateTime = transaction.query_one("SELECT school_local_now($1)", &[&school_id]).await.map_err(|e| AppError::Database(e.to_string()))?.get(0);
        if target_scope == "all" && audience == "student" {
            transaction.execute(
                "INSERT INTO document_request_assignments (document_request_id, school_id, enrollment_id, child_id, is_secure, assigned_at, created_at, updated_at)
                 SELECT $1, e.school_id, e.id, c.id, false, $2, $2, $2 FROM enrollments e JOIN children c ON c.id=e.child_id
                 WHERE e.school_id=$3 AND e.is_active=true ON CONFLICT (document_request_id, child_id) DO NOTHING",
                &[&request_id, &local_now, &school_id]
            ).await.map_err(|e| AppError::Database(e.to_string()))?;
        } else if target_scope == "all" {
            transaction.execute(
                "INSERT INTO document_request_assignments (document_request_id, school_id, employee_id, is_secure, assigned_at, created_at, updated_at)
                 SELECT $1, e.school_id, e.id, false, $2, $2, $2 FROM employees e JOIN users u ON u.id=e.user_id
                 WHERE e.school_id=$3 AND e.is_active=true AND u.role NOT IN ('Admin', 'SuperAdmin')
                 AND NOT EXISTS (SELECT 1 FROM document_request_assignments dra WHERE dra.document_request_id=$1 AND dra.admin_user_id=e.user_id)
                 ON CONFLICT (document_request_id, employee_id) DO NOTHING",
                &[&request_id, &local_now, &school_id]
            ).await.map_err(|e| AppError::Database(e.to_string()))?;
            transaction.execute(
                "INSERT INTO document_request_assignments (document_request_id, school_id, admin_user_id, is_secure, assigned_at, created_at, updated_at)
                 SELECT $1, $3, u.id, false, $2, $2, $2 FROM users u
                 WHERE u.school_id=$3 AND u.role IN ('Admin', 'SuperAdmin') AND COALESCE(u.is_active,true)=true
                 AND NOT EXISTS (SELECT 1 FROM document_request_assignments dra JOIN employees e ON e.id=dra.employee_id WHERE dra.document_request_id=$1 AND e.user_id=u.id)
                 ON CONFLICT DO NOTHING",
                &[&request_id, &local_now, &school_id]
            ).await.map_err(|e| AppError::Database(e.to_string()))?;
            transaction.execute(
                "INSERT INTO document_request_assignments (document_request_id, school_id, vendor_id, is_secure, assigned_at, created_at, updated_at)
                 SELECT $1, $3, v.id, false, $2, $2, $2 FROM vendors v
                 WHERE v.school_id=$3 AND COALESCE(v.is_active,true)=true
                 ON CONFLICT (document_request_id, vendor_id) WHERE vendor_id IS NOT NULL DO NOTHING",
                &[&request_id, &local_now, &school_id]
            ).await.map_err(|e| AppError::Database(e.to_string()))?;
        }
        transaction.execute("UPDATE document_requests SET status='active', published_at=$2, updated_at=$2 WHERE id=$1", &[&request_id, &local_now]).await.map_err(|e| AppError::Database(e.to_string()))?;
        transaction.execute("INSERT INTO document_audit_events (school_id, document_request_id, event_type, actor_id, created_at) VALUES ($1,$2,'published',$3,$4)", &[&school_id, &request_id, &actor_id, &local_now]).await.map_err(|e| AppError::Database(e.to_string()))?;
        transaction.commit().await.map_err(|e| AppError::Database(e.to_string()))?;
        self.get_request_summary(request_id).await
    }

    pub async fn create_selected_assignments(&self, request_id: Uuid, audience: &str, ids: &[Uuid]) -> ApiResult<()> {
        if ids.is_empty() { return Err(AppError::Validation("Select at least one recipient".to_string())); }
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let request = client.query_one("SELECT school_id, status FROM document_requests WHERE id=$1", &[&request_id]).await.map_err(|e| AppError::Database(e.to_string()))?;
        let school_id: Uuid = request.get(0); let status: String = request.get(1);
        if status != "draft" { return Err(AppError::Validation("Recipients can only be selected while the request is a draft".to_string())); }
        let now = Self::local_now(&client, school_id).await?;
        for id in ids {
            if audience == "student" {
                client.execute("INSERT INTO document_request_assignments (document_request_id, school_id, enrollment_id, child_id, is_secure, assigned_at, created_at, updated_at) SELECT $1,$2,e.id,c.id,false,$3,$3,$3 FROM children c JOIN enrollments e ON e.child_id=c.id WHERE c.id=$4 AND c.school_id=$2 ON CONFLICT (document_request_id, child_id) DO NOTHING", &[&request_id,&school_id,&now,id]).await.map_err(|e| AppError::Database(e.to_string()))?;
            } else if audience == "admin" {
                client.execute("INSERT INTO document_request_assignments (document_request_id, school_id, admin_user_id, is_secure, assigned_at, created_at, updated_at) VALUES ($1,$2,$4,false,$3,$3,$3) ON CONFLICT DO NOTHING", &[&request_id,&school_id,&now,id]).await.map_err(|e| AppError::Database(e.to_string()))?;
            } else {
                client.execute("INSERT INTO document_request_assignments (document_request_id, school_id, employee_id, is_secure, assigned_at, created_at, updated_at) SELECT $1,$2,e.id,false,$3,$3,$3 FROM employees e WHERE e.id=$4 AND e.school_id=$2 AND NOT EXISTS (SELECT 1 FROM document_request_assignments dra WHERE dra.document_request_id=$1 AND dra.admin_user_id=e.user_id) ON CONFLICT (document_request_id, employee_id) DO NOTHING", &[&request_id,&school_id,&now,id]).await.map_err(|e| AppError::Database(e.to_string()))?;
                client.execute("INSERT INTO document_request_assignments (document_request_id, school_id, admin_user_id, is_secure, assigned_at, created_at, updated_at) SELECT $1,$2,u.id,false,$3,$3,$3 FROM users u WHERE u.id=$4 AND u.school_id=$2 AND u.role IN ('Admin', 'SuperAdmin') AND NOT EXISTS (SELECT 1 FROM document_request_assignments dra JOIN employees e ON e.id=dra.employee_id WHERE dra.document_request_id=$1 AND e.user_id=u.id) ON CONFLICT DO NOTHING", &[&request_id,&school_id,&now,id]).await.map_err(|e| AppError::Database(e.to_string()))?;
            }
        }
        Ok(())
    }

    pub async fn create_vendor_assignments(&self, request_id: Uuid, school_id: Uuid, vendor_ids: &[Uuid]) -> ApiResult<()> {
        if vendor_ids.is_empty() { return Ok(()); }
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let now = Self::local_now(&client, school_id).await?;
        for id in vendor_ids {
            client.execute(
                "INSERT INTO document_request_assignments (document_request_id, school_id, vendor_id, is_secure, assigned_at, created_at, updated_at) SELECT $1,$2,v.id,false,$3,$3,$3 FROM vendors v WHERE v.id=$4 AND v.school_id=$2 ON CONFLICT (document_request_id, vendor_id) WHERE vendor_id IS NOT NULL DO NOTHING",
                &[&request_id, &school_id, &now, id]
            ).await.map_err(|e| AppError::Database(e.to_string()))?;
        }
        Ok(())
    }

    pub async fn list_requests(&self, query: &DocumentRequestQuery, _is_elevated: bool) -> ApiResult<Vec<DocumentRequestSummary>> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let rows = client.query(
            "SELECT r.id,r.school_id,r.audience,r.document_name,r.instructions,r.due_date,r.status,r.published_at,
                    COUNT(a.id) FILTER (WHERE a.status='submitted'), COUNT(a.id) FILTER (WHERE a.status='pending'),
                    COUNT(a.id) FILTER (WHERE a.status='approved'), COUNT(a.id) FILTER (WHERE a.status='rejected'), COUNT(a.id),
                    r.validity_period_value, r.validity_period_unit, r.expiry_reminder_days
             FROM document_requests r LEFT JOIN document_request_assignments a ON a.document_request_id=r.id
             WHERE r.school_id=$1 AND ($2::text IS NULL OR r.audience=$2) AND ($3::text IS NULL OR r.status=$3)
               AND ($4::text IS NULL OR r.document_name ILIKE '%' || $4 || '%')
             GROUP BY r.id ORDER BY r.created_at DESC",
            &[&query.school_id, &query.audience, &query.status, &query.search]
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(rows.iter().map(Self::summary).collect())
    }

    pub async fn recipients(&self, school_id: Uuid, audience: &str, request_id: Option<Uuid>) -> ApiResult<Vec<DocumentRecipient>> {
        let client=self.pool.get().await.map_err(|e|AppError::Database(e.to_string()))?;
        let rid = request_id.unwrap_or(Uuid::nil());
        let rows=if audience=="student" {
            client.query(
                "SELECT c.id, c.first_name || ' ' || c.last_name, p.email, cl.name,
                        EXISTS(SELECT 1 FROM document_request_assignments WHERE document_request_id=$2 AND child_id=c.id) AS is_assigned,
                        'student'::text AS recipient_type,
                        NULL::text AS role
                 FROM enrollments e
                 JOIN children c ON c.id=e.child_id
                 JOIN users p ON p.id=c.parent_id
                 LEFT JOIN classrooms cl ON cl.id=e.classroom_id
                 WHERE e.school_id=$1
                   AND COALESCE(e.is_active,true)=true
                   AND COALESCE(c.is_active,true)=true
                   AND COALESCE(p.is_active,true)=true
                 ORDER BY c.first_name,c.last_name",
                &[&school_id, &rid],
            ).await
        } else if audience == "admin" {
            client.query(
                "SELECT u.id, u.first_name || ' ' || u.last_name, u.email, NULL::text,
                        EXISTS(SELECT 1 FROM document_request_assignments WHERE document_request_id=$2 AND admin_user_id=u.id) AS is_assigned,
                        'admin'::text AS recipient_type,
                        u.role AS role
                 FROM users u
                 WHERE u.school_id=$1 AND u.role IN ('Admin', 'SuperAdmin') AND COALESCE(u.is_active,true)=true
                 ORDER BY u.first_name,u.last_name",
                &[&school_id, &rid],
            ).await
        } else {
            client.query(
                "SELECT e.id, u.first_name || ' ' || u.last_name, u.email, NULL::text,
                        (EXISTS(SELECT 1 FROM document_request_assignments WHERE document_request_id=$2 AND employee_id=e.id)
                         OR EXISTS(SELECT 1 FROM document_request_assignments WHERE document_request_id=$2 AND admin_user_id=e.user_id)) AS is_assigned,
                        'employee'::text AS recipient_type,
                        NULL::text AS role
                 FROM employees e JOIN users u ON u.id=e.user_id
                 WHERE e.school_id=$1 AND COALESCE(e.is_active,true)=true AND u.role NOT IN ('Admin', 'SuperAdmin')
                 UNION ALL
                 SELECT u.id, u.first_name || ' ' || u.last_name, u.email, NULL::text,
                        (EXISTS(SELECT 1 FROM document_request_assignments WHERE document_request_id=$2 AND admin_user_id=u.id)
                         OR EXISTS(SELECT 1 FROM document_request_assignments dra JOIN employees e2 ON e2.id=dra.employee_id WHERE dra.document_request_id=$2 AND e2.user_id=u.id)) AS is_assigned,
                        'admin'::text AS recipient_type,
                        u.role AS role
                 FROM users u
                 WHERE u.school_id=$1 AND u.role IN ('Admin', 'SuperAdmin') AND COALESCE(u.is_active,true)=true
                 UNION ALL
                 SELECT v.id, u.first_name || ' ' || u.last_name, u.email, NULL::text,
                        EXISTS(SELECT 1 FROM document_request_assignments WHERE document_request_id=$2 AND vendor_id=v.id) AS is_assigned,
                        'vendor'::text AS recipient_type,
                        NULL::text AS role
                 FROM vendors v JOIN users u ON u.id=v.user_id
                 WHERE v.school_id=$1 AND COALESCE(v.is_active,true)=true
                 ORDER BY 2",
                &[&school_id, &rid],
            ).await
        }.map_err(|e|AppError::Database(e.to_string()))?;
        Ok(rows.into_iter().map(|row|DocumentRecipient{id:row.get(0),name:row.get(1),email:row.get(2),classroom_name:row.get(3),is_assigned:row.get(4),recipient_type:row.get(5),role:row.get(6)}).collect())
    }

    pub async fn revoke_assignment(&self, assignment_id: Uuid, actor_id: Uuid, reason: &str) -> ApiResult<()> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        client.execute(
            "INSERT INTO document_request_assignment_history \
             (original_id, document_request_id, school_id, enrollment_id, child_id, \
              employee_id, admin_user_id, status, assigned_at, submitted_at, \
              reviewed_at, reviewed_by, rejection_reason, created_at, updated_at, \
              revoked_by, revoke_reason) \
             SELECT id, document_request_id, school_id, enrollment_id, child_id, \
                    employee_id, admin_user_id, status, assigned_at, submitted_at, \
                    reviewed_at, reviewed_by, rejection_reason, created_at, updated_at, \
                    $2, $3 \
             FROM document_request_assignments WHERE id = $1",
            &[&assignment_id, &actor_id, &reason],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        client.execute("UPDATE document_request_assignments SET latest_submission_id = NULL WHERE id = $1", &[&assignment_id]).await.map_err(|e| AppError::Database(e.to_string()))?;
        client.execute("DELETE FROM document_submissions WHERE assignment_id = $1", &[&assignment_id]).await.map_err(|e| AppError::Database(e.to_string()))?;
        client.execute("DELETE FROM document_audit_events WHERE assignment_id = $1", &[&assignment_id]).await.map_err(|e| AppError::Database(e.to_string()))?;
        let n = client.execute("DELETE FROM document_request_assignments WHERE id = $1", &[&assignment_id]).await.map_err(|e| AppError::Database(e.to_string()))?;
        if n == 0 { return Err(AppError::NotFound("Document assignment not found".into())); }
        Ok(())
    }

    pub async fn assignment_audience(&self, assignment_id: Uuid) -> ApiResult<(Uuid, String)> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let row = client.query_opt(
            "SELECT a.school_id, r.audience FROM document_request_assignments a JOIN document_requests r ON r.id = a.document_request_id WHERE a.id = $1",
            &[&assignment_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?.ok_or_else(|| AppError::NotFound("Document assignment not found".into()))?;
        Ok((row.get(0), row.get(1)))
    }

    pub async fn update_request(&self, id: Uuid, body: &UpdateDocumentRequestBody) -> ApiResult<DocumentRequestSummary> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        if body.document_name.trim().is_empty() { return Err(AppError::Validation("Document name is required".into())); }
        let affected = client.execute(
            "UPDATE document_requests SET document_name=$3, instructions=$4, due_date=$5, validity_period_value=COALESCE($6,validity_period_value), validity_period_unit=COALESCE($7,validity_period_unit), expiry_reminder_days=COALESCE($8,expiry_reminder_days), updated_at=NOW() WHERE id=$1 AND school_id=$2",
            &[&id, &body.school_id, &body.document_name, &body.instructions, &body.due_date, &body.validity_period_value, &body.validity_period_unit, &body.expiry_reminder_days]
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        if affected == 0 { return Err(AppError::NotFound("Document request not found".into())); }
        self.get_request_summary(id).await
    }

    pub async fn assign_recipients(&self, request_id: Uuid, body: &AssignRecipientsRequest) -> ApiResult<AssignRecipientsResponse> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let row = client.query_opt("SELECT school_id, audience FROM document_requests WHERE id=$1 AND school_id=$2", &[&request_id, &body.school_id]).await.map_err(|e| AppError::Database(e.to_string()))?.ok_or_else(|| AppError::NotFound("Document request not found".into()))?;
        let school_id: Uuid = row.get(0); let audience: String = row.get(1);
        let now = Self::local_now(&client, school_id).await?;
        let newly_assigned: u64 = if body.target == "all" {
            if audience == "student" {
                client.execute(
                    "INSERT INTO document_request_assignments (document_request_id, school_id, enrollment_id, child_id, is_secure, assigned_at, created_at, updated_at) SELECT $1, e.school_id, e.id, c.id, false, $2, $2, $2 FROM enrollments e JOIN children c ON c.id=e.child_id WHERE e.school_id=$3 AND COALESCE(e.is_active,true)=true ON CONFLICT (document_request_id, child_id) DO NOTHING",
                    &[&request_id, &now, &school_id]
                ).await.map_err(|e| AppError::Database(e.to_string()))?
            } else if audience == "admin" {
                client.execute(
                    "INSERT INTO document_request_assignments (document_request_id, school_id, admin_user_id, is_secure, assigned_at, created_at, updated_at) SELECT $1,$3,id,false,$2,$2,$2 FROM users WHERE school_id=$3 AND role IN ('Admin', 'SuperAdmin') AND COALESCE(is_active,true)=true ON CONFLICT DO NOTHING",
                    &[&request_id, &now, &school_id]
                ).await.map_err(|e| AppError::Database(e.to_string()))?
            } else {
                let emp_count = client.execute(
                    "INSERT INTO document_request_assignments (document_request_id, school_id, employee_id, is_secure, assigned_at, created_at, updated_at) SELECT $1, e.school_id, e.id, false, $2, $2, $2 FROM employees e JOIN users u ON u.id=e.user_id WHERE e.school_id=$3 AND COALESCE(e.is_active,true)=true AND u.role NOT IN ('Admin', 'SuperAdmin') AND NOT EXISTS (SELECT 1 FROM document_request_assignments dra WHERE dra.document_request_id=$1 AND dra.admin_user_id=e.user_id) ON CONFLICT (document_request_id, employee_id) DO NOTHING",
                    &[&request_id, &now, &school_id]
                ).await.map_err(|e| AppError::Database(e.to_string()))?;
                let admin_count = client.execute(
                    "INSERT INTO document_request_assignments (document_request_id, school_id, admin_user_id, is_secure, assigned_at, created_at, updated_at) SELECT $1, $3, u.id, false, $2, $2, $2 FROM users u WHERE u.school_id=$3 AND u.role IN ('Admin', 'SuperAdmin') AND COALESCE(u.is_active,true)=true AND NOT EXISTS (SELECT 1 FROM document_request_assignments dra JOIN employees e ON e.id=dra.employee_id WHERE dra.document_request_id=$1 AND e.user_id=u.id) ON CONFLICT DO NOTHING",
                    &[&request_id, &now, &school_id]
                ).await.map_err(|e| AppError::Database(e.to_string()))?;
                let vendor_count = client.execute(
                    "INSERT INTO document_request_assignments (document_request_id, school_id, vendor_id, is_secure, assigned_at, created_at, updated_at) SELECT $1, $3, v.id, false, $2, $2, $2 FROM vendors v WHERE v.school_id=$3 AND COALESCE(v.is_active,true)=true ON CONFLICT (document_request_id, vendor_id) WHERE vendor_id IS NOT NULL DO NOTHING",
                    &[&request_id, &now, &school_id]
                ).await.map_err(|e| AppError::Database(e.to_string()))?;
                emp_count + admin_count + vendor_count
            }
        } else {
            let mut count = 0u64;
            if audience == "student" {
                let ids = body.child_ids.as_deref().unwrap_or(&[]);
                if ids.is_empty() { return Err(AppError::Validation("Select at least one recipient".into())); }
                for id in ids {
                    count += client.execute("INSERT INTO document_request_assignments (document_request_id, school_id, enrollment_id, child_id, is_secure, assigned_at, created_at, updated_at) SELECT $1,$2,e.id,c.id,false,$3,$3,$3 FROM children c JOIN enrollments e ON e.child_id=c.id WHERE c.id=$4 AND c.school_id=$2 ON CONFLICT (document_request_id, child_id) DO NOTHING", &[&request_id,&school_id,&now,id]).await.map_err(|e| AppError::Database(e.to_string()))?;
                }
            } else if audience == "admin" {
                let ids = body.admin_user_ids.as_deref().unwrap_or(&[]);
                if ids.is_empty() { return Err(AppError::Validation("Select at least one recipient".into())); }
                for id in ids {
                    count += client.execute("INSERT INTO document_request_assignments (document_request_id, school_id, admin_user_id, is_secure, assigned_at, created_at, updated_at) VALUES ($1,$2,$4,false,$3,$3,$3) ON CONFLICT DO NOTHING", &[&request_id,&school_id,&now,id]).await.map_err(|e| AppError::Database(e.to_string()))?;
                }
            } else {
                // employee audience: handles employees, admins, and vendors
                let emp_ids = body.employee_ids.as_deref().unwrap_or(&[]);
                let admin_ids = body.admin_user_ids.as_deref().unwrap_or(&[]);
                let vendor_ids = body.vendor_ids.as_deref().unwrap_or(&[]);
                if emp_ids.is_empty() && admin_ids.is_empty() && vendor_ids.is_empty() {
                    return Err(AppError::Validation("Select at least one recipient".into()));
                }
                for id in emp_ids {
                    count += client.execute("INSERT INTO document_request_assignments (document_request_id, school_id, employee_id, is_secure, assigned_at, created_at, updated_at) SELECT $1,$2,e.id,false,$3,$3,$3 FROM employees e WHERE e.id=$4 AND e.school_id=$2 AND NOT EXISTS (SELECT 1 FROM document_request_assignments dra WHERE dra.document_request_id=$1 AND dra.admin_user_id=e.user_id) ON CONFLICT (document_request_id, employee_id) DO NOTHING", &[&request_id,&school_id,&now,id]).await.map_err(|e| AppError::Database(e.to_string()))?;
                    count += client.execute("INSERT INTO document_request_assignments (document_request_id, school_id, admin_user_id, is_secure, assigned_at, created_at, updated_at) SELECT $1,$2,u.id,false,$3,$3,$3 FROM users u WHERE u.id=$4 AND u.school_id=$2 AND u.role IN ('Admin', 'SuperAdmin') AND NOT EXISTS (SELECT 1 FROM document_request_assignments dra JOIN employees e ON e.id=dra.employee_id WHERE dra.document_request_id=$1 AND e.user_id=u.id) ON CONFLICT DO NOTHING", &[&request_id,&school_id,&now,id]).await.map_err(|e| AppError::Database(e.to_string()))?;
                }
                for id in admin_ids {
                    count += client.execute("INSERT INTO document_request_assignments (document_request_id, school_id, admin_user_id, is_secure, assigned_at, created_at, updated_at) VALUES ($1,$2,$4,false,$3,$3,$3) ON CONFLICT DO NOTHING", &[&request_id,&school_id,&now,id]).await.map_err(|e| AppError::Database(e.to_string()))?;
                }
                for id in vendor_ids {
                    count += client.execute("INSERT INTO document_request_assignments (document_request_id, school_id, vendor_id, is_secure, assigned_at, created_at, updated_at) SELECT $1,$2,v.id,false,$3,$3,$3 FROM vendors v WHERE v.id=$4 AND v.school_id=$2 ON CONFLICT (document_request_id, vendor_id) WHERE vendor_id IS NOT NULL DO NOTHING", &[&request_id,&school_id,&now,id]).await.map_err(|e| AppError::Database(e.to_string()))?;
                }
            }
            count
        };
        Ok(AssignRecipientsResponse { newly_assigned })
    }

    pub async fn get_request_summary(&self, request_id: Uuid) -> ApiResult<DocumentRequestSummary> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let row = client.query_one(
            "SELECT r.id,r.school_id,r.audience,r.document_name,r.instructions,r.due_date,r.status,r.published_at,
                    COUNT(a.id) FILTER (WHERE a.status='submitted'), COUNT(a.id) FILTER (WHERE a.status='pending'),
                    COUNT(a.id) FILTER (WHERE a.status='approved'), COUNT(a.id) FILTER (WHERE a.status='rejected'), COUNT(a.id),
                    r.validity_period_value, r.validity_period_unit, r.expiry_reminder_days
             FROM document_requests r LEFT JOIN document_request_assignments a ON a.document_request_id=r.id WHERE r.id=$1 GROUP BY r.id", &[&request_id]
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(Self::summary(&row))
    }

    fn summary(row: &Row) -> DocumentRequestSummary { DocumentRequestSummary {
        id: row.get(0), school_id: row.get(1), audience: row.get(2), document_name: row.get(3), instructions: row.get(4), due_date: row.get(5), status: row.get(6), published_at: row.get(7), submitted: row.get(8), pending: row.get(9), approved: row.get(10), rejected: row.get(11), total: row.get(12),
        validity_period_value: row.try_get(13).ok().flatten(),
        validity_period_unit: row.try_get(14).ok().flatten(),
        expiry_reminder_days: row.try_get(15).ok().flatten(),
        is_secure: false,
    }}

    pub async fn list_assignments(&self, query: &DocumentAssignmentQuery, recipient_user_id: Option<Uuid>, submitted_only: bool, is_elevated: bool) -> ApiResult<PagedDocumentAssignments> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let page=query.page.unwrap_or(1).max(1); let limit=query.limit.unwrap_or(25).clamp(1,100); let offset=(page-1)*limit;
        let mut extra_parts = Vec::new();
        if submitted_only { extra_parts.push(" AND a.status='submitted'".to_string()); }
        let extra = extra_parts.join("");
        let recipient = recipient_user_id.map(|id| id.to_string());
        let sql = format!("SELECT a.id,a.document_request_id,a.school_id,r.audience,r.document_name,r.instructions,r.due_date,r.status,a.status,
              CASE WHEN a.status IN ('pending','rejected') AND r.due_date IS NOT NULL AND r.due_date < school_local_now(a.school_id)::date THEN 'overdue' ELSE a.status END,
              COALESCE(c.first_name || ' ' || c.last_name, u.first_name || ' ' || u.last_name, au.first_name || ' ' || au.last_name, vu.first_name || ' ' || vu.last_name),
              p.first_name || ' ' || p.last_name,p.email,cl.name,COALESCE(u.email, au.email, vu.email),a.submitted_at,a.reviewed_at,a.rejection_reason,a.latest_submission_id,s.original_file_name,s.content_type,s.file_size_bytes,
              (SELECT COUNT(*) FROM document_submissions ds WHERE ds.assignment_id=a.id),
              a.form_academic_year,a.approved_form_name,a.child_id,a.employee_id,a.admin_user_id,c.parent_id,
              CASE WHEN a.vendor_id IS NOT NULL THEN 'vendor' WHEN a.admin_user_id IS NOT NULL THEN CASE au.role WHEN 'SuperAdmin' THEN 'super_admin' ELSE 'admin' END WHEN a.employee_id IS NOT NULL THEN 'employee' ELSE NULL END,
              r.validity_period_value,
              r.validity_period_unit,
              a.document_issued_on,
              a.document_expires_on,
              CASE
                WHEN a.document_expires_on IS NULL THEN NULL
                WHEN a.document_expires_on < school_local_now(a.school_id)::date THEN 'expired'
                WHEN a.document_expires_on = school_local_now(a.school_id)::date THEN 'expiring_today'
                WHEN a.document_expires_on <= school_local_now(a.school_id)::date + INTERVAL '1 day' THEN 'expiring_tomorrow'
                WHEN a.document_expires_on <= school_local_now(a.school_id)::date + INTERVAL '2 days' THEN 'expiring_in_2_days'
                WHEN a.document_expires_on <= school_local_now(a.school_id)::date + (COALESCE(r.expiry_reminder_days,14) || ' days')::INTERVAL THEN 'expiring_soon'
                ELSE 'valid'
              END AS expiry_status,
              a.vendor_id,
              a.is_secure,
              sb.first_name || ' ' || sb.last_name AS secured_by_name,
              COALESCE(u.profile_pic_url, au.profile_pic_url, vu.profile_pic_url) AS profile_pic_url
              FROM document_request_assignments a JOIN document_requests r ON r.id=a.document_request_id
              LEFT JOIN children c ON c.id=a.child_id LEFT JOIN enrollments e ON e.id=a.enrollment_id LEFT JOIN users p ON p.id=c.parent_id LEFT JOIN classrooms cl ON cl.id=e.classroom_id
              LEFT JOIN employees emp ON emp.id=a.employee_id LEFT JOIN users u ON u.id=emp.user_id
              LEFT JOIN users au ON au.id=a.admin_user_id
              LEFT JOIN vendors vnd ON vnd.id=a.vendor_id LEFT JOIN users vu ON vu.id=vnd.user_id
              LEFT JOIN document_submissions s ON s.id=a.latest_submission_id
              LEFT JOIN users sb ON sb.id=a.secured_by
              WHERE a.school_id=$1 AND ($2::text IS NULL OR $10::uuid IS NOT NULL OR r.audience=$2) AND ($3::uuid IS NULL OR a.document_request_id=$3) AND ($4::text IS NULL OR a.status=$4) AND ($5::uuid IS NULL OR a.id=$5)
                AND ($6::text IS NULL OR COALESCE(c.first_name || ' ' || c.last_name,u.first_name || ' ' || u.last_name,au.first_name || ' ' || au.last_name,vu.first_name || ' ' || vu.last_name,'') ILIKE '%' || $6 || '%')
                AND ($7::text IS NULL OR (p.id::text=$7 OR c.secondary_parent_id::text=$7 OR u.id::text=$7 OR au.id::text=$7 OR vu.id::text=$7))
                AND (a.is_secure = false OR $8 = true OR $7::text IS NULL OR ($7::text IS NOT NULL AND (p.id::text=$7 OR c.secondary_parent_id::text=$7 OR u.id::text=$7 OR au.id::text=$7 OR vu.id::text=$7)))
                AND ($9::bool IS NULL OR a.is_secure = $9)
                AND ($10::uuid IS NULL OR a.vendor_id = $10){extra}
              ORDER BY COALESCE(a.submitted_at,a.assigned_at) DESC LIMIT $11 OFFSET $12");
        let rows = client.query(&sql, &[&query.school_id,&query.audience,&query.request_id,&query.status,&query.assignment_id,&query.search,&recipient,&is_elevated,&query.is_secure,&query.vendor_id,&limit,&offset]).await.map_err(|e| AppError::Database(e.to_string()))?;
        let count_sql = format!("SELECT COUNT(*) FROM document_request_assignments a JOIN document_requests r ON r.id=a.document_request_id LEFT JOIN children c ON c.id=a.child_id LEFT JOIN employees emp ON emp.id=a.employee_id LEFT JOIN users u ON u.id=emp.user_id LEFT JOIN users p ON p.id=c.parent_id LEFT JOIN users au ON au.id=a.admin_user_id LEFT JOIN vendors vnd ON vnd.id=a.vendor_id LEFT JOIN users vu ON vu.id=vnd.user_id WHERE a.school_id=$1 AND ($2::text IS NULL OR $10::uuid IS NOT NULL OR r.audience=$2) AND ($3::uuid IS NULL OR a.document_request_id=$3) AND ($4::text IS NULL OR a.status=$4) AND ($5::uuid IS NULL OR a.id=$5) AND ($6::text IS NULL OR COALESCE(c.first_name || ' ' || c.last_name,u.first_name || ' ' || u.last_name,au.first_name || ' ' || au.last_name,vu.first_name || ' ' || vu.last_name,'') ILIKE '%' || $6 || '%') AND ($7::text IS NULL OR (p.id::text=$7 OR c.secondary_parent_id::text=$7 OR u.id::text=$7 OR au.id::text=$7 OR vu.id::text=$7)) AND (a.is_secure = false OR $8 = true OR $7::text IS NULL OR ($7::text IS NOT NULL AND (p.id::text=$7 OR c.secondary_parent_id::text=$7 OR u.id::text=$7 OR au.id::text=$7 OR vu.id::text=$7))) AND ($9::bool IS NULL OR a.is_secure = $9) AND ($10::uuid IS NULL OR a.vendor_id = $10){extra}");
        let total:i64=client.query_one(&count_sql,&[&query.school_id,&query.audience,&query.request_id,&query.status,&query.assignment_id,&query.search,&recipient,&is_elevated,&query.is_secure,&query.vendor_id]).await.map_err(|e| AppError::Database(e.to_string()))?.get(0);
        Ok(PagedDocumentAssignments { items: rows.iter().map(Self::assignment).collect(), total, page, limit })
    }

    fn assignment(row: &Row) -> DocumentAssignmentItem { DocumentAssignmentItem {
        id:row.get(0),request_id:row.get(1),school_id:row.get(2),audience:row.get(3),document_name:row.get(4),instructions:row.get(5),due_date:row.get(6),request_status:row.get(7),status:row.get(8),derived_status:row.get(9),subject_name:row.get::<_,Option<String>>(10).unwrap_or_else(|| "Unknown recipient".into()),parent_name:row.get(11),parent_email:row.get(12),classroom_name:row.get(13),employee_email:row.get(14),submitted_at:row.get(15),reviewed_at:row.get(16),rejection_reason:row.get(17),latest_submission_id:row.get(18),latest_file_name:row.get(19),latest_content_type:row.get(20),latest_file_size_bytes:row.get(21),version_count:row.get(22),
        form_academic_year:row.try_get(23).ok().flatten(),approved_form_name:row.try_get(24).ok().flatten(),
        child_id:row.try_get(25).ok().flatten(),employee_id:row.try_get(26).ok().flatten(),admin_user_id:row.try_get(27).ok().flatten(),parent_id:row.try_get(28).ok().flatten(),assignee_type:row.try_get(29).ok().flatten(),
        validity_period_value:row.try_get(30).ok().flatten(),validity_period_unit:row.try_get(31).ok().flatten(),document_issued_on:row.try_get(32).ok().flatten(),document_expires_on:row.try_get(33).ok().flatten(),expiry_status:row.try_get(34).ok().flatten(),
        vendor_id:row.try_get(35).ok().flatten(),
        is_secure:row.try_get(36).unwrap_or(false),
        secured_by_name:row.try_get(37).ok().flatten(),
        profile_pic_url:row.try_get("profile_pic_url").ok().flatten(),
    }}

    pub async fn assignment_access(&self, assignment_id: Uuid, user_id: Uuid, admin: bool) -> ApiResult<(Uuid,String,String)> {
        let client=self.pool.get().await.map_err(|e|AppError::Database(e.to_string()))?;
        let row=client.query_opt("SELECT a.school_id,r.audience,r.status FROM document_request_assignments a JOIN document_requests r ON r.id=a.document_request_id LEFT JOIN children c ON c.id=a.child_id LEFT JOIN employees e ON e.id=a.employee_id LEFT JOIN vendors vnd ON vnd.id=a.vendor_id WHERE a.id=$1 AND ($2 OR c.parent_id=$3 OR c.secondary_parent_id=$3 OR e.user_id=$3 OR a.admin_user_id=$3 OR vnd.user_id=$3)", &[&assignment_id,&admin,&user_id]).await.map_err(|e|AppError::Database(e.to_string()))?.ok_or_else(||AppError::Authorization("You do not have access to this document assignment".to_string()))?;
        Ok((row.get(0),row.get(1),row.get(2)))
    }

    pub async fn recipient_users(&self, request_id: Uuid, assignment_id: Option<Uuid>) -> ApiResult<Vec<Uuid>> {
        let client=self.pool.get().await.map_err(|e|AppError::Database(e.to_string()))?;
        let rows=client.query("SELECT DISTINCT recipient_id FROM (SELECT c.parent_id AS recipient_id FROM document_request_assignments a JOIN children c ON c.id=a.child_id WHERE a.document_request_id=$1 AND ($2::uuid IS NULL OR a.id=$2) UNION ALL SELECT c.secondary_parent_id FROM document_request_assignments a JOIN children c ON c.id=a.child_id WHERE a.document_request_id=$1 AND ($2::uuid IS NULL OR a.id=$2) UNION ALL SELECT e.user_id FROM document_request_assignments a JOIN employees e ON e.id=a.employee_id WHERE a.document_request_id=$1 AND ($2::uuid IS NULL OR a.id=$2) UNION ALL SELECT a.admin_user_id FROM document_request_assignments a WHERE a.document_request_id=$1 AND a.admin_user_id IS NOT NULL AND ($2::uuid IS NULL OR a.id=$2)) recipients WHERE recipient_id IS NOT NULL", &[&request_id,&assignment_id]).await.map_err(|e|AppError::Database(e.to_string()))?;
        Ok(rows.into_iter().map(|row| row.get(0)).collect())
    }

    pub async fn reminders_for_assignments(&self, school_id: Uuid, assignment_ids: &[Uuid]) -> ApiResult<Vec<DocumentReminder>> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let rows = client.query(
            "SELECT a.id, r.audience, r.document_name, r.due_date, a.rejection_reason,
                    CASE WHEN r.due_date IS NOT NULL AND r.due_date < school_local_now(a.school_id)::date THEN true ELSE false END,
                    COALESCE(c.first_name || ' ' || c.last_name, u.first_name || ' ' || u.last_name, au.first_name || ' ' || au.last_name, vu.first_name || ' ' || vu.last_name), cl.name,
                    p.first_name || ' ' || p.last_name, p.email,
                    sp.first_name || ' ' || sp.last_name, sp.email,
                    COALESCE(u.first_name || ' ' || u.last_name, au.first_name || ' ' || au.last_name, vu.first_name || ' ' || vu.last_name),
                    COALESCE(u.email, au.email, vu.email)
             FROM document_request_assignments a
             JOIN document_requests r ON r.id=a.document_request_id
             LEFT JOIN children c ON c.id=a.child_id
             LEFT JOIN enrollments e ON e.id=a.enrollment_id
             LEFT JOIN classrooms cl ON cl.id=e.classroom_id
             LEFT JOIN users p ON p.id=c.parent_id
             LEFT JOIN users sp ON sp.id=c.secondary_parent_id
             LEFT JOIN employees emp ON emp.id=a.employee_id
             LEFT JOIN users u ON u.id=emp.user_id
             LEFT JOIN users au ON au.id=a.admin_user_id
             LEFT JOIN vendors vnd ON vnd.id=a.vendor_id
             LEFT JOIN users vu ON vu.id=vnd.user_id
             WHERE a.school_id=$1 AND a.id = ANY($2) AND a.status IN ('pending','rejected')",
            &[&school_id, &assignment_ids],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        let mut reminders = Vec::new();
        for row in rows {
            let assignment_id: Uuid = row.get(0);
            let audience: String = row.get(1);
            let document_name: String = row.get(2);
            let due_date: Option<chrono::NaiveDate> = row.get(3);
            let rejection_reason: Option<String> = row.get(4);
            let is_overdue: bool = row.get(5);
            let subject_name: String = row.get::<_, Option<String>>(6).unwrap_or_else(|| "Recipient".to_string());
            let classroom_name: Option<String> = row.get(7);
            if audience == "student" {
                for (name_index, email_index) in [(8, 9), (10, 11)] {
                    if let Some(email) = row.get::<_, Option<String>>(email_index).filter(|email| !email.trim().is_empty()) {
                        reminders.push(DocumentReminder { assignment_id, audience: audience.clone(), recipient_email: email, recipient_name: row.get::<_, Option<String>>(name_index).unwrap_or_else(|| "Parent".to_string()), subject_name: subject_name.clone(), classroom_name: classroom_name.clone(), document_name: document_name.clone(), due_date, rejection_reason: rejection_reason.clone(), is_overdue, expires_on: None, is_expiry_reminder: false });
                    }
                }
            } else if let Some(email) = row.get::<_, Option<String>>(13).filter(|email| !email.trim().is_empty()) {
                reminders.push(DocumentReminder { assignment_id, audience, recipient_email: email, recipient_name: row.get::<_, Option<String>>(12).unwrap_or_else(|| subject_name.clone()), subject_name, classroom_name, document_name, due_date, rejection_reason, is_overdue, expires_on: None, is_expiry_reminder: false });
            }
        }
        Ok(reminders)
    }

    pub async fn record_reminders(&self, assignment_ids: &[Uuid], actor_id: Uuid) -> ApiResult<()> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        client.execute(
            "INSERT INTO document_audit_events (school_id, document_request_id, assignment_id, event_type, actor_id, created_at)
             SELECT a.school_id, a.document_request_id, a.id, 'reminder_sent', $2, school_local_now(a.school_id)
             FROM document_request_assignments a WHERE a.id = ANY($1)",
            &[&assignment_ids, &actor_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub async fn complete_upload(&self, assignment_id:Uuid, actor_id:Uuid, data:&CompleteUploadRequest) -> ApiResult<DocumentAssignmentItem> {
        let mut client=self.pool.get().await.map_err(|e|AppError::Database(e.to_string()))?;
        let tx=client.transaction().await.map_err(|e|AppError::Database(e.to_string()))?;
        let row=tx.query_one("SELECT school_id,status FROM document_request_assignments WHERE id=$1 FOR UPDATE", &[&assignment_id]).await.map_err(|e|AppError::Database(e.to_string()))?;
        let school_id:Uuid=row.get(0); let status:String=row.get(1);
        let is_admin_auto_approve = data.auto_approve.unwrap_or(false);
        if !matches!(status.as_str(), "pending" | "submitted" | "rejected") && !(is_admin_auto_approve && status == "approved") {
            return Err(AppError::Validation(if status == "approved" { "Approved documents are locked and cannot be replaced".to_string() } else { "This document is not currently available for upload".to_string() }));
        }
        let now:chrono::NaiveDateTime=tx.query_one("SELECT school_local_now($1)",&[&school_id]).await.map_err(|e|AppError::Database(e.to_string()))?.get(0);
        let version:i32=tx.query_one("SELECT COALESCE(MAX(version_number),0)+1 FROM document_submissions WHERE assignment_id=$1",&[&assignment_id]).await.map_err(|e|AppError::Database(e.to_string()))?.get(0);
        let submission=tx.query_one("INSERT INTO document_submissions (assignment_id,school_id,version_number,storage_key,original_file_name,content_type,file_size_bytes,checksum_sha256,uploaded_by,submitted_at,created_at) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$10) RETURNING id", &[&assignment_id,&school_id,&version,&data.storage_key,&data.file_name,&data.content_type,&data.file_size_bytes,&data.checksum_sha256,&actor_id,&now]).await.map_err(|e|AppError::Database(e.to_string()))?;
        let submission_id:Uuid=submission.get(0);
        let auto_approve = data.auto_approve.unwrap_or(false);
        if auto_approve {
            tx.execute("UPDATE document_request_assignments SET status='approved',latest_submission_id=$2,submitted_at=$3,reviewed_at=$3,reviewed_by=$4,rejection_reason=NULL,approved_form_name=COALESCE($5,approved_form_name),form_academic_year=COALESCE($6,form_academic_year),updated_at=$3 WHERE id=$1", &[&assignment_id,&submission_id,&now,&actor_id,&data.approved_form_name,&data.form_academic_year]).await.map_err(|e|AppError::Database(e.to_string()))?;
            tx.execute("INSERT INTO document_audit_events (school_id,document_request_id,assignment_id,submission_id,event_type,actor_id,created_at) SELECT school_id,document_request_id,id,$2,'approved',$3,$4 FROM document_request_assignments WHERE id=$1", &[&assignment_id,&submission_id,&actor_id,&now]).await.map_err(|e|AppError::Database(e.to_string()))?;
        } else {
            tx.execute("UPDATE document_request_assignments SET status='submitted',latest_submission_id=$2,submitted_at=$3,reviewed_at=NULL,reviewed_by=NULL,rejection_reason=NULL,updated_at=$3 WHERE id=$1", &[&assignment_id,&submission_id,&now]).await.map_err(|e|AppError::Database(e.to_string()))?;
            let event_type = match status.as_str() { "submitted" => "replaced", "rejected" => "reuploaded", _ => "uploaded" };
            tx.execute("INSERT INTO document_audit_events (school_id,document_request_id,assignment_id,submission_id,event_type,actor_id,created_at) SELECT school_id,document_request_id,id,$2,$3,$4,$5 FROM document_request_assignments WHERE id=$1", &[&assignment_id,&submission_id,&event_type,&actor_id,&now]).await.map_err(|e|AppError::Database(e.to_string()))?;
        }
        if let Some(issued_on) = data.document_issued_on {
            tx.execute(
                "UPDATE document_request_assignments dra
                 SET document_issued_on = $2,
                     document_expires_on = CASE WHEN dr.validity_period_value IS NOT NULL
                       THEN ($2::date + (dr.validity_period_value || ' ' || COALESCE(dr.validity_period_unit,'months'))::INTERVAL)::date
                       ELSE NULL END,
                     updated_at = $3
                 FROM document_requests dr
                 WHERE dra.id = $1 AND dr.id = dra.document_request_id",
                &[&assignment_id, &issued_on, &now],
            ).await.map_err(|e| AppError::Database(format!("Failed to set document expiry: {}", e)))?;
        }
        tx.commit().await.map_err(|e|AppError::Database(e.to_string()))?;
        self.assignment_by_id(assignment_id).await
    }

    pub async fn assignment_status(&self, assignment_id: Uuid) -> ApiResult<String> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let row = client.query_opt("SELECT status FROM document_request_assignments WHERE id = $1", &[&assignment_id]).await.map_err(|e| AppError::Database(e.to_string()))?;
        row.map(|row| row.get(0)).ok_or_else(|| AppError::NotFound("Document assignment not found".into()))
    }

    pub async fn review(&self, assignment_id:Uuid, actor_id:Uuid, review:&ReviewDocumentAssignmentRequest) -> ApiResult<DocumentAssignmentItem> {
        let mut client=self.pool.get().await.map_err(|e|AppError::Database(e.to_string()))?; let tx=client.transaction().await.map_err(|e|AppError::Database(e.to_string()))?;
        let row=tx.query_one("SELECT school_id,document_request_id,status,latest_submission_id FROM document_request_assignments WHERE id=$1 FOR UPDATE", &[&assignment_id]).await.map_err(|e|AppError::Database(e.to_string()))?;
        let school_id:Uuid=row.get(0); let request_id:Uuid=row.get(1); let old:String=row.get(2); let submission:Option<Uuid>=row.get(3);
        if !matches!(old.as_str(), "submitted" | "approved" | "rejected") { return Err(AppError::Validation("Cannot approve or reject a document with no submission".to_string())); }
        let now:chrono::NaiveDateTime=tx.query_one("SELECT school_local_now($1)",&[&school_id]).await.map_err(|e|AppError::Database(e.to_string()))?.get(0);
        tx.execute("UPDATE document_request_assignments SET status=$2,reviewed_at=$3,reviewed_by=$4,rejection_reason=$5,form_academic_year=COALESCE($6,form_academic_year),approved_form_name=COALESCE($7,approved_form_name),updated_at=$3 WHERE id=$1", &[&assignment_id,&review.status,&now,&actor_id,&review.reason,&review.form_academic_year,&review.approved_form_name]).await.map_err(|e|AppError::Database(e.to_string()))?;
        tx.execute("INSERT INTO document_audit_events (school_id,document_request_id,assignment_id,submission_id,event_type,actor_id,reason,created_at) VALUES ($1,$2,$3,$4,$5,$6,$7,$8)", &[&school_id,&request_id,&assignment_id,&submission,&review.status,&actor_id,&review.reason,&now]).await.map_err(|e|AppError::Database(e.to_string()))?;
        tx.commit().await.map_err(|e|AppError::Database(e.to_string()))?; self.assignment_by_id(assignment_id).await
    }

    pub async fn update_metadata(&self, id: Uuid, school_id: Uuid, req: &UpdateDocumentMetadataRequest) -> ApiResult<DocumentAssignmentItem> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        client.execute(
            "UPDATE document_request_assignments SET form_academic_year=COALESCE($3,form_academic_year), approved_form_name=COALESCE($4,approved_form_name), updated_at=NOW() WHERE id=$1 AND school_id=$2",
            &[&id, &school_id, &req.form_academic_year, &req.approved_form_name]
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        self.assignment_by_id(id).await
    }

    pub async fn change_status(&self, id: Uuid, school_id: Uuid, req: &ChangeDocumentStatusRequest) -> ApiResult<DocumentAssignmentItem> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        client.execute(
            "UPDATE document_request_assignments SET status=$3, rejection_reason=CASE WHEN $3::varchar='rejected' THEN $4 ELSE rejection_reason END, updated_at=NOW() WHERE id=$1 AND school_id=$2",
            &[&id, &school_id, &req.status, &req.reason]
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        self.assignment_by_id(id).await
    }

    pub async fn assignment_by_id(&self,id:Uuid)->ApiResult<DocumentAssignmentItem>{
        let query=DocumentAssignmentQuery{school_id:Uuid::nil(),audience:None,request_id:None,assignment_id:Some(id),status:None,search:None,page:Some(1),limit:Some(1),is_secure:None,vendor_id:None};
        let client=self.pool.get().await.map_err(|e|AppError::Database(e.to_string()))?;
        let school:Uuid=client.query_one("SELECT school_id FROM document_request_assignments WHERE id=$1",&[&id]).await.map_err(|e|AppError::Database(e.to_string()))?.get(0);
        let mut q=query; q.school_id=school;
        let result=self.list_assignments(&q,None,false,true).await?;
        result.items.into_iter().find(|x|x.id==id).ok_or_else(||AppError::NotFound("Document assignment not found".to_string()))
    }

    pub async fn is_assignment_secure(&self, assignment_id: Uuid) -> ApiResult<bool> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let row = client.query_opt(
            "SELECT a.is_secure FROM document_request_assignments a WHERE a.id=$1",
            &[&assignment_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(row.map(|r| r.get::<_, bool>(0)).unwrap_or(false))
    }

    pub async fn update_secure(&self, assignment_id: Uuid, school_id: Uuid, is_secure: bool, secured_by: Option<Uuid>) -> ApiResult<()> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let secured_by_val: Option<Uuid> = if is_secure { secured_by } else { None };
        client.execute(
            "UPDATE document_request_assignments SET is_secure=$1, secured_by=CASE WHEN $1 THEN $4::uuid ELSE NULL::uuid END, secured_at=CASE WHEN $1 THEN NOW() ELSE NULL END, updated_at=NOW() WHERE id=$2 AND school_id=$3",
            &[&is_secure, &assignment_id, &school_id, &secured_by_val],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub async fn bulk_update_secure(&self, assignment_ids: &[Uuid], school_id: Uuid, is_secure: bool, secured_by: Option<Uuid>) -> ApiResult<u64> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let secured_by_val: Option<Uuid> = if is_secure { secured_by } else { None };
        let n = client.execute(
            "UPDATE document_request_assignments SET is_secure=$1, secured_by=CASE WHEN $1 THEN $4::uuid ELSE NULL::uuid END, secured_at=CASE WHEN $1 THEN NOW() ELSE NULL END, updated_at=NOW() WHERE id = ANY($2) AND school_id=$3",
            &[&is_secure, &assignment_ids, &school_id, &secured_by_val],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(n)
    }

    pub async fn file_key(&self, submission_id:Uuid)->ApiResult<(Uuid,String)> { let client=self.pool.get().await.map_err(|e|AppError::Database(e.to_string()))?; let row=client.query_one("SELECT school_id,storage_key FROM document_submissions WHERE id=$1",&[&submission_id]).await.map_err(|e|AppError::Database(e.to_string()))?; Ok((row.get(0),row.get(1))) }
    pub async fn submission_assignment(&self, submission_id:Uuid)->ApiResult<Uuid>{let client=self.pool.get().await.map_err(|e|AppError::Database(e.to_string()))?;Ok(client.query_one("SELECT assignment_id FROM document_submissions WHERE id=$1",&[&submission_id]).await.map_err(|e|AppError::Database(e.to_string()))?.get(0))}
    pub async fn history(&self,assignment_id:Uuid)->ApiResult<Vec<DocumentAuditEvent>>{let client=self.pool.get().await.map_err(|e|AppError::Database(e.to_string()))?;let rows=client.query("SELECT a.id,a.event_type,COALESCE(u.first_name || ' ' || u.last_name,u.email),a.reason,a.created_at FROM document_audit_events a LEFT JOIN users u ON u.id=a.actor_id WHERE a.assignment_id=$1 ORDER BY a.created_at DESC",&[&assignment_id]).await.map_err(|e|AppError::Database(e.to_string()))?;Ok(rows.iter().map(|r|DocumentAuditEvent{id:r.get(0),event_type:r.get(1),actor_name:r.get(2),reason:r.get(3),created_at:r.get(4)}).collect())}

    pub async fn set_assignment_expiry(&self, assignment_id: Uuid, school_id: Uuid, issued_on: chrono::NaiveDate, expires_on: Option<chrono::NaiveDate>) -> ApiResult<DocumentAssignmentItem> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let now: chrono::NaiveDateTime = Self::local_now(&client, school_id).await?;
        client.execute(
            "UPDATE document_request_assignments dra
             SET document_issued_on = $3,
                 document_expires_on = COALESCE($4::date,
                   CASE WHEN dr.validity_period_value IS NOT NULL
                        THEN ($3::date + (dr.validity_period_value || ' ' || COALESCE(dr.validity_period_unit,'months'))::INTERVAL)::date
                   END),
                 updated_at = $5
             FROM document_requests dr
             WHERE dra.id = $1 AND dra.school_id = $2 AND dr.id = dra.document_request_id",
            &[&assignment_id, &school_id, &issued_on, &expires_on, &now],
        ).await.map_err(|e| AppError::Database(format!("Failed to set document expiry: {}", e)))?;
        client.execute(
            "INSERT INTO document_audit_events (school_id, document_request_id, assignment_id, event_type, metadata, created_at)
             SELECT school_id, document_request_id, id, 'expiry_set',
                    jsonb_build_object('issued_on', $3::date::text, 'expires_on', document_expires_on::text), $4
             FROM document_request_assignments WHERE id = $1 AND school_id = $2",
            &[&assignment_id, &school_id, &issued_on, &now],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        self.assignment_by_id(assignment_id).await
    }

    pub async fn get_expiring_assignments(&self, school_id: Uuid, audience: Option<&str>) -> ApiResult<ExpiringAssignmentsResponse> {
        let query = DocumentAssignmentQuery {
            school_id,
            audience: audience.map(|s| s.to_string()),
            request_id: None,
            assignment_id: None,
            status: Some("approved".to_string()),
            search: None,
            page: Some(1),
            limit: Some(1000),
            is_secure: None,
            vendor_id: None,
        };
        let all = self.list_assignments(&query, None, false, true).await?;
        let mut expired = vec![];
        let mut expiring_today = vec![];
        let mut expiring_tomorrow = vec![];
        let mut expiring_in_2_days = vec![];
        let mut expiring_soon = vec![];
        for item in all.items {
            if item.document_expires_on.is_none() { continue; }
            match item.expiry_status.as_deref() {
                Some("expired") => expired.push(item),
                Some("expiring_today") => expiring_today.push(item),
                Some("expiring_tomorrow") => expiring_tomorrow.push(item),
                Some("expiring_in_2_days") => expiring_in_2_days.push(item),
                Some("expiring_soon") => expiring_soon.push(item),
                _ => {}
            }
        }
        Ok(ExpiringAssignmentsResponse { expired, expiring_today, expiring_tomorrow, expiring_in_2_days, expiring_soon })
    }

    pub async fn reminders_for_expiring(&self, school_id: Uuid, assignment_ids: &[Uuid]) -> ApiResult<Vec<DocumentReminder>> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let rows = client.query(
            "SELECT a.id, r.audience, r.document_name, r.due_date, a.rejection_reason,
                    false::bool,
                    COALESCE(c.first_name || ' ' || c.last_name, u.first_name || ' ' || u.last_name, au.first_name || ' ' || au.last_name, vu.first_name || ' ' || vu.last_name), cl.name,
                    p.first_name || ' ' || p.last_name, p.email,
                    sp.first_name || ' ' || sp.last_name, sp.email,
                    COALESCE(u.first_name || ' ' || u.last_name, au.first_name || ' ' || au.last_name, vu.first_name || ' ' || vu.last_name),
                    COALESCE(u.email, au.email, vu.email),
                    a.document_expires_on
             FROM document_request_assignments a
             JOIN document_requests r ON r.id=a.document_request_id
             LEFT JOIN children c ON c.id=a.child_id
             LEFT JOIN enrollments e ON e.id=a.enrollment_id
             LEFT JOIN classrooms cl ON cl.id=e.classroom_id
             LEFT JOIN users p ON p.id=c.parent_id
             LEFT JOIN users sp ON sp.id=c.secondary_parent_id
             LEFT JOIN employees emp ON emp.id=a.employee_id
             LEFT JOIN users u ON u.id=emp.user_id
             LEFT JOIN users au ON au.id=a.admin_user_id
             LEFT JOIN vendors vnd ON vnd.id=a.vendor_id
             LEFT JOIN users vu ON vu.id=vnd.user_id
             WHERE a.school_id=$1 AND a.id = ANY($2)",
            &[&school_id, &assignment_ids],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;

        let mut reminders = Vec::new();
        for row in rows {
            let assignment_id: Uuid = row.get(0);
            let audience: String = row.get(1);
            let document_name: String = row.get(2);
            let due_date: Option<chrono::NaiveDate> = row.get(3);
            let rejection_reason: Option<String> = row.get(4);
            let is_overdue: bool = row.get(5);
            let subject_name: String = row.get::<_, Option<String>>(6).unwrap_or_else(|| "Recipient".to_string());
            let classroom_name: Option<String> = row.get(7);
            let expires_on: Option<chrono::NaiveDate> = row.get(14);
            if audience == "student" {
                for (name_index, email_index) in [(8usize, 9usize), (10usize, 11usize)] {
                    if let Some(email) = row.get::<_, Option<String>>(email_index).filter(|e| !e.trim().is_empty()) {
                        reminders.push(DocumentReminder { assignment_id, audience: audience.clone(), recipient_email: email, recipient_name: row.get::<_, Option<String>>(name_index).unwrap_or_else(|| "Parent".to_string()), subject_name: subject_name.clone(), classroom_name: classroom_name.clone(), document_name: document_name.clone(), due_date, rejection_reason: rejection_reason.clone(), is_overdue, expires_on, is_expiry_reminder: true });
                    }
                }
            } else if let Some(email) = row.get::<_, Option<String>>(13).filter(|e| !e.trim().is_empty()) {
                reminders.push(DocumentReminder { assignment_id, audience, recipient_email: email, recipient_name: row.get::<_, Option<String>>(12).unwrap_or_else(|| subject_name.clone()), subject_name, classroom_name, document_name, due_date, rejection_reason, is_overdue, expires_on, is_expiry_reminder: true });
            }
        }
        Ok(reminders)
    }

    pub async fn record_expiry_reminders(&self, assignment_ids: &[Uuid], actor_id: Uuid) -> ApiResult<()> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        client.execute(
            "UPDATE document_request_assignments SET expiry_reminder_sent_at = NOW() WHERE id = ANY($1)",
            &[&assignment_ids],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        client.execute(
            "INSERT INTO document_audit_events (school_id, document_request_id, assignment_id, event_type, actor_id, created_at)
             SELECT a.school_id, a.document_request_id, a.id, 'expiry_reminder_sent', $2, school_local_now(a.school_id)
             FROM document_request_assignments a WHERE a.id = ANY($1)",
            &[&assignment_ids, &actor_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub async fn bulk_review(&self, actor_id: Uuid, req: &BulkReviewDocumentAssignmentRequest) -> ApiResult<u64> {
        let mut client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let tx = client.transaction().await.map_err(|e| AppError::Database(e.to_string()))?;
        let now: chrono::NaiveDateTime = tx.query_one("SELECT school_local_now($1)", &[&req.school_id]).await.map_err(|e| AppError::Database(e.to_string()))?.get(0);
        let sql_approve =
            "UPDATE document_request_assignments \
             SET status=$2, reviewed_at=$3, reviewed_by=$4, rejection_reason=COALESCE($5,rejection_reason), \
                 form_academic_year=COALESCE($6,form_academic_year), \
                 approved_form_name=\
                     (SELECT dr.document_name FROM document_requests dr \
                      WHERE dr.id=document_request_assignments.document_request_id LIMIT 1) \
                     || ' - ' \
                     || COALESCE(\
                         (SELECT c.first_name || ' ' || c.last_name FROM children c \
                          WHERE c.id=document_request_assignments.child_id LIMIT 1),\
                         (SELECT u.first_name || ' ' || u.last_name FROM employees emp \
                          JOIN users u ON u.id=emp.user_id \
                          WHERE emp.id=document_request_assignments.employee_id LIMIT 1),\
                         (SELECT u.first_name || ' ' || u.last_name FROM users u \
                          WHERE u.id=document_request_assignments.admin_user_id LIMIT 1),\
                         'Unknown'\
                     ) \
                     || CASE WHEN $6 IS NOT NULL THEN ' - ' || $6::text ELSE '' END, \
                 updated_at=$3 \
             WHERE id=ANY($1) AND school_id=$7 \
                 AND status=ANY(ARRAY['submitted','approved','rejected']::text[])";
        let sql_reject =
            "UPDATE document_request_assignments \
             SET status=$2, reviewed_at=$3, reviewed_by=$4, rejection_reason=COALESCE($5,rejection_reason), \
                 form_academic_year=COALESCE($6,form_academic_year), \
                 updated_at=$3 \
             WHERE id=ANY($1) AND school_id=$7 \
                 AND status=ANY(ARRAY['submitted','approved','rejected']::text[])";
        let sql = if req.status == "approved" { sql_approve } else { sql_reject };
        let n = tx.execute(sql,
            &[&req.assignment_ids, &req.status, &now, &actor_id,
              &req.reason, &req.form_academic_year, &req.school_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        tx.execute(
            "INSERT INTO document_audit_events (school_id, document_request_id, assignment_id, event_type, actor_id, reason, created_at) \
             SELECT school_id, document_request_id, id, $2, $3, $4, $5 \
             FROM document_request_assignments WHERE id=ANY($1) AND school_id=$6",
            &[&req.assignment_ids, &req.status, &actor_id, &req.reason, &now, &req.school_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        tx.commit().await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(n)
    }

    pub async fn bulk_delete(&self, req: &BulkDeleteDocumentAssignmentRequest) -> ApiResult<u64> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let n = client.execute(
            "DELETE FROM document_request_assignments WHERE id=ANY($1) AND school_id=$2",
            &[&req.assignment_ids, &req.school_id],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(n)
    }

    pub async fn has_any_secure(&self, assignment_ids: &[Uuid]) -> ApiResult<bool> {
        let client = self.pool.get().await.map_err(|e| AppError::Database(e.to_string()))?;
        let row = client.query_opt(
            "SELECT 1 FROM document_request_assignments WHERE id = ANY($1) AND is_secure = true LIMIT 1",
            &[&assignment_ids],
        ).await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(row.is_some())
    }
}
