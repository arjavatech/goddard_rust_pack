use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct AdminNavCounts {
    pub student_forms_due: i64,
    pub student_forms_review: i64,
    pub employee_forms_due: i64,
    pub employee_forms_review: i64,
    pub student_docs_due: i64,
    pub student_docs_review: i64,
    pub employee_docs_due: i64,
    pub employee_docs_review: i64,
    pub surveys_pending: i64,
    pub offer_letters_review: Option<i64>,
    pub parent_surveys_active: i64,
    pub employee_surveys_active: i64,
}

#[derive(Debug, Serialize)]
pub struct MyNavCounts {
    pub forms_pending: i64,
    pub docs_pending: i64,
    pub surveys_pending: i64,
    pub conferences_available: i64,
}
