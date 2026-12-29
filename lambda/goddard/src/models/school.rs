use serde::{Deserialize, Serialize};
use chrono::{NaiveDateTime, DateTime, Utc};
use uuid::Uuid;
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize, Clone, Copy, Default)]
#[serde(rename_all = "camelCase")]
pub struct SchoolFeatures {
    pub parent_management_enabled: bool,
    pub employee_management_enabled: bool,
    pub expense_management_enabled: bool,
    pub taptime_enabled: bool,
    pub conference_enabled: bool,
    pub survey_enabled: bool,
    pub drive_enabled: bool,
    pub offer_letter_enabled: bool,
    pub vendor_management_enabled: bool,
    pub task_management_enabled: bool,
    pub calendar_enabled: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum SchoolFeature {
    ParentManagement,
    EmployeeManagement,
    ExpenseManagement,
    TapTime,
    Conference,
    Survey,
    Drive,
    OfferLetter,
    VendorManagement,
    TaskManagement,
    Calendar,
}

impl SchoolFeature {
    pub fn enabled(self, features: SchoolFeatures) -> bool {
        match self {
            Self::ParentManagement => features.parent_management_enabled,
            Self::EmployeeManagement => features.employee_management_enabled,
            Self::ExpenseManagement => features.expense_management_enabled,
            Self::TapTime => features.taptime_enabled,
            Self::Conference => features.conference_enabled,
            Self::Survey => features.survey_enabled,
            Self::Drive => features.drive_enabled,
            Self::OfferLetter => features.offer_letter_enabled,
            Self::VendorManagement => features.vendor_management_enabled,
            Self::TaskManagement => features.task_management_enabled,
            Self::Calendar => features.calendar_enabled,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::ParentManagement => "Parent Management",
            Self::EmployeeManagement => "Employee Management",
            Self::ExpenseManagement => "Expense Management",
            Self::TapTime => "TapTime",
            Self::Conference => "Conference",
            Self::Survey => "Survey",
            Self::Drive => "Drive",
            Self::OfferLetter => "Offer Letter",
            Self::VendorManagement => "Vendor Management",
            Self::TaskManagement => "Task Management",
            Self::Calendar => "Calendar",
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct School {
    pub id: Uuid,
    pub name: String,
    pub subdomain: String,
    pub timezone: String,
    pub settings: Option<Value>,
    pub request_categories: Option<Value>,
    pub location: Option<Value>,
    pub is_active: Option<bool>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub offer_letter_fillout_form_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSchoolRequest {
    pub name: String,
    pub subdomain: String,
    pub timezone: Option<String>,
    pub settings: Option<Value>,
    pub parent_management_enabled: Option<bool>,
    pub employee_management_enabled: Option<bool>,
    pub expense_management_enabled: Option<bool>,
    pub taptime_enabled: Option<bool>,
    pub conference_enabled: Option<bool>,
    pub survey_enabled: Option<bool>,
    pub drive_enabled: Option<bool>,
    pub offer_letter_enabled: Option<bool>,
    pub vendor_management_enabled: Option<bool>,
    pub calendar_enabled: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSchoolRequest {
    pub id: Uuid,
    pub name: String,
    pub subdomain: String,
    pub timezone: Option<String>,
    pub settings: Option<Value>,
    pub conference_enabled: Option<bool>,
    pub survey_enabled: Option<bool>,
    pub offer_letter_enabled: Option<bool>,
    pub offer_letter_fillout_form_id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SchoolResponse {
    pub id: Uuid,
    pub name: String,
    pub subdomain: String,
    pub timezone: String,
    pub settings: Option<Value>,
    pub request_categories: Option<Value>,
    pub location: Option<Value>,
    pub parent_management_enabled: bool,
    pub employee_management_enabled: bool,
    pub expense_management_enabled: bool,
    pub taptime_enabled: bool,
    pub conference_enabled: bool,
    pub survey_enabled: bool,
    pub drive_enabled: bool,
    pub offer_letter_enabled: bool,
    pub vendor_management_enabled: bool,
    pub task_management_enabled: bool,
    pub calendar_enabled: bool,
    pub offer_letter_fillout_form_id: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}

#[derive(Debug, Serialize)]
pub struct SchoolListItem {
    pub id: Uuid,
    pub name: String,
    pub subdomain: String,
    pub timezone: String,
}

#[derive(Debug, Serialize)]
pub struct DeleteSchoolResponse {
    pub message: String,
    pub school_id: Uuid,
}

impl From<School> for SchoolResponse {
    fn from(school: School) -> Self {
        Self {
            id: school.id,
            name: school.name,
            subdomain: school.subdomain,
            timezone: school.timezone,
            settings: school.settings,
            request_categories: school.request_categories,
            location: school.location,
            parent_management_enabled: false,
            employee_management_enabled: false,
            expense_management_enabled: false,
            taptime_enabled: false,
            conference_enabled: false,
            survey_enabled: false,
            drive_enabled: false,
            offer_letter_enabled: false,
            vendor_management_enabled: false,
            task_management_enabled: false,
            calendar_enabled: false,
            offer_letter_fillout_form_id: school.offer_letter_fillout_form_id.clone(),
            created_at: school.created_at,
            updated_at: school.updated_at,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RequestSettingOption {
    pub id: Uuid,
    pub label: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SchoolRequestSettingsResponse {
    pub school_id: Uuid,
    pub request_categories: Vec<RequestSettingOption>,
    pub location: Vec<RequestSettingOption>,
    pub csv_fields: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RequestSettingsOperation {
    pub operation: String,
    pub setting: String,
    pub option_id: Option<Uuid>,
    pub label: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRequestSettingsRequest {
    pub operations: Vec<RequestSettingsOperation>,
}

impl From<School> for SchoolListItem {
    fn from(school: School) -> Self {
        Self {
            id: school.id,
            name: school.name,
            subdomain: school.subdomain,
            timezone: school.timezone,
        }
    }
}

// Models for creating school with owner endpoint

#[derive(Debug, Deserialize)]
pub struct SchoolInfo {
    pub name: String,
    pub subdomain: String,
    pub timezone: Option<String>,
    pub settings: Option<Value>,
    pub parent_management_enabled: Option<bool>,
    pub employee_management_enabled: Option<bool>,
    pub expense_management_enabled: Option<bool>,
    pub taptime_enabled: Option<bool>,
    pub conference_enabled: Option<bool>,
    pub survey_enabled: Option<bool>,
    pub drive_enabled: Option<bool>,
    pub offer_letter_enabled: Option<bool>,
    pub vendor_management_enabled: Option<bool>,
    pub calendar_enabled: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct OwnerInfo {
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub phone_number: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSchoolWithOwnerRequest {
    pub school: SchoolInfo,
    pub owner: OwnerInfo,
}

#[derive(Debug, Deserialize)]
pub struct UpdateOfferLetterConfigRequest {
    pub fillout_form_id: Option<String>,
    pub offer_letter_fields: Option<Value>,
}

#[derive(Debug, Serialize)]
pub struct OwnerCreatedResponse {
    pub user_id: String,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub role: String,
    pub email_sent: bool,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct CreateSchoolWithOwnerResponse {
    pub school: SchoolResponse,
    pub owner: OwnerCreatedResponse,
}

// Models for GET school with owner endpoint

#[derive(Debug, Serialize)]
pub struct OwnerDetailsResponse {
    pub user_id: Uuid,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub phone_number: Option<String>,
    pub role: String,
    pub is_verified: bool,
    pub has_logged_in: bool,
    pub last_sign_in_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct SchoolWithOwnerResponse {
    pub school: SchoolResponse,
    pub owner: OwnerDetailsResponse,
}
