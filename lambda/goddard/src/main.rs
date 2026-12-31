#![allow(dead_code)]
use axum::{
    middleware as axum_middleware,
    routing::{delete, get, patch, post, put},
    Router,
};
use lambda_http::run;

mod config;
mod controllers;
mod dao;
mod db;
mod error;
mod middleware;
mod models;
mod services;
mod utils;

use config::database::{get_db_pool, initialize_database};
use controllers::{
    school_activity_controller::{
        list_tags as list_activity_tags, create_tag as create_activity_tag,
        update_tag as update_activity_tag, delete_tag as delete_activity_tag,
        list_activities, create_activity, update_activity, delete_activity,
        list_calendar_tasks, create_calendar_task, update_calendar_task, delete_calendar_task,
    },
    external_link_controller::{
        list_categories as list_ext_link_categories,
        create_category as create_ext_link_category,
        delete_category as delete_ext_link_category,
        reorder_categories as reorder_ext_link_categories,
        list_links as list_ext_links,
        create_link as create_ext_link,
        delete_link as delete_ext_link,
        reorder_links as reorder_ext_links,
    },
    task_controller::{
        add_comment, add_member, add_watcher, create_label, create_project, create_task,
        delete_attachment, delete_comment, delete_label, delete_project, delete_task, edit_comment,
        get_my_tasks, get_project, get_task_full, list_activity, list_labels, list_members,
        list_projects, list_school_tasks, list_tasks, move_task, register_attachment,
        remove_member, remove_watcher,
        update_label, update_member, update_project, update_task, upload_attachment_intent,
    },
    admin_controller::get_admin_dashboard_metrics,
    superadmin_controller::{
        delete_superadmin, invite_superadmin, list_superadmins, resend_superadmin_invite, update_superadmin,
    },
    auth_verification_controller::{
        clear_auth_table, create_invitation, create_invitation_enhanced, create_superadmin,
        debug_auth_users, delete_admin_user, forgot_password, get_admins_by_school,
        get_auth_verification_status, get_current_user_profile, get_invitation_summary,
        get_users_by_school_and_role, resend_admin_invite, update_admin_user,
        change_user_role, change_user_password,
        google_exchange,
        activate_account,
        impersonate_user,
        save_profile_pic_url,
        save_profile_pic_url_for_user,
    },
    class_form_override_controller::{create_class_form_override, delete_class_form_override},
    classroom_controller::{
        create_classroom, delete_classroom, get_classrooms_by_school, update_classroom,
    },
    device_token_controller::{
        device_token_status, register_device_token, unregister_device_token,
    },
    document_request_controller::{
        assign_document_recipients, change_document_status, complete_document_upload,
        create_document_request, document_assignment_history, document_file_url,
        document_recipients, document_review_queue, document_upload_intent,
        list_document_assignments, list_document_requests, my_document_assignments,
        publish_document_request, review_document_assignment, send_document_reminders,
        update_document_metadata, update_document_request, revoke_document_assignment,
        set_document_expiry, get_expiring_assignments, send_document_expiry_reminders,
        bulk_review_document_assignments, bulk_delete_document_assignments,
        update_document_assignment_secure_self, bulk_secure_document_assignments,
    },
    email_controller::send_bulk_form_reminders,
    help_center_controller::submit_help_message,
    employee_controller::{
        activate_employee, assign_admin_form, assign_employee_form, assign_staff_form_to_school,
        bulk_create_employees, complete_employee_template_pdf_upload,
        create_employee_form_template, deactivate_employee, delete_employee_form_assignment,
        delete_employee_form_template, employee_form_submission_webhook,
        employee_template_pdf_upload_intent, employee_template_pdf_url, get_current_employee,
        get_employee_by_id, get_employee_form_assignments, get_employee_form_review_queue,
        get_employee_form_templates, get_employee_forms, get_employees, get_my_form_assignments,
        invite_employee, invite_with_offer_letter, remove_employee_template_pdf, resend_employee_invite,
        bulk_review_employee_form_assignments, bulk_delete_employee_form_assignments,
        review_employee_form_assignment,
        revoke_employee_form_assignment,
        update_employee_form_metadata, send_bulk_employee_form_reminders, update_employee,
        update_employee_form_template, employee_manual_pdf_upload_intent,
        employee_manual_pdf_complete_upload, get_employee_manual_pdf_url,
        delete_employee_manual_pdf, upload_employee_manual_pdf,
        list_employee_form_assignments_by_template, get_school_members,
        hard_delete_employee_form_assignment, assign_vendor_employee_form,
        update_teacher_assignment_secure, update_teacher_assignment_secure_self,
        bulk_secure_teacher_assignments,
    },
    offer_letter_controller::{
        create_offer_letter, get_offer_letter, get_offer_letter_history, list_offer_letters,
        mark_offer_letter_viewed, mark_offer_viewed_public, offer_letter_manual_upload_intent,
        offer_letter_manual_upload_complete, offer_letter_manual_pdf_url,
        offer_letter_my_manual_pdf_url,
        offer_letter_webhook, resend_offer_letter, review_offer_letter,
        send_offer_letter, update_offer_letter,
    },
    enrollment_controller::{
        activate_invite, activate_parent, add_child, add_secondary_parent, bulk_add_secondary_parents,
        bulk_import_families, bulk_promote_enrollments, create_parent_invite, deactivate_parent,
        edit_class_transition, get_class_based_enrollments, get_class_wise_count,
        get_enrollment_children_with_forms, get_parent_details_by_school, get_school_forms,
        promote_enrollment, resend_parent_confirmation, update_child_info, update_child_status, update_parent,
    },
    expense_controller::{create_expense, delete_expense, list_expenses, update_expense},
    upload_controller::{upload_image, upload_profile_picture},
    conference_controller::{
        book_slot, cancel_booking, create_conference, delete_conference, get_conference,
        get_conference_report, get_conference_slots, get_conference_stats,
        get_classroom_student_bookings,
        list_conferences, list_my_bookings, list_my_conferences,
        send_conference_reminders, update_booking, update_conference,
    },
    drive_controller::{
        copy_item as copy_drive_item, create_folder, delete_item as delete_drive_item,
        get_download_url, get_upload_url,
        list_items as list_drive_items, move_item as move_drive_item,
        register_file, rename_item,
    },
    survey_controller::{
        close_survey, create_survey, delete_survey, get_my_response, get_public_survey, get_survey,
        get_survey_report, get_target_count, list_my_surveys, list_surveys, list_templates,
        publish_survey, reopen_survey, submit_anonymous_response, submit_survey_response,
        update_survey,
    },
    form_submission_controller::{
        create_form_submission_webhook, get_form_resume_link, get_form_submission_by_id,
        get_form_submission_versions, get_latest_form_submission, update_form_submission_status,
    },
    form_template_controller::{
        complete_form_template_pdf_upload, create_form_template, delete_form_template,
        form_template_pdf_upload_intent, form_template_pdf_url, get_form_templates_by_school,
        remove_form_template_pdf, update_form_template,
    },
    hello_controller::{health_check, hello_name, hello_world},
    nav_counts_controller::{get_admin_nav_counts, get_my_nav_counts},
    notification_controller::{list_notifications, mark_all_read, mark_read, unread_count},
    parent_details_controller::get_parent_details_by_id,
    portal_controller::{
        assign_classroom_form, get_child_demographics, get_child_forms, get_child_profile,
        get_classroom_details, get_classroom_forms, get_parent_children, get_parent_profile,
        remove_classroom_form,
    },
    request_controller::{
        create_request, delete_request, list_requests, pay_request,
        update_expected_completion_date, update_request, update_request_status,
    },
    school_controller::{
        create_school, create_school_with_owner, delete_school, get_all_schools,
        get_all_schools_with_owners, get_request_settings, get_school_with_owner,
        update_offer_letter_config, update_request_settings, update_school,
    },
    student_form_assignment_controller::{
        assign_form_to_class_students, assign_form_to_school_students,
        bulk_assign_forms_to_students, create_student_form_assignment,
        delete_student_form_assignment, download_enrollment_forms_zip, get_assignments_by_school,
        get_student_form_review_queue, update_student_form_assignment, update_approved_metadata,
        list_form_assignments_by_template, hard_delete_student_form_assignment,
        update_student_assignment_secure, update_student_assignment_secure_self,
        bulk_secure_student_assignments,
    },
    student_form_assignment_review_controller::{
        review_student_form_assignment,
        bulk_review_student_form_assignments, bulk_delete_student_form_assignments,
    },
    student_form_assignment_revoke_controller::revoke_student_form_assignment,
    student_form_assignment_manual_pdf_controller::{
        student_manual_pdf_upload_intent, student_manual_pdf_complete_upload,
        get_student_manual_pdf_url, delete_student_manual_pdf, upload_student_manual_pdf,
    },
    vendor_controller::{
        activate_vendor, assign_vendor_form, assign_vendor_form_to_school,
        bulk_create_vendors, bulk_delete_vendor_form_assignments,
        bulk_review_vendor_form_assignments, complete_vendor_template_pdf_upload,
        create_vendor_form_template, deactivate_vendor, delete_vendor_form_assignment,
        delete_vendor_form_template, delete_vendor_manual_pdf,
        get_current_vendor, get_my_vendor_form_assignments, get_school_vendor_members,
        get_vendor_by_id, get_vendor_form_assignments, get_vendor_form_review_queue,
        get_vendor_form_templates, get_vendor_forms, get_vendor_manual_pdf_url,
        get_vendors, hard_delete_vendor_form_assignment, invite_vendor,
        list_vendor_form_assignments_by_template,
        remove_vendor_template_pdf, resend_vendor_invite, review_vendor_form_assignment,
        revoke_vendor_form_assignment, send_bulk_vendor_form_reminders, update_vendor,
        update_vendor_form_metadata, update_vendor_form_template,
        upload_vendor_manual_pdf, vendor_form_submission_webhook,
        vendor_manual_pdf_complete_upload, vendor_manual_pdf_upload_intent,
        vendor_template_pdf_upload_intent, vendor_template_pdf_url,
    },
        taptime_mapping_controller::{
            activate_taptime_access, attendance_users, available_taptime_users, create_mapping, database_diagnostics, integration_status, mapping_users, mirror_own_pin, proxy_taptime_me, proxy_taptime_school, reconcile_users, update_employee_pin,
        redeem_pairing_code, setup_status, sync_access, taptime_settings, update_taptime_settings,
    },
};
use dao::{
    AdminDao, AdminPermissionDao, AuthDao, ClassFormOverrideDao, ClassroomDao, ConferenceDao,
    DeviceTokenDao, DocumentRequestDao, DriveDao, EmployeeDao, EmployeeFormAssignmentDao,
    EmployeeFormSubmissionDao, EmployeeFormTemplateDao, EnrollmentDao, FormSubmissionDao,
    FormTemplateDao, HelpCenterDao, NavCountsDao, NotificationDao, OfferLetterDao, SuperAdminDao,
    PortalDao, RequestDao, SchoolDao, StudentFormAssignmentDao, SurveyDao, TapTimeMappingDao,
    TaskDao, VendorDao, SchoolActivityDao,
};
use middleware::auth::{
    api_key_middleware, jwt_or_api_key_admin_only, jwt_or_api_key_admin_or_teacher,
    jwt_or_api_key_middleware, jwt_or_api_key_superadmin_or_owner,
};
use middleware::{cors::add_cors_headers, request_id::request_id_middleware};
use services::{
    AdminService, AuthService, ClassFormOverrideService, ClassroomService, ConferenceService,
    DocumentRequestService, DriveService, EmailService, EmployeeService, EnrollmentService,
    FilloutService, FormSubmissionService, FormTemplateService, NotificationPushTrigger,
    NotificationService, OfferLetterService, SuperAdminService, PortalService, RequestService,
    SchoolService, StudentFormAssignmentService, SupabaseClient, SurveyService,
    TapTimeMappingService, TapTimeService, TaskService, UploadService, VendorService, SchoolActivityService,
};
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables
    dotenv::dotenv().ok();

    // Log the effective, non-secret email routing configuration at boot. This is
    // intentionally read after dotenv so it reveals values inherited from the
    // process environment as well as those loaded from the env file.
    let email_provider = std::env::var("EMAIL_PROVIDER").unwrap_or_else(|_| "smtp".to_string());
    let email_from = std::env::var("EMAIL_FROM")
        .unwrap_or_else(|_| "Goddard Schools <no-reply@arjavatech.com>".to_string());
    let smtp_host = std::env::var("SMTP_HOST").unwrap_or_else(|_| "smtp.zoho.com".to_string());
    let smtp_port = std::env::var("SMTP_PORT").unwrap_or_else(|_| "587".to_string());
    println!(
        "[EmailConfig] provider={} from=\"{}\" smtp_host={} smtp_port={}",
        email_provider, email_from, smtp_host, smtp_port
    );

    // Initialize database connection
    initialize_database().await?;

    // Create the application router
    let app = create_app().await?;

    // Check if we're running in Lambda environment
    let is_lambda = std::env::var("AWS_LAMBDA_FUNCTION_NAME").is_ok();

    if is_lambda {
        // Configure lambda_http to ignore stage in path (e.g., /prod/health -> /health)
        std::env::set_var("AWS_LAMBDA_HTTP_IGNORE_STAGE_IN_PATH", "true");
        println!("Running in AWS Lambda mode");
        run(app).await.map_err(|e| format!("Lambda error: {}", e))?;
    } else {
        // Local/Docker mode
        let port = std::env::var("PORT").unwrap_or_else(|_| "9000".to_string());
        let addr = format!("0.0.0.0:{}", port);
        println!("Starting server on http://{}", addr);

        let listener = tokio::net::TcpListener::bind(&addr).await?;
        axum::serve(listener, app).await?;
    }

    Ok(())
}

async fn create_app() -> Result<Router, Box<dyn std::error::Error>> {
    let pool = get_db_pool();

    // Initialize DAOs
    let auth_dao = AuthDao::new(pool.clone());
    let school_dao = SchoolDao::new(pool.clone());
    let classroom_dao = ClassroomDao::new(pool.clone());
    let form_template_dao = FormTemplateDao::new(pool.clone());
    let class_form_override_dao = ClassFormOverrideDao::new(pool.clone());
    let enrollment_dao = EnrollmentDao::new(pool.clone());
    let form_submission_dao = FormSubmissionDao::new(pool.clone());
    let student_form_assignment_dao = StudentFormAssignmentDao::new(pool.clone());
    let portal_dao = PortalDao::new(pool.clone());
    let admin_dao = AdminDao::new(pool.clone());
    let notification_dao = NotificationDao::new(pool.clone());
    let device_token_dao = Arc::new(DeviceTokenDao::new(pool.clone()));
    let employee_dao = EmployeeDao::new(pool.clone());
    let employee_form_template_dao = EmployeeFormTemplateDao::new(pool.clone());
    let employee_form_assignment_dao = EmployeeFormAssignmentDao::new(pool.clone());
    let employee_form_submission_dao = EmployeeFormSubmissionDao::new(pool.clone());
    let request_dao = RequestDao::new(pool.clone());
    let document_request_dao = DocumentRequestDao::new(pool.clone());
    let taptime_mapping_dao = TapTimeMappingDao::new(pool.clone());
    let taptime_service = TapTimeService::from_env()?;

    // Initialize email service first (SupabaseClient depends on it)
    let email_service = Arc::new(EmailService::new());

    // Initialize Supabase client
    let supabase_client = SupabaseClient::new(email_service.clone())?;

    let taptime_mapping_service = Arc::new(TapTimeMappingService::new(
        taptime_mapping_dao,
        taptime_service.clone(),
        supabase_client.clone(),
        school_dao.clone(),
    ));

    // Initialize Fillout service (optional - only if environment variables are present)
    let fillout_service = std::env::var("FILLOUT_API_KEY")
        .map(|api_key| {
            let base_url = std::env::var("FILLOUT_API_BASE_URL").ok();
            FilloutService::new(api_key, base_url)
        })
        .ok();

    if fillout_service.is_some() {
    } else {
        println!("[WARN] Fillout service not initialized - missing environment variables");
    }

    let notification_push_trigger = NotificationPushTrigger::from_environment().await;
    let notification_service = Arc::new(NotificationService::new(
        notification_dao,
        school_dao.clone(),
        notification_push_trigger,
    ));
    let auth_service = Arc::new(AuthService::new(
        auth_dao.clone(),
        school_dao.clone(),
        supabase_client.clone(),
        notification_service.clone(),
        taptime_mapping_service.clone(),
        employee_dao.clone(),
        OfferLetterDao::new(pool.clone()),
        email_service.clone(),
        EmployeeFormTemplateDao::new(pool.clone()),
        EmployeeFormAssignmentDao::new(pool.clone()),
    ));
    let school_service = Arc::new(SchoolService::new(
        school_dao.clone(),
        supabase_client.clone(),
        auth_dao.clone(),
    ));
    let classroom_service = Arc::new(ClassroomService::new(
        classroom_dao,
        school_dao.clone(),
        notification_service.clone(),
    ));
    let upload_service = Arc::new(UploadService::new().await);
    let form_template_service = Arc::new(FormTemplateService::new(
        form_template_dao,
        school_dao.clone(),
        notification_service.clone(),
        upload_service.clone(),
    ));
    let class_form_override_service =
        Arc::new(ClassFormOverrideService::new(class_form_override_dao));
    let enrollment_service = Arc::new(EnrollmentService::new(
        enrollment_dao,
        school_dao.clone(),
        supabase_client.clone(),
        email_service.clone(),
        notification_service.clone(),
    ));
    let form_submission_service = Arc::new(if let Some(fillout) = fillout_service {
        FormSubmissionService::new_with_fillout(
            form_submission_dao,
            fillout,
            notification_service.clone(),
            StudentFormAssignmentDao::new(pool.clone()),
        )
    } else {
        FormSubmissionService::new(
            form_submission_dao,
            notification_service.clone(),
            StudentFormAssignmentDao::new(pool.clone()),
        )
    });
    let admin_permission_dao = AdminPermissionDao::new(pool.clone());

    let student_form_assignment_service = Arc::new(StudentFormAssignmentService::new(
        student_form_assignment_dao,
        email_service.clone(),
        notification_service.clone(),
        upload_service.clone(),
        admin_permission_dao.clone(),
    ));
    let portal_service = Arc::new(PortalService::new(Arc::new(portal_dao)));
    let admin_service = Arc::new(AdminService::new(admin_dao));
    let request_service = Arc::new(RequestService::new(request_dao, upload_service.clone(), school_dao.clone()));
    let document_request_service = Arc::new(DocumentRequestService::new(
        document_request_dao,
        upload_service.clone(),
        notification_service.clone(),
        email_service.clone(),
        admin_permission_dao.clone(),
    ));

    let survey_service = Arc::new(SurveyService::new(SurveyDao::new(pool.clone()), school_dao.clone(), admin_permission_dao.clone()));

    let conference_service = Arc::new(ConferenceService::new(
        ConferenceDao::new(pool.clone()),
        email_service.clone(),
        upload_service.clone(),
        school_dao.clone(),
        admin_permission_dao.clone(),
    ));

    let drive_service = Arc::new(DriveService::new(
        DriveDao::new(pool.clone()),
        upload_service.clone(),
        school_dao.clone(),
    ));

    let superadmin_service = Arc::new(SuperAdminService::new(
        SuperAdminDao::new(pool.clone()),
        auth_dao.clone(),
        school_dao.clone(),
        supabase_client.clone(),
    ));

    let employee_service = Arc::new(EmployeeService::new(
        employee_dao,
        employee_form_template_dao,
        employee_form_assignment_dao,
        employee_form_submission_dao,
        auth_dao.clone(),
        school_dao.clone(),
        supabase_client.clone(),
        email_service.clone(),
        upload_service.clone(),
        taptime_mapping_service.clone(),
        OfferLetterDao::new(pool.clone()),
        notification_service.clone(),
        admin_permission_dao.clone(),
    ));

    let offer_letter_service = Arc::new(OfferLetterService::new(
        OfferLetterDao::new(pool.clone()),
        EmployeeDao::new(pool.clone()),
        auth_dao.clone(),
        school_dao.clone(),
        email_service.clone(),
        notification_service.clone(),
        upload_service.clone(),
    ));

    let vendor_service = Arc::new(VendorService::new(
        VendorDao::new(pool.clone()),
        EmployeeFormTemplateDao::new(pool.clone()),
        EmployeeFormAssignmentDao::new(pool.clone()),
        EmployeeFormSubmissionDao::new(pool.clone()),
        auth_dao.clone(),
        school_dao.clone(),
        supabase_client.clone(),
        email_service.clone(),
        upload_service.clone(),
        notification_service.clone(),
        admin_permission_dao.clone(),
    ));

    let school_activity_service = Arc::new(SchoolActivityService::new(
        SchoolActivityDao::new(pool.clone()),
    ));

    let external_link_service = Arc::new(services::ExternalLinkService::new(
        dao::ExternalLinkDao::new(pool.clone()),
    ));

    let task_service = Arc::new(TaskService::new(
        TaskDao::new(pool.clone()),
        school_dao.clone(),
        notification_service.clone(),
        upload_service.clone(),
        email_service.clone(),
        auth_dao.clone(),
    ));

    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into()),
        )
        .with_target(false)
        .without_time()
        .init();

    let nav_counts_router = Router::new()
        .route(
            "/nav-counts",
            get(get_admin_nav_counts)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/my-nav-counts",
            get(get_my_nav_counts)
                .layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .with_state(Arc::new(NavCountsDao::new(pool.clone())));

    let taptime_mapping_router = Router::new()
        .route(
            "/taptime/settings",
            get(taptime_settings).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only))
                .patch(update_taptime_settings).layer(axum_middleware::from_fn(jwt_or_api_key_superadmin_or_owner)),
        )
        .route(
            "/taptime/setup-status",
            get(setup_status).layer(axum_middleware::from_fn(jwt_or_api_key_superadmin_or_owner)),
        )
        .route(
            "/taptime/integration-status",
            get(integration_status).layer(axum_middleware::from_fn(jwt_or_api_key_superadmin_or_owner)),
        )
        .route(
            "/taptime/setup/redeem-linking-code",
            post(redeem_pairing_code).layer(axum_middleware::from_fn(jwt_or_api_key_superadmin_or_owner)),
        )
        .route(
            "/taptime/reconcile",
            post(reconcile_users).layer(axum_middleware::from_fn(jwt_or_api_key_superadmin_or_owner)),
        )
        .route(
            "/taptime/sync-access",
            post(sync_access).layer(axum_middleware::from_fn(jwt_or_api_key_superadmin_or_owner)),
        )
        .route(
            "/taptime/mapping-users",
            get(mapping_users).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/taptime/users",
            get(mapping_users).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/taptime/attendance-users",
            get(attendance_users).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/taptime/users/:goddard_user_id/pin",
            patch(update_employee_pin).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/taptime/me/pin",
            patch(mirror_own_pin).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/taptime/me/*rest",
            get(proxy_taptime_me).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/taptime/available-users",
            get(available_taptime_users)
                .layer(axum_middleware::from_fn(jwt_or_api_key_superadmin_or_owner)),
        )
        // TEMPORARY development diagnostic; protected exactly like mapping operations.
        .route(
            "/taptime/diagnostics/database",
            get(database_diagnostics)
                .layer(axum_middleware::from_fn(jwt_or_api_key_superadmin_or_owner)),
        )
        .route(
            "/taptime/user-mappings",
            post(create_mapping).layer(axum_middleware::from_fn(jwt_or_api_key_superadmin_or_owner)),
        )
        .route(
            "/taptime/school-data/*rest",
            get(proxy_taptime_school)
                .post(proxy_taptime_school)
                .patch(proxy_taptime_school)
                .delete(proxy_taptime_school)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/taptime/activate-access",
            post(activate_taptime_access)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .with_state(taptime_mapping_service);

    // Build the application router
    let app = Router::new()
        .merge(nav_counts_router)
        .merge(taptime_mapping_router)
        // Health and Info Routes
        .route("/", get(hello_world))
        .route("/health", get(health_check))
        .route("/hello/:name", get(hello_name))
        // Authorization Verification Routes (Legacy)
        .route(
            "/auth/verification-status",
            get(get_auth_verification_status),
        )
        .route("/auth/invitation-summary", get(get_invitation_summary))
        .route(
            "/auth/invite-create",
            post(create_invitation).layer(axum_middleware::from_fn(jwt_or_api_key_superadmin_or_owner)),
        )
        .route(
            "/auth/invite-create-enhanced",
            post(create_invitation_enhanced)
                .layer(axum_middleware::from_fn(jwt_or_api_key_superadmin_or_owner)),
        )
        .route(
            "/auth/create-superadmin",
            post(create_superadmin).layer(axum_middleware::from_fn(api_key_middleware)),
        )
        .route("/auth/clear-table", delete(clear_auth_table))
        .route("/auth/debug-users", get(debug_auth_users))
        .route("/auth/users/filter", get(get_users_by_school_and_role))
        .route("/auth/google/exchange", post(google_exchange))
        .route("/auth/activate", post(activate_account))
        .route("/auth/forgot-password", post(forgot_password))
        .route(
            "/auth/impersonate",
            post(impersonate_user).layer(axum_middleware::from_fn(jwt_or_api_key_superadmin_or_owner)),
        )
        .route(
            "/auth/admin-resend-invite",
            post(resend_admin_invite)
                .layer(axum_middleware::from_fn(jwt_or_api_key_superadmin_or_owner)),
        )
        .route("/users/me", get(get_current_user_profile))
        .route(
            "/users/me/profile-pic",
            patch(save_profile_pic_url)
                .layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/users/:user_id/profile-pic",
            patch(save_profile_pic_url_for_user)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/users/admin",
            get(get_admins_by_school)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only))
                .merge(
                    put(update_admin_user)
                        .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
                )
                .merge(
                    delete(delete_admin_user)
                        .layer(axum_middleware::from_fn(jwt_or_api_key_superadmin_or_owner)),
                ),
        )
        .route(
            "/users/role",
            patch(change_user_role)
                .layer(axum_middleware::from_fn(jwt_or_api_key_superadmin_or_owner)),
        )
        .route(
            "/users/change-password",
            post(change_user_password)
                .layer(axum_middleware::from_fn(jwt_or_api_key_superadmin_or_owner)),
        )
        .with_state(auth_service)
        // School Management APIs (Admin JWT or API Key)
        .route(
            "/schools/with-owner",
            post(create_school_with_owner).layer(axum_middleware::from_fn(api_key_middleware)),
        )
        .route(
            "/schools/with-owners",
            get(get_all_schools_with_owners).layer(axum_middleware::from_fn(api_key_middleware)),
        )
        .route(
            "/schools/:id/owner",
            get(get_school_with_owner).layer(axum_middleware::from_fn(api_key_middleware)),
        )
        .route(
            "/schools",
            post(create_school).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route("/schools", get(get_all_schools)) // Public
        .route(
            "/schools",
            put(update_school).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/schools/:id",
            delete(delete_school).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/schools/:id/request-settings",
            get(get_request_settings).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/schools/:id/request-settings",
            patch(update_request_settings)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/schools/:id/offer-letter-config",
            patch(update_offer_letter_config)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .with_state(school_service)
        // Classroom Management APIs (Admin JWT or API Key)
        .route(
            "/classrooms",
            post(create_classroom).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/classrooms",
            get(get_classrooms_by_school)
                .layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/classrooms",
            put(update_classroom).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/classrooms",
            delete(delete_classroom).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .with_state(classroom_service)
        // Form Templates Management APIs (Admin JWT or API Key)
        .route(
            "/form-templates",
            post(create_form_template).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/form-templates",
            get(get_form_templates_by_school)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/form-templates",
            put(update_form_template).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/form-templates",
            delete(delete_form_template).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/form-templates/:id/pdf/upload-intent",
            post(form_template_pdf_upload_intent)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/form-templates/:id/pdf/complete-upload",
            post(complete_form_template_pdf_upload)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/form-templates/:id/pdf",
            get(form_template_pdf_url).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/form-templates/:id/pdf",
            delete(remove_form_template_pdf)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .with_state(form_template_service)
        // Class Form Overrides Management APIs (Admin JWT or API Key)
        .route(
            "/class-form-overrides",
            post(create_class_form_override)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/class-form-overrides",
            delete(delete_class_form_override)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .with_state(class_form_override_service)
        // Admin Dashboard APIs (JWT protected - Admin/SuperAdmin)
        .route(
            "/admin/dashboard-metrics",
            get(get_admin_dashboard_metrics)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .with_state(admin_service)
        // Email APIs (JWT or API Key protected - Admin/SuperAdmin only)
        .route(
            "/emails/bulk-form-reminders",
            post(send_bulk_form_reminders)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .with_state(email_service.clone())
        // Help Center (JWT protected - any authenticated user)
        .route(
            "/help-center/messages",
            post(submit_help_message)
                .layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .with_state((
            Arc::new(HelpCenterDao::new(pool.clone())),
            email_service.clone(),
            school_dao.clone(),
        ))
        // In-app Notifications (JWT protected - current user's own notifications)
        .route(
            "/notifications",
            get(list_notifications).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/notifications/unread-count",
            get(unread_count).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/notifications/mark-all-read",
            patch(mark_all_read).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/notifications/:id/read",
            patch(mark_read).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .with_state(notification_service)
        // Enrollment Management APIs (Admin JWT or API Key)
        .route(
            "/enrollments/parent-invite",
            post(create_parent_invite).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/enrollments/resend-confirmation",
            post(resend_parent_confirmation)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/enrollments/add-child",
            post(add_child).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/enrollments/parent-details-by-school",
            get(get_parent_details_by_school)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/parent/details",
            get(get_parent_details_by_school)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/enrollments/children-forms",
            get(get_enrollment_children_with_forms)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/enrollments",
            get(get_school_forms).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/enrollments/class-wise-count",
            get(get_class_wise_count).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/class-based-enrollments",
            get(get_class_based_enrollments)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/parent/:parent_id",
            get(get_parent_details_by_id)
                .layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/parent/:parent_id",
            delete(deactivate_parent)
                .patch(update_parent)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/parent/:parent_id/activate",
            patch(activate_parent).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/enrollments/:enrollment_id/secondary-parent",
            post(add_secondary_parent).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/children/:child_id/status",
            patch(update_child_status).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/children/:child_id/info",
            patch(update_child_info).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        // Class Transitions APIs (Admin JWT or API Key)
        .route(
            "/class-promotions/:enrollment_id",
            post(promote_enrollment).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/class-promotions/bulk",
            post(bulk_promote_enrollments)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/class-transitions/:enrollment_id",
            patch(edit_class_transition).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route("/enrollments/activate/:token", get(activate_invite))
        .route(
            "/enrollments/bulk-import",
            post(bulk_import_families).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/enrollments/bulk-secondary-parents",
            post(bulk_add_secondary_parents)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .with_state(enrollment_service)
        // Form Submissions Management APIs (Admin JWT or API Key)
        .route(
            "/form-submissions/webhook",
            post(create_form_submission_webhook),
        )
        .route(
            "/form-submissions/latest",
            get(get_latest_form_submission)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/form-submissions/versions",
            get(get_form_submission_versions)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/form-submissions/:submission_id",
            get(get_form_submission_by_id)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/form-submissions/:submission_id/status",
            put(update_form_submission_status)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/student-form-assignments/:assignment_id/resume-link",
            get(get_form_resume_link).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .with_state(form_submission_service)
        // Student Form Assignments Management APIs (Admin JWT or API Key)
        .route(
            "/student-form-assignments",
            post(create_student_form_assignment)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/student-form-assignments/review-queue",
            get(get_student_form_review_queue)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/student-form-assignments/list",
            get(list_form_assignments_by_template)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/student-form-assignments",
            get(get_assignments_by_school)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/student-form-assignments",
            put(update_student_form_assignment)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/student-form-assignments",
            delete(delete_student_form_assignment)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/student-form-assignments/review",
            put(review_student_form_assignment)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/student-form-assignments/bulk-review",
            post(bulk_review_student_form_assignments)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/student-form-assignments/bulk",
            delete(bulk_delete_student_form_assignments)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/student-form-assignments/revoke",
            put(revoke_student_form_assignment)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/student-form-assignments/:id/approved-metadata",
            patch(update_approved_metadata)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/student-form-assignments/:id/secure",
            patch(update_student_assignment_secure)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/student-form-assignments/:id/my-secure",
            patch(update_student_assignment_secure_self)
                .layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/student-form-assignments/bulk-secure",
            patch(bulk_secure_student_assignments)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/student-form-assignments/assign",
            post(bulk_assign_forms_to_students)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/student-form-assignments/assign-to-school",
            post(assign_form_to_school_students)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/student-form-assignments/assign-to-class",
            post(assign_form_to_class_students)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/enrollments/:enrollment_id/forms/download-zip",
            get(download_enrollment_forms_zip)
                .layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/student-form-assignments/:id/manual-pdf/upload-intent",
            post(student_manual_pdf_upload_intent)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/student-form-assignments/:id/manual-pdf/complete-upload",
            post(student_manual_pdf_complete_upload)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/student-form-assignments/:id/manual-pdf",
            get(get_student_manual_pdf_url)
                .post(upload_student_manual_pdf)
                .delete(delete_student_manual_pdf)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/student-form-assignments/:id/revoke",
            delete(hard_delete_student_form_assignment)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .with_state(student_form_assignment_service)
        // Document Requests: secure parent/employee upload and admin review workflow.
        .route(
            "/document-requests",
            post(create_document_request)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/document-requests",
            get(list_document_requests).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/document-request-recipients",
            get(document_recipients).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/document-requests/:id",
            patch(update_document_request)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/document-requests/:id/assign",
            post(assign_document_recipients)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/document-requests/:id/publish",
            post(publish_document_request)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/document-assignments",
            get(list_document_assignments)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/document-assignments/reminders",
            post(send_document_reminders)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/document-assignments/review-queue",
            get(document_review_queue).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/my-document-assignments",
            get(my_document_assignments).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/document-assignments/:id/upload-intent",
            post(document_upload_intent).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/document-assignments/:id/complete-upload",
            post(complete_document_upload)
                .layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/document-assignments/:id/review",
            post(review_document_assignment)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/document-assignments/:id/metadata",
            patch(update_document_metadata)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/document-assignments/:id/change-status",
            post(change_document_status)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/document-assignments/:id/history",
            get(document_assignment_history)
                .layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/document-submissions/:id/file",
            get(document_file_url).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/document-assignments/:id/revoke",
            delete(revoke_document_assignment)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/document-assignments/:id/expiry",
            patch(set_document_expiry)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/document-assignments/expiring",
            get(get_expiring_assignments)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/document-assignments/expiry-reminders",
            post(send_document_expiry_reminders)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/document-assignments/bulk-review",
            post(bulk_review_document_assignments)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/document-assignments/bulk",
            delete(bulk_delete_document_assignments)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/document-assignments/:id/my-secure",
            patch(update_document_assignment_secure_self)
                .layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/document-assignments/bulk-secure",
            patch(bulk_secure_document_assignments)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .with_state(document_request_service)
        // Section 10 Portal APIs (JWT or API Key with parent isolation for JWT)
        .route(
            "/parents/:parent_id/children",
            get(get_parent_children).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/parents/:parent_id/children/:child_id/profile",
            get(get_child_profile).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/parents/:parent_id/children/:child_id/forms",
            get(get_child_forms).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/classrooms/:id",
            get(get_classroom_details).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/classrooms/:id/forms",
            get(get_classroom_forms).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/classrooms/:id/forms",
            post(assign_classroom_form).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/classrooms/:id/forms/:form_id",
            delete(remove_classroom_form)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/parents/:parent_id",
            get(get_parent_profile).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/children/:child_id",
            get(get_child_demographics).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .with_state(portal_service)
        // Push notification device token registration (JWT only - per-user)
        .route(
            "/device-tokens",
            post(register_device_token).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/device-tokens",
            delete(unregister_device_token)
                .layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/device-tokens/status",
            get(device_token_status).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .with_state(device_token_dao)
        // Employee Management APIs
        .route(
            "/teachers/invite",
            post(invite_employee).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/teachers/:employee_id/resend-invite",
            post(resend_employee_invite).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/teachers/bulk",
            post(bulk_create_employees).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/teachers/me",
            get(get_current_employee).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/teachers",
            get(get_employees).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/teachers/:employee_id",
            get(get_employee_by_id).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/teachers/:employee_id",
            patch(update_employee).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/teachers/:employee_id",
            delete(deactivate_employee).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/teachers/:employee_id/activate",
            patch(activate_employee).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/teachers/:employee_id/forms",
            get(get_employee_forms).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        // Employee Form Templates (Admin only)
        .route(
            "/staff-form-templates",
            post(create_employee_form_template)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-templates",
            get(get_employee_form_templates)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-templates",
            put(update_employee_form_template)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-templates",
            delete(delete_employee_form_template)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-templates/:id/pdf/upload-intent",
            post(employee_template_pdf_upload_intent)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-templates/:id/pdf/complete-upload",
            post(complete_employee_template_pdf_upload)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-templates/:id/pdf",
            get(employee_template_pdf_url)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-templates/:id/pdf",
            delete(remove_employee_template_pdf)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        // School members — unified employees + admins list for form assignment UI
        .route(
            "/school-members",
            get(get_school_members).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        // Admin Form Assignments (SuperAdmin assigns forms to admin users)
        .route(
            "/admin-form-assignments",
            post(assign_admin_form).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        // Vendor Form Assignments (Admin assigns employee form templates to vendors)
        .route(
            "/vendor-employee-form-assignments",
            post(assign_vendor_employee_form).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        // My Form Assignments (any authenticated user — admin or employee — sees their own)
        .route(
            "/my-form-assignments",
            get(get_my_form_assignments).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        // Employee Form Assignments (Admin manages; Employee reads)
        .route(
            "/staff-form-assignments",
            post(assign_employee_form).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-assignments/review-queue",
            get(get_employee_form_review_queue)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-assignments/list",
            get(list_employee_form_assignments_by_template)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-assignments/assign-to-school",
            post(assign_staff_form_to_school)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-assignments",
            get(get_employee_form_assignments)
                .layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/staff-form-assignments",
            delete(delete_employee_form_assignment)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-assignments/review",
            put(review_employee_form_assignment)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-assignments/bulk-review",
            post(bulk_review_employee_form_assignments)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-assignments/bulk",
            delete(bulk_delete_employee_form_assignments)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-assignments/revoke",
            post(revoke_employee_form_assignment)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-assignments/:id/approved-metadata",
            patch(update_employee_form_metadata)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-assignments/:id/secure",
            patch(update_teacher_assignment_secure)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-assignments/:id/my-secure",
            patch(update_teacher_assignment_secure_self)
                .layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/staff-form-assignments/bulk-secure",
            patch(bulk_secure_teacher_assignments)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        // Fillout webhook for employee form submissions (public)
        .route(
            "/staff-form-submissions/webhook",
            post(employee_form_submission_webhook),
        )
        // Unified staff webhook URL used by Fillout form builder config
        .route(
            "/employee-form-submissions/webhook",
            post(employee_form_submission_webhook),
        )
        // Bulk employee form reminders
        .route(
            "/emails/bulk-staff-form-reminders",
            post(send_bulk_employee_form_reminders)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-assignments/:id/manual-pdf/upload-intent",
            post(employee_manual_pdf_upload_intent)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-assignments/:id/manual-pdf/complete-upload",
            post(employee_manual_pdf_complete_upload)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-assignments/:id/manual-pdf",
            get(get_employee_manual_pdf_url)
                .post(upload_employee_manual_pdf)
                .delete(delete_employee_manual_pdf)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/offer-letters/invite",
            post(invite_with_offer_letter).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/staff-form-assignments/:id/revoke",
            delete(hard_delete_employee_form_assignment)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .with_state(employee_service)
        // Vendor Management APIs
        .route(
            "/vendors/invite",
            post(invite_vendor).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendors/invite-with-offer-letter",
            post(invite_vendor).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendors/:vendor_id/resend-invite",
            post(resend_vendor_invite).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendors/bulk",
            post(bulk_create_vendors).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendors/me",
            get(get_current_vendor).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/vendors",
            get(get_vendors).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendors/:vendor_id",
            get(get_vendor_by_id).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/vendors/:vendor_id",
            patch(update_vendor).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendors/:vendor_id",
            delete(deactivate_vendor).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendors/:vendor_id/activate",
            patch(activate_vendor).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendors/:vendor_id/forms",
            get(get_vendor_forms).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        // Vendor Form Templates
        .route(
            "/vendor-form-templates",
            post(create_vendor_form_template)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendor-form-templates",
            get(get_vendor_form_templates)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendor-form-templates",
            put(update_vendor_form_template)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendor-form-templates",
            delete(delete_vendor_form_template)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendor-form-templates/:id/pdf/upload-intent",
            post(vendor_template_pdf_upload_intent)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendor-form-templates/:id/pdf/complete-upload",
            post(complete_vendor_template_pdf_upload)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendor-form-templates/:id/pdf",
            get(vendor_template_pdf_url)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendor-form-templates/:id/pdf",
            delete(remove_vendor_template_pdf)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        // Vendor school members list
        .route(
            "/vendor-school-members",
            get(get_school_vendor_members).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        // Vendor my form assignments
        .route(
            "/my-vendor-form-assignments",
            get(get_my_vendor_form_assignments).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        // Vendor Form Assignments
        .route(
            "/vendor-form-assignments",
            post(assign_vendor_form).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendor-form-assignments/review-queue",
            get(get_vendor_form_review_queue)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendor-form-assignments/list",
            get(list_vendor_form_assignments_by_template)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendor-form-assignments/assign-to-school",
            post(assign_vendor_form_to_school)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendor-form-assignments",
            get(get_vendor_form_assignments)
                .layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/vendor-form-assignments",
            delete(delete_vendor_form_assignment)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendor-form-assignments/review",
            put(review_vendor_form_assignment)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendor-form-assignments/bulk-review",
            post(bulk_review_vendor_form_assignments)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendor-form-assignments/bulk",
            delete(bulk_delete_vendor_form_assignments)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendor-form-assignments/revoke",
            post(revoke_vendor_form_assignment)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendor-form-assignments/:id/approved-metadata",
            patch(update_vendor_form_metadata)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        // Fillout webhook for vendor form submissions (public)
        .route(
            "/vendor-form-submissions/webhook",
            post(vendor_form_submission_webhook),
        )
        // Bulk vendor form reminders
        .route(
            "/emails/bulk-vendor-form-reminders",
            post(send_bulk_vendor_form_reminders)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendor-form-assignments/:id/manual-pdf/upload-intent",
            post(vendor_manual_pdf_upload_intent)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendor-form-assignments/:id/manual-pdf/complete-upload",
            post(vendor_manual_pdf_complete_upload)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendor-form-assignments/:id/manual-pdf",
            get(get_vendor_manual_pdf_url)
                .post(upload_vendor_manual_pdf)
                .delete(delete_vendor_manual_pdf)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/vendor-form-assignments/:id/revoke",
            delete(hard_delete_vendor_form_assignment)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .with_state(vendor_service)
        // Procurement — Requests & Expenses (single table, single service)
        .route(
            "/requests",
            get(list_requests).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/requests",
            post(create_request).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/requests/:id/status",
            patch(update_request_status).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/requests/:id/expected-completion-date",
            patch(update_expected_completion_date)
                .layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/requests/:id",
            patch(update_request).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/requests/:id/pay",
            post(pay_request).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/requests/:id",
            delete(delete_request).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/expenses",
            get(list_expenses).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/expenses",
            post(create_expense).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/expenses/:id",
            patch(update_expense).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/expenses/:id",
            delete(delete_expense).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .with_state(request_service)
        // Surveys
        .route(
            "/surveys",
            get(list_surveys).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/surveys",
            post(create_survey).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/surveys/templates",
            get(list_templates).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/surveys/target-count",
            get(get_target_count).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/surveys/:id",
            get(get_survey).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/surveys/:id",
            patch(update_survey).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/surveys/:id",
            delete(delete_survey).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/surveys/:id/publish",
            patch(publish_survey).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/surveys/:id/close",
            patch(close_survey).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/surveys/:id/reopen",
            patch(reopen_survey).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/surveys/:id/report",
            get(get_survey_report).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/surveys/:id/responses",
            post(submit_survey_response)
                .layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/surveys/:id/my-response",
            get(get_my_response).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/surveys/:id/responses/public",
            post(submit_anonymous_response), // no auth — anonymous surveys
        )
        .route(
            "/surveys/:id/public",
            get(get_public_survey), // no auth — anonymous survey fetch
        )
        .route(
            "/my-surveys",
            get(list_my_surveys).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .with_state(survey_service)
        // Conference APIs
        .route(
            "/conferences",
            get(list_conferences).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/conferences",
            post(create_conference).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/conferences/stats",
            get(get_conference_stats).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/conferences/:id",
            get(get_conference).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/conferences/:id",
            patch(update_conference).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/conferences/:id",
            delete(delete_conference).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/conferences/:id/report",
            get(get_conference_report).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/conferences/:id/remind",
            post(send_conference_reminders).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/conferences/:id/slots",
            get(get_conference_slots).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/conferences/:id/student-bookings",
            get(get_classroom_student_bookings).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/my-conferences",
            get(list_my_conferences).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/conference-bookings",
            post(book_slot).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/my-conference-bookings",
            get(list_my_bookings).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/conference-bookings/:id",
            patch(update_booking).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/conference-bookings/:id",
            delete(cancel_booking).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .with_state(conference_service)
        // Image upload
        .route(
            "/uploads/image",
            post(upload_image).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/uploads/profile-picture",
            post(upload_profile_picture).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .with_state(Arc::clone(&upload_service))
        // Drive APIs
        .route(
            "/drive/upload-url",
            post(get_upload_url).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/drive/items/file",
            post(register_file).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/drive/items/folder",
            post(create_folder).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/drive/items",
            get(list_drive_items).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/drive/items/:id/url",
            get(get_download_url).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/drive/items/:id",
            patch(rename_item).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/drive/items/:id",
            delete(delete_drive_item).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/drive/items/:id/move",
            patch(move_drive_item).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/drive/items/:id/copy",
            post(copy_drive_item).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .with_state(drive_service)
        // SuperAdmin Management APIs — read (all admins), writes (SuperAdmin only)
        .route(
            "/superadmins",
            get(list_superadmins).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/superadmins/invite",
            post(invite_superadmin).layer(axum_middleware::from_fn(jwt_or_api_key_superadmin_or_owner)),
        )
        .route(
            "/superadmins/resend-invite",
            post(resend_superadmin_invite).layer(axum_middleware::from_fn(jwt_or_api_key_superadmin_or_owner)),
        )
        .route(
            "/superadmins/:id",
            put(update_superadmin).layer(axum_middleware::from_fn(jwt_or_api_key_superadmin_or_owner)),
        )
        .route(
            "/superadmins/:id",
            delete(delete_superadmin).layer(axum_middleware::from_fn(jwt_or_api_key_superadmin_or_owner)),
        )
        .with_state(superadmin_service)
        // Offer Letter APIs
        .route(
            "/teachers/:employee_id/offer-letter",
            post(create_offer_letter).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/teachers/:employee_id/offer-letter",
            get(get_offer_letter).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/teachers/:employee_id/offer-letter",
            patch(update_offer_letter).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/teachers/:employee_id/offer-letter/send",
            post(send_offer_letter).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/teachers/:employee_id/offer-letter/resend",
            post(resend_offer_letter).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/teachers/:employee_id/offer-letter/review",
            post(review_offer_letter).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/teachers/:employee_id/offer-letter/view",
            post(mark_offer_letter_viewed).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/teachers/:employee_id/offer-letter/history",
            get(get_offer_letter_history).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/offer-letters",
            get(list_offer_letters).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/offer-letters/webhook",
            post(offer_letter_webhook),
        )
        .route(
            "/offer-letters/:id/mark-viewed",
            post(mark_offer_viewed_public),
        )
        .route(
            "/teachers/:employee_id/offer-letter/manual-upload-intent",
            post(offer_letter_manual_upload_intent).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/teachers/:employee_id/offer-letter/manual-upload-complete",
            post(offer_letter_manual_upload_complete).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/teachers/me/offer-letter/manual-pdf-url",
            get(offer_letter_my_manual_pdf_url).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/teachers/:employee_id/offer-letter/manual-pdf-url",
            get(offer_letter_manual_pdf_url).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .with_state(offer_letter_service)
        // Task Management APIs — Projects
        .route(
            "/task-projects",
            post(create_project).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/task-projects",
            get(list_projects).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/task-projects/:id",
            get(get_project).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/task-projects/:id",
            patch(update_project).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/task-projects/:id",
            delete(delete_project).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/task-projects/:id/members",
            get(list_members).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/task-projects/:id/members",
            post(add_member).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/task-projects/:id/members/:user_id",
            patch(update_member).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/task-projects/:id/members/:user_id",
            delete(remove_member).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/task-projects/:id/tasks",
            post(create_task).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/task-projects/:id/tasks",
            get(list_tasks).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        // Task Management APIs — Individual tasks
        .route(
            "/tasks/:id",
            get(get_task_full).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/tasks/:id",
            patch(update_task).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/tasks/:id",
            delete(delete_task).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/tasks/:id/move",
            patch(move_task).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/tasks/:id/activity",
            get(list_activity).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        // Task Management APIs — Attachments (Phase 2)
        .route(
            "/tasks/:id/attachments/upload-url",
            post(upload_attachment_intent).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/tasks/:id/attachments",
            post(register_attachment).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/tasks/:task_id/attachments/:attachment_id",
            delete(delete_attachment).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        // Task Management APIs — Comments (Phase 2)
        .route(
            "/tasks/:id/comments",
            post(add_comment).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/tasks/:task_id/comments/:comment_id",
            patch(edit_comment).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/tasks/:task_id/comments/:comment_id",
            delete(delete_comment).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        // Task Management APIs — Watchers (Phase 3)
        .route(
            "/tasks/:id/watchers",
            post(add_watcher).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/tasks/:task_id/watchers/:user_id",
            delete(remove_watcher).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        // Task Management APIs — My tasks (Phase 5)
        .route(
            "/my-tasks",
            get(get_my_tasks).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/school-tasks",
            get(list_school_tasks).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        // Task Management APIs — Labels (Phase 3)
        .route(
            "/task-labels",
            get(list_labels).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/task-labels",
            post(create_label).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/task-labels/:label_id",
            patch(update_label).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/task-labels/:label_id",
            delete(delete_label).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .with_state(task_service)
        // School Activity APIs
        .route(
            "/school-activity-tags",
            get(list_activity_tags).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/school-activity-tags",
            post(create_activity_tag).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/school-activity-tags/:id",
            patch(update_activity_tag).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/school-activity-tags/:id",
            delete(delete_activity_tag).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/school-activities",
            get(list_activities).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/school-activities",
            post(create_activity).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/school-activities/:id",
            patch(update_activity).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/school-activities/:id",
            delete(delete_activity).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/school-calendar-tasks",
            get(list_calendar_tasks).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/school-calendar-tasks",
            post(create_calendar_task).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/school-calendar-tasks/:id",
            patch(update_calendar_task).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .route(
            "/school-calendar-tasks/:id",
            delete(delete_calendar_task).layer(axum_middleware::from_fn(jwt_or_api_key_admin_only)),
        )
        .with_state(school_activity_service)
        // External Link APIs
        .route(
            "/external-link-categories",
            get(list_ext_link_categories).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/external-link-categories",
            post(create_ext_link_category).layer(axum_middleware::from_fn(jwt_or_api_key_admin_or_teacher)),
        )
        .route(
            "/external-link-categories/:id",
            delete(delete_ext_link_category).layer(axum_middleware::from_fn(jwt_or_api_key_admin_or_teacher)),
        )
        .route(
            "/external-link-categories/reorder",
            patch(reorder_ext_link_categories).layer(axum_middleware::from_fn(jwt_or_api_key_admin_or_teacher)),
        )
        .route(
            "/external-links",
            get(list_ext_links).layer(axum_middleware::from_fn(jwt_or_api_key_middleware)),
        )
        .route(
            "/external-links",
            post(create_ext_link).layer(axum_middleware::from_fn(jwt_or_api_key_admin_or_teacher)),
        )
        .route(
            "/external-links/:id",
            delete(delete_ext_link).layer(axum_middleware::from_fn(jwt_or_api_key_admin_or_teacher)),
        )
        .route(
            "/external-links/reorder",
            patch(reorder_ext_links).layer(axum_middleware::from_fn(jwt_or_api_key_admin_or_teacher)),
        )
        .with_state(external_link_service)
        .layer(axum::Extension(upload_service))
        .layer(axum_middleware::from_fn(request_id_middleware))
        .layer(axum_middleware::from_fn(add_cors_headers))
        .layer(axum::extract::DefaultBodyLimit::max(10 * 1024 * 1024)); // 10 MB

    Ok(app)
}
