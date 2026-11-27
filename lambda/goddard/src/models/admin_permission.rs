// Legacy coarse permissions (kept for backward compat with existing admins)
pub const MANAGE_PARENTS:     &str = "manage_parents";
pub const MANAGE_EMPLOYEES:   &str = "manage_employees";
pub const MANAGE_EXPENSES:    &str = "manage_expenses";
pub const MANAGE_TAPTIME:     &str = "manage_taptime";
pub const MANAGE_CONFERENCES: &str = "manage_conferences";
pub const MANAGE_SURVEYS:     &str = "manage_surveys";
pub const MANAGE_DRIVE:       &str = "manage_drive";

// Granular per-tab permissions — Student Management
pub const STUDENT_STUDENTS:    &str = "student_students";
pub const STUDENT_PARENTS:     &str = "student_parents";
pub const STUDENT_CLASSROOMS:  &str = "student_classrooms";
pub const STUDENT_FORMS:       &str = "student_forms";
pub const STUDENT_DOCUMENTS:   &str = "student_documents";
pub const STUDENT_SURVEYS:     &str = "student_surveys";
pub const STUDENT_CONFERENCES: &str = "student_conferences";

// Granular per-tab permissions — Employee Management
pub const EMPLOYEE_EMPLOYEES:     &str = "employee_employees";
pub const EMPLOYEE_OFFER_LETTERS: &str = "employee_offer_letters";
pub const EMPLOYEE_FORMS:         &str = "employee_forms";
pub const EMPLOYEE_DOCUMENTS:     &str = "employee_documents";
pub const EMPLOYEE_SURVEYS:       &str = "employee_surveys";
pub const EMPLOYEE_EXPENSES:      &str = "employee_expenses";

pub const ALL_PERMISSIONS: &[&str] = &[
    MANAGE_PARENTS,
    MANAGE_EMPLOYEES,
    MANAGE_EXPENSES,
    MANAGE_TAPTIME,
    MANAGE_CONFERENCES,
    MANAGE_SURVEYS,
    MANAGE_DRIVE,
    STUDENT_STUDENTS,
    STUDENT_PARENTS,
    STUDENT_CLASSROOMS,
    STUDENT_FORMS,
    STUDENT_DOCUMENTS,
    STUDENT_SURVEYS,
    STUDENT_CONFERENCES,
    EMPLOYEE_EMPLOYEES,
    EMPLOYEE_OFFER_LETTERS,
    EMPLOYEE_FORMS,
    EMPLOYEE_DOCUMENTS,
    EMPLOYEE_SURVEYS,
    EMPLOYEE_EXPENSES,
];
