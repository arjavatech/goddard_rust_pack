use crate::models::email::{
    ChildAddedNotification, ChildArchivedNotification, FormApprovedNotification,
    FormAssignedNotification, FormRejectedNotification, ParentDeactivatedNotification,
};
use chrono::{DateTime, NaiveDate, Utc};

/// Renders the parent invite email HTML.
pub fn parent_invite_html(first_name: &str, last_name: &str, login_url: &str) -> String {
    let accent = "#3498db";
    let headline = "Welcome to The Goddard School".to_string();
    let preheader = "Your enrollment at The Goddard School has been approved. Set up your account to access the parent portal.".to_string();
    let body = format!(
        r#"<p>Dear {first_name} {last_name},</p>
          <p>We are pleased to inform you that your enrollment request at <strong>The Goddard School</strong>
          has been received and approved.</p>
          <p>Click the button below to set your password and access the parent portal.
          You can also sign in with Google using this email address.</p>"#,
        first_name = html_escape(first_name),
        last_name = html_escape(last_name),
    );
    let cta = cta_button("Set Your Password", login_url, accent);
    render_shell(accent, &headline, &preheader, &body, &cta)
}

/// Renders the admin / SuperAdmin invite email HTML.
pub fn admin_invite_html(
    first_name: &str,
    last_name: &str,
    school_name: &str,
    role: &str,
    login_url: &str,
) -> String {
    let accent = "#3498db";
    let headline = format!("Welcome to {} — {} Access", html_escape(school_name), role);
    let preheader = format!(
        "You've been designated as {} at {}. Set up your account to get started.",
        role, school_name
    );
    let body = format!(
        r#"<p>Dear {first_name} {last_name},</p>
          <p>You have been designated as the <strong>{role}</strong> for <strong>{school}</strong>.
          This grants you full access to manage your school's operations, staff, and enrollment processes.</p>
          <div style="background:#f8f9fa;padding:16px 20px;border-radius:6px;margin:20px 0;">
            <p style="margin:0 0 10px 0;"><strong>To get started:</strong></p>
            <ol style="margin:0;padding-left:20px;">
              <li>Click the button below to set your password</li>
              <li>Log in with your email and password</li>
              <li>Or, sign in with Google using this email address</li>
            </ol>
          </div>
          <p style="font-size:14px;color:#666;">If you did not request this access or believe you received this email in error,
          please contact our support team immediately.</p>"#,
        first_name = html_escape(first_name),
        last_name = html_escape(last_name),
        role = role,
        school = html_escape(school_name),
    );
    let cta = cta_button("Set Your Password", login_url, accent);
    render_shell(accent, &headline, &preheader, &body, &cta)
}

// =====================================================
// OTP login email
// =====================================================

/// Renders the email containing the 6-digit one-time login code.
pub fn otp_email_html(first_name: &str, otp_code: &str, school_name: &str) -> String {
    let accent = "#3498db";
    let headline = format!("Your login code for {}", html_escape(school_name));
    let preheader = format!("Use the code below to sign in to {}. Valid for 1 minute.", school_name);

    let body = format!(
        r#"<p>Hi {first_name},</p>
          <p>Use the code below to log in to <strong>{school}</strong>. This code is valid for <strong>1 minute</strong> and can only be used once.</p>
          <div style="text-align:center;margin:32px 0;">
            <span style="display:inline-block;padding:20px 40px;background:#f4f8ff;border:2px solid #3498db;border-radius:8px;font-size:36px;font-weight:bold;letter-spacing:12px;color:#2c3e50;font-family:monospace;">{code}</span>
          </div>
          <p style="color:#666;font-size:14px;">If you did not request this code, you can safely ignore this email. Someone may have entered your email address by mistake.</p>
          <p style="color:#666;font-size:14px;margin-top:8px;"><strong>Never share this code with anyone.</strong></p>"#,
        first_name = html_escape(first_name),
        school = html_escape(school_name),
        code = html_escape(otp_code),
    );

    render_shell(accent, &headline, &preheader, &body, "")
}

// =====================================================
// Parent lifecycle notification templates
// See docs/EMAIL_NOTIFICATIONS.md
// =====================================================

/// Shared visual shell used by all parent lifecycle notifications.
/// Keeps header/footer/typography consistent and lets each template focus on its body content.
fn render_shell(
    accent: &str,
    headline: &str,
    preheader: &str,
    body_html: &str,
    cta_block: &str,
) -> String {
    format!(
        r#"<html>
  <body style="margin:0;padding:0;background-color:#f9f9f9;font-family:Arial,Helvetica,sans-serif;color:#333;line-height:1.6;">
    <div style="display:none;max-height:0;overflow:hidden;font-size:1px;color:#f9f9f9;">{preheader}</div>

    <div style="max-width:600px;margin:0 auto;padding:30px 20px;">
      <div style="background:#ffffff;border:1px solid #e0e0e0;border-radius:8px;padding:32px;">
        <div style="height:4px;background:{accent};border-radius:4px;margin-bottom:24px;"></div>

        <h2 style="color:#2c3e50;margin:0 0 16px 0;font-size:20px;">{headline}</h2>

        {body}

        {cta}

        <hr style="border:none;border-top:1px solid #e0e0e0;margin:28px 0;">

        <p style="margin:0;color:#666;font-size:14px;">
          Warm regards,<br>
          <strong>The Goddard School Team</strong>
        </p>
      </div>

      <p style="text-align:center;color:#999;font-size:12px;margin-top:16px;">
        This is an automated message. Please do not reply to this email.
      </p>
    </div>
  </body>
</html>"#,
        accent = accent,
        headline = headline,
        preheader = html_escape(preheader),
        body = body_html,
        cta = cta_block,
    )
}

fn cta_button(label: &str, url: &str, color: &str) -> String {
    format!(
        r#"<p style="text-align:center;margin:28px 0 0 0;">
            <a href="{url}" style="display:inline-block;padding:14px 28px;background:{color};color:#ffffff;text-decoration:none;border-radius:5px;font-weight:bold;font-size:15px;">{label}</a>
          </p>"#,
        url = url,
        color = color,
        label = label,
    )
}

fn details_card(rows: &[(&str, String)]) -> String {
    let row_html: String = rows
        .iter()
        .map(|(label, value)| {
            format!(
                r#"<tr>
                    <td style="padding:6px 12px 6px 0;color:#666;font-size:14px;white-space:nowrap;"><strong>{label}</strong></td>
                    <td style="padding:6px 0;color:#333;font-size:14px;">{value}</td>
                  </tr>"#,
                label = html_escape(label),
                value = html_escape(value),
            )
        })
        .collect();

    format!(
        r#"<table role="presentation" cellpadding="0" cellspacing="0" border="0" style="width:100%;background:#f7f9fb;border:1px solid #e0e0e0;border-radius:6px;padding:16px;margin:16px 0;">
            <tbody>{rows}</tbody>
          </table>"#,
        rows = row_html,
    )
}

pub(crate) fn html_escape(input: impl AsRef<str>) -> String {
    input
        .as_ref()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Renders the shared bulk-form-reminder template. Arguments may be provider
/// merge placeholders (for example, `{{parent_name}}`) so one batch request
/// can personalize every recipient.
pub fn bulk_form_reminder_html(
    parent_name: &str,
    introduction: &str,
    children_html: &str,
    closing: &str,
    login_url: &str,
) -> String {
    let accent = "#3498db";
    let headline = "Forms need your attention";
    let preheader = "You have one or more outstanding forms to complete.";
    let cta = cta_button("Go to Login", login_url, accent);
    let body = format!(
        r#"<p>Dear <strong>{parent_name}</strong>,</p>
          <p>{introduction}</p>
          {children_html}
          <p style="margin-top:20px;">{closing}</p>
          <p>Please log in to the system and complete the required forms.</p>
          {cta}
          <p style="margin:16px 0 0;color:#666;font-size:14px;">If the button does not work, copy and paste this link into your browser:</p>
          <p style="margin:6px 0 0;word-break:break-all;"><a href="{login_url}" style="color:#3498db;text-decoration:underline;">{login_url}</a></p>
          <p>If you have any questions, please contact our school management team.</p>
          <p>Thank you.</p>"#,
    );

    render_shell(accent, headline, preheader, &body, "")
}

pub fn bulk_document_reminder_html(
    recipient_name: &str,
    introduction: &str,
    documents_html: &str,
    login_url: &str,
) -> String {
    let accent = "#1e4b83";
    let headline = "Documents need your attention";
    let preheader = "You have one or more outstanding document requests.";
    let cta = cta_button("View Documents", login_url, accent);
    let body = format!(
        r#"<p>Dear <strong>{recipient_name}</strong>,</p>
          <p>{introduction}</p>
          {documents_html}
          <p style="margin-top:20px;">Please log in to upload or re-upload the required document.</p>
          {cta}
          <p style="margin-top:16px;color:#666;font-size:14px;">If you have questions, please contact your school management team.</p>"#,
    );
    render_shell(accent, headline, preheader, &body, "")
}

fn fmt_datetime(dt: DateTime<Utc>) -> String {
    dt.format("%B %d, %Y at %I:%M %p UTC").to_string()
}

fn fmt_date_only(d: Option<NaiveDate>) -> String {
    match d {
        Some(date) => date.format("%B %d, %Y").to_string(),
        None => "Not provided".to_string(),
    }
}

// ----- Template 1: Form Approved -----

pub fn form_approved_html(payload: &FormApprovedNotification) -> String {
    let accent = "#27ae60"; // success green
    let headline = format!(
        "Good news — {} has been approved",
        html_escape(&payload.form_name)
    );
    let preheader = format!(
        "The {} you submitted for {} has been reviewed and approved by your Goddard School team.",
        payload.form_name, payload.child_name
    );

    let details = details_card(&[
        ("Form", payload.form_name.clone()),
        ("Child", payload.child_name.clone()),
        ("Status", "Approved".to_string()),
        ("Reviewed on", fmt_datetime(payload.reviewed_on)),
        ("Reviewer", payload.reviewer_name.clone()),
    ]);

    let notes_block = match payload.notes.as_ref().filter(|s| !s.trim().is_empty()) {
        Some(notes) => format!(
            r#"<div style="background:#f1f8f4;border-left:4px solid {accent};padding:12px 16px;margin:16px 0;border-radius:4px;">
                <p style="margin:0 0 6px 0;font-size:13px;color:#27ae60;text-transform:uppercase;letter-spacing:0.5px;"><strong>Notes from your reviewer</strong></p>
                <p style="margin:0;color:#333;font-size:14px;">{notes}</p>
              </div>"#,
            accent = accent,
            notes = html_escape(notes),
        ),
        None => String::new(),
    };

    let body = format!(
        r#"<p>Dear {first_name},</p>
          <p>Great news — the <strong>{form}</strong> you submitted for <strong>{child}</strong> has been reviewed and approved by the Goddard School team.</p>
          {details}
          {notes}
          <p style="margin-top:20px;">No further action is needed on this form. You can view all of your child's forms anytime from your parent dashboard.</p>
          <p style="margin-top:8px;color:#666;font-size:14px;">If you have any questions, please reach out to your school's administrator.</p>"#,
        first_name = html_escape(&payload.parent_first_name),
        form = html_escape(&payload.form_name),
        child = html_escape(&payload.child_name),
        details = details,
        notes = notes_block,
    );

    let cta = cta_button("Open Parent Dashboard", &payload.dashboard_url, "#3498db");

    render_shell(accent, &headline, &preheader, &body, &cta)
}

// ----- Template 2: Form Rejected -----

pub fn form_rejected_html(payload: &FormRejectedNotification) -> String {
    let accent = "#e67e22"; // warning orange
    let headline = format!(
        "Action needed: {} requires updates",
        html_escape(&payload.form_name)
    );
    let preheader = format!(
        "Please review the notes and resubmit the {} for {}.",
        payload.form_name, payload.child_name
    );

    let details = details_card(&[
        ("Form", payload.form_name.clone()),
        ("Child", payload.child_name.clone()),
        ("Status", "Needs Updates".to_string()),
        ("Reviewed on", fmt_datetime(payload.reviewed_on)),
        ("Reviewer", payload.reviewer_name.clone()),
    ]);

    let notes_text = payload
        .notes
        .as_ref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Please contact your school administrator for details.".to_string());

    let body = format!(
        r#"<p>Dear {first_name},</p>
          <p>Thank you for submitting the <strong>{form}</strong> for <strong>{child}</strong>. After review, our team has asked for a few updates before the form can be approved.</p>
          {details}
          <div style="background:#fdf3e7;border-left:4px solid {accent};padding:12px 16px;margin:16px 0;border-radius:4px;">
            <p style="margin:0 0 6px 0;font-size:13px;color:#b9651b;text-transform:uppercase;letter-spacing:0.5px;"><strong>What needs attention</strong></p>
            <p style="margin:0;color:#333;font-size:14px;">{notes}</p>
          </div>
          <p style="margin:18px 0 6px 0;"><strong>Next steps</strong></p>
          <ol style="margin:0;padding-left:20px;color:#333;">
            <li>Open your parent dashboard</li>
            <li>Locate <strong>{form}</strong> under <strong>{child}</strong></li>
            <li>Make the requested updates and resubmit</li>
          </ol>
          <p style="margin-top:18px;color:#666;font-size:14px;">If anything is unclear, your school's administrator is happy to help.</p>"#,
        first_name = html_escape(&payload.parent_first_name),
        form = html_escape(&payload.form_name),
        child = html_escape(&payload.child_name),
        details = details,
        notes = html_escape(&notes_text),
        accent = accent,
    );

    let cta = cta_button("Update Form Now", &payload.dashboard_url, accent);

    render_shell(accent, &headline, &preheader, &body, &cta)
}

// ----- Template 3: Additional Child Added -----

pub fn child_added_html(payload: &ChildAddedNotification) -> String {
    let accent = "#3498db";
    let headline = format!(
        "{} has been added to your account",
        html_escape(&payload.child_name)
    );
    let preheader = format!(
        "{} is now enrolled in {}. {} new forms are ready for you.",
        payload.child_name, payload.classroom_name, payload.form_count
    );

    let details = details_card(&[
        ("Child", payload.child_name.clone()),
        ("Date of birth", fmt_date_only(payload.child_dob)),
        ("Classroom", payload.classroom_name.clone()),
        ("School", payload.school_name.clone()),
        ("Added on", fmt_datetime(payload.added_on)),
    ]);

    let forms_line = if payload.form_count == 0 {
        "No forms have been assigned yet — your administrator will let you know if any are needed."
            .to_string()
    } else if payload.form_count == 1 {
        format!(
            "We've assigned <strong>1 enrollment form</strong> for {}. To get your child fully enrolled, please log in to your parent dashboard and complete it at your earliest convenience.",
            html_escape(&payload.child_name)
        )
    } else {
        format!(
            "We've assigned <strong>{} enrollment forms</strong> for {}. To get your child fully enrolled, please log in to your parent dashboard and complete them at your earliest convenience.",
            payload.form_count,
            html_escape(&payload.child_name)
        )
    };

    let body = format!(
        r#"<p>Dear {first_name},</p>
          <p>We're delighted to confirm that <strong>{child}</strong> has been added to your Goddard School account.</p>
          {details}
          <p style="margin:18px 0 6px 0;"><strong>What's next</strong></p>
          <p style="margin-top:6px;">{forms_line}</p>
          <p style="margin-top:14px;color:#555;">You'll continue to use the same login you already use for your other child(ren) — everything will appear together in one place.</p>
          <p style="margin-top:14px;color:#666;font-size:14px;">If you have any questions, please reach out to your school's administrator.</p>"#,
        first_name = html_escape(&payload.parent_first_name),
        child = html_escape(&payload.child_name),
        details = details,
        forms_line = forms_line,
    );

    let cta = if payload.form_count > 0 {
        cta_button("Complete Enrollment Forms", &payload.dashboard_url, accent)
    } else {
        cta_button("Open Parent Dashboard", &payload.dashboard_url, accent)
    };

    render_shell(accent, &headline, &preheader, &body, &cta)
}

// ----- Template 4: Parent Account Deactivated -----

pub fn parent_deactivated_html(payload: &ParentDeactivatedNotification) -> String {
    let accent = "#7f8c8d"; // muted slate
    let headline = "Your parent account has been deactivated".to_string();
    let preheader = format!(
        "Your account access at {} has been deactivated. Contact your school administrator if this was unexpected.",
        payload.school_name
    );

    let details = details_card(&[
        ("Account", payload.parent_full_name.clone()),
        ("School", payload.school_name.clone()),
        ("Status", "Deactivated".to_string()),
        ("Effective", fmt_datetime(payload.deactivated_on)),
        ("Children", payload.children_count.to_string()),
        ("Enrollments", payload.enrollments_count.to_string()),
    ]);

    let body = format!(
        r#"<p>Dear {first_name},</p>
          <p>We're writing to let you know that your parent account at <strong>{school}</strong> has been deactivated by your school administrator.</p>
          {details}
          <p style="margin:18px 0 6px 0;"><strong>What this means</strong></p>
          <ul style="margin:0;padding-left:20px;color:#333;">
            <li>You will no longer be able to sign in to the parent dashboard</li>
            <li>Your child(ren)'s active enrollments have been deactivated</li>
            <li>Any pending forms will be paused</li>
          </ul>
          <p style="margin-top:18px;">If you believe this was done in error, or you would like to discuss next steps, please contact your school administrator as soon as possible.</p>
          <p style="margin-top:14px;color:#555;">We appreciate the time you've spent as part of the Goddard School community.</p>"#,
        first_name = html_escape(&payload.parent_first_name),
        school = html_escape(&payload.school_name),
        details = details,
    );

    render_shell(accent, &headline, &preheader, &body, "")
}

// ----- Template 6: New Form Assigned -----

pub fn form_assigned_html(payload: &FormAssignedNotification) -> String {
    let accent = "#3498db"; // informational blue
    let headline = format!(
        "New form for {}: {}",
        html_escape(&payload.child_name),
        html_escape(&payload.form_name),
    );
    let preheader = format!(
        "A new {} has been assigned for {}. Please complete it from your parent dashboard.",
        payload.form_name, payload.child_name
    );

    let due_text = match payload.due_date {
        Some(date) => date.format("%B %d, %Y").to_string(),
        None => "At your earliest convenience".to_string(),
    };
    let requirement_text = if payload.is_required {
        "Required"
    } else {
        "Optional"
    };

    let details = details_card(&[
        ("Form", payload.form_name.clone()),
        ("Child", payload.child_name.clone()),
        ("School", payload.school_name.clone()),
        ("Requirement", requirement_text.to_string()),
        ("Due", due_text),
        ("Assigned on", fmt_datetime(payload.assigned_on)),
    ]);

    let body = format!(
        r#"<p>Dear {first_name},</p>
          <p>A new form has been assigned for <strong>{child}</strong>. Please take a moment to review and complete the <strong>{form}</strong> from your parent dashboard.</p>
          {details}
          <p style="margin:18px 0 6px 0;"><strong>How to complete the form</strong></p>
          <ol style="margin:0;padding-left:20px;color:#333;">
            <li>Open your parent dashboard</li>
            <li>Locate <strong>{form}</strong> under <strong>{child}</strong></li>
            <li>Fill in the requested information and submit</li>
          </ol>
          <p style="margin-top:18px;color:#666;font-size:14px;">If you have any questions about this form, please reach out to your school's administrator.</p>"#,
        first_name = html_escape(&payload.parent_first_name),
        child = html_escape(&payload.child_name),
        form = html_escape(&payload.form_name),
        details = details,
    );

    let cta = cta_button("Open Parent Dashboard", &payload.dashboard_url, accent);

    render_shell(accent, &headline, &preheader, &body, &cta)
}

// ----- Template: Bulk Import Welcome -----

pub fn bulk_import_welcome_html(
    first_name: &str,
    last_name: &str,
    email: &str,
    school_name: &str,
    dashboard_url: &str,
) -> String {
    let accent = "#2ecc71";
    let headline = format!(
        "Welcome to {} — Your Account Is Ready",
        html_escape(school_name)
    );
    let preheader = format!(
        "Your Goddard School parent account at {} has been created. Log in with your email.",
        school_name
    );

    let email_card = details_card(&[("Email", email.to_string())]);

    let body = format!(
        r#"<p>Dear {first_name} {last_name},</p>
          <p>Welcome! Your parent account at <strong>{school}</strong> has been created. You can log in using your email address below.</p>
          {email_card}
          <p style="margin-top:18px;"><strong>How to sign in</strong></p>
          <ol style="margin:0;padding-left:20px;color:#333;">
            <li>Click the button below to go to the login page</li>
            <li>Use "Forgot Password" to set your password, or sign in with Google</li>
          </ol>
          <p style="margin-top:18px;color:#666;font-size:14px;">If you have any questions, please reach out to your school's administrator.</p>"#,
        first_name = html_escape(first_name),
        last_name = html_escape(last_name),
        school = html_escape(school_name),
        email_card = email_card,
    );

    let cta = cta_button("Log In to Parent Dashboard", dashboard_url, accent);

    render_shell(accent, &headline, &preheader, &body, &cta)
}

// ----- Template 5: Child Archived -----

pub fn child_archived_html(payload: &ChildArchivedNotification) -> String {
    let accent = "#7f8c8d"; // muted slate
    let headline = format!(
        "{}'s record has been archived",
        html_escape(&payload.child_name)
    );
    let preheader = format!(
        "{} has been archived at {}. Their enrollment is no longer active.",
        payload.child_name, payload.school_name
    );

    let details = details_card(&[
        ("Child", payload.child_name.clone()),
        ("School", payload.school_name.clone()),
        ("Status", "Archived".to_string()),
        ("Effective", fmt_datetime(payload.archived_on)),
    ]);

    let body = format!(
        r#"<p>Dear {first_name},</p>
          <p>We're writing to let you know that <strong>{child}</strong>'s record at <strong>{school}</strong> has been archived by your school administrator.</p>
          {details}
          <p style="margin:18px 0 6px 0;"><strong>What this means</strong></p>
          <ul style="margin:0;padding-left:20px;color:#333;">
            <li><strong>{child}</strong>'s enrollment is no longer active</li>
            <li>Forms assigned to <strong>{child}</strong> are no longer required</li>
            <li>Your parent account remains active for any other children enrolled</li>
          </ul>
          <p style="margin-top:18px;">If this was unexpected, or if you have questions about re-enrollment or record retention, please reach out to your school administrator.</p>
          <p style="margin-top:14px;color:#555;">Thank you for being part of the Goddard School community.</p>"#,
        first_name = html_escape(&payload.parent_first_name),
        child = html_escape(&payload.child_name),
        school = html_escape(&payload.school_name),
        details = details,
    );

    render_shell(accent, &headline, &preheader, &body, "")
}

// =====================================================
// Employee lifecycle notification templates
// =====================================================

pub fn offer_letter_invite_html(
    first_name: &str,
    last_name: &str,
    school_name: &str,
    role: &str,
    offer_letter_id: &str,
    app_base_url: &str,
    account_setup_url: &str,
) -> String {
    let accent = "#1a5276";
    let headline = format!("Your Offer Letter from {}", html_escape(school_name));
    let preheader = format!(
        "Your offer letter from {} is ready to view. Please review it using the link below.",
        school_name
    );

    let body = format!(
        r#"<p>Dear {first_name} {last_name},</p>
          <p>This is your offer letter from <strong>{school}</strong> for the role of <strong>Goddard {role}</strong>.
          Please use the link below to view it.</p>
          <div style="background:#eaf4fb;padding:16px 20px;border-radius:6px;margin:20px 0;border-left:4px solid #1a5276;">
            <p style="margin:0;font-size:14px;color:#1a5276;"><strong>Important:</strong>
            Please review and complete your offer letter at your earliest convenience.</p>
          </div>
          <p style="color:#555;font-size:14px;">If you believe you received this in error, please contact
          <strong>{school}</strong> directly.</p>"#,
        first_name = html_escape(first_name),
        last_name = html_escape(last_name),
        role = role,
        school = html_escape(school_name),
    );

    let view_url = format!("{}/offer-letter/view/{}", app_base_url, offer_letter_id);
    let view_cta = cta_button("View Your Offer Letter", &view_url, accent);
    let account_cta = cta_button("Set Up Your Account", account_setup_url, accent);
    let combined_cta = format!(
        r#"{view_cta}
    <p style="text-align:center;color:#555;font-size:14px;margin:20px 0 0 0;">
      Once you have reviewed your offer letter and everything looks good,<br>
      please set up your account password below.
    </p>
    {account_cta}"#
    );
    render_shell(accent, &headline, &preheader, &body, &combined_cta)
}

pub fn offer_letter_resend_html(
    first_name: &str,
    last_name: &str,
    school_name: &str,
    offer_letter_id: &str,
    app_base_url: &str,
) -> String {
    let accent = "#1a5276";
    let headline = format!("Updated Offer Letter from {}", html_escape(school_name));
    let preheader = format!(
        "An updated offer letter from {} is ready for your review.",
        school_name
    );

    let body = format!(
        r#"<p>Dear {first_name} {last_name},</p>
          <p>An updated offer letter has been prepared for you at <strong>{school}</strong>.
          Please use the link below to review the new offer letter at your earliest convenience.</p>
          <div style="background:#eaf4fb;padding:16px 20px;border-radius:6px;margin:20px 0;border-left:4px solid #1a5276;">
            <p style="margin:0;font-size:14px;color:#1a5276;"><strong>Important:</strong>
            The previous version of your offer letter has been replaced. Please review and complete the new version to proceed.</p>
          </div>
          <p style="color:#555;font-size:14px;">If you believe you received this in error, please contact
          <strong>{school}</strong> directly.</p>"#,
        first_name = html_escape(first_name),
        last_name = html_escape(last_name),
        school = html_escape(school_name),
    );

    let view_url = format!("{}/offer-letter/view/{}", app_base_url, offer_letter_id);
    let cta = cta_button("View Updated Offer Letter", &view_url, accent);
    render_shell(accent, &headline, &preheader, &body, &cta)
}

pub fn vendor_invite_html(
    first_name: &str,
    last_name: &str,
    login_url: &str,
    school_name: &str,
) -> String {
    let accent = "#1a5276";
    let headline = format!("Welcome to {} — Vendor Access", html_escape(school_name));
    let preheader = format!(
        "You've been added as a vendor at {}. Log in to access your vendor portal.",
        school_name
    );

    let body = format!(
        r#"<p>Dear {first_name} {last_name},</p>
          <p>You have been added as a vendor at <strong>{school}</strong>. You can now access your vendor portal by logging in with your email address.</p>
          <p style="color:#555;font-size:14px;">Click the button below to set your password, or sign in with Google using this email address.</p>"#,
        first_name = html_escape(first_name),
        last_name = html_escape(last_name),
        school = html_escape(school_name),
    );

    let cta = cta_button("Set Your Password", login_url, accent);
    render_shell(accent, &headline, &preheader, &body, &cta)
}

pub fn employee_invite_html(
    first_name: &str,
    last_name: &str,
    login_url: &str,
    school_name: &str,
) -> String {
    let accent = "#2980b9";
    let headline = format!("Welcome to {} — Employee Access", html_escape(school_name));
    let preheader = format!(
        "You've been added as an employee at {}. Log in to access your dashboard.",
        school_name
    );

    let body = format!(
        r#"<p>Dear {first_name} {last_name},</p>
          <p>You have been added as an employee at <strong>{school}</strong>. You can now access your employee dashboard by logging in with your email address.</p>
          <p style="color:#555;font-size:14px;">Click the button below to set your password, or sign in with Google using this email address.</p>"#,
        first_name = html_escape(first_name),
        last_name = html_escape(last_name),
        school = html_escape(school_name),
    );

    let cta = cta_button("Set Your Password", login_url, accent);
    render_shell(accent, &headline, &preheader, &body, &cta)
}

pub fn employee_form_assigned_html(
    employee_name: &str,
    form_name: &str,
    due_date: &str,
    dashboard_url: &str,
) -> String {
    let accent = "#27ae60";
    let headline = format!("New form assigned: {}", html_escape(form_name));
    let preheader = format!(
        "A new form has been assigned to you. Please complete {} by {}.",
        form_name, due_date
    );

    let due = if due_date.is_empty() {
        "at your earliest convenience".to_string()
    } else {
        html_escape(due_date)
    };

    let details = details_card(&[("Form", form_name.to_string()), ("Due Date", due.clone())]);

    let body = format!(
        r#"<p>Dear {name},</p>
          <p>A new form has been assigned to you that requires your attention.</p>
          {details}
          <p>Please complete this form by <strong>{due}</strong>.</p>"#,
        name = html_escape(employee_name),
        details = details,
        due = due,
    );

    let cta = cta_button("Open Employee Dashboard", dashboard_url, accent);
    render_shell(accent, &headline, &preheader, &body, &cta)
}

pub fn employee_form_approved_html(employee_name: &str, form_name: &str, notes: &str) -> String {
    let accent = "#27ae60";
    let headline = format!("{} has been approved", html_escape(form_name));
    let preheader = format!("Your submission for {} has been approved.", form_name);

    let notes_line = if !notes.is_empty() {
        format!("<p><strong>Notes:</strong> {}</p>", html_escape(notes))
    } else {
        String::new()
    };

    let body = format!(
        r#"<p>Dear {name},</p>
          <p>Your submission for <strong>{form}</strong> has been reviewed and <strong>approved</strong>.</p>
          {notes}
          <p>Thank you for completing this form promptly.</p>"#,
        name = html_escape(employee_name),
        form = html_escape(form_name),
        notes = notes_line,
    );

    render_shell(accent, &headline, &preheader, &body, "")
}

pub fn employee_form_rejected_html(employee_name: &str, form_name: &str, notes: &str) -> String {
    let accent = "#e74c3c";
    let headline = format!("Action needed: {} requires updates", html_escape(form_name));
    let preheader = format!(
        "Your submission for {} has been returned for revision.",
        form_name
    );

    let notes_line = if !notes.is_empty() {
        format!(
            "<p><strong>Reviewer notes:</strong> {}</p>",
            html_escape(notes)
        )
    } else {
        String::new()
    };

    let body = format!(
        r#"<p>Dear {name},</p>
          <p>Your submission for <strong>{form}</strong> has been reviewed and <strong>returned for revision</strong>. Please update and resubmit at your earliest convenience.</p>
          {notes}
          <p>Please log into your employee dashboard to review the details and resubmit.</p>"#,
        name = html_escape(employee_name),
        form = html_escape(form_name),
        notes = notes_line,
    );

    render_shell(accent, &headline, &preheader, &body, "")
}

pub fn employee_form_reminder_html(
    employee_name: &str,
    form_name: &str,
    due_date: &str,
    dashboard_url: &str,
) -> String {
    let accent = "#e67e22";
    let headline = format!("Reminder: {} is due soon", html_escape(form_name));
    let preheader = format!(
        "Friendly reminder: please complete {} by {}.",
        form_name, due_date
    );

    let due = if due_date.is_empty() {
        "soon".to_string()
    } else {
        html_escape(due_date)
    };

    let body = format!(
        r#"<p>Dear {name},</p>
          <p>This is a friendly reminder that <strong>{form}</strong> is due <strong>{due}</strong> and has not yet been completed.</p>
          <p>Please log in to your employee dashboard to complete this form.</p>"#,
        name = html_escape(employee_name),
        form = html_escape(form_name),
        due = due,
    );

    let cta = cta_button("Complete Form Now", dashboard_url, accent);
    render_shell(accent, &headline, &preheader, &body, &cta)
}

// =====================================================
// Help Center message template
// =====================================================

pub fn help_center_message_html(
    sender_name: &str,
    sender_email: &str,
    sender_role: &str,
    subject: &str,
    message: &str,
    school_name: &str,
) -> String {
    let accent = "#0F2D52";
    let headline = format!("Help Request: {}", html_escape(subject));
    let preheader = format!(
        "New help request from {} at {}.",
        sender_name, school_name
    );

    let details = details_card(&[
        ("From", sender_name.to_string()),
        ("Email", sender_email.to_string()),
        ("Role", sender_role.to_string()),
        ("School", school_name.to_string()),
        ("Subject", subject.to_string()),
    ]);

    let body = format!(
        r#"<p>Dear Administrator,</p>
          <p>A user has submitted a help request via the <strong>{school}</strong> portal.</p>
          {details}
          <p style="margin:18px 0 6px 0;"><strong>Message:</strong></p>
          <div style="background:#f9f9f9;border-left:4px solid {accent};padding:12px 16px;border-radius:4px;color:#444;white-space:pre-wrap;font-size:14px;">{msg}</div>
          <p style="margin-top:18px;color:#555;">To respond, reply directly to <a href="mailto:{email}" style="color:{accent};">{email}</a>.</p>"#,
        school = html_escape(school_name),
        details = details,
        accent = accent,
        msg = html_escape(message),
        email = html_escape(sender_email),
    );

    render_shell(accent, &headline, &preheader, &body, "")
}

// ── Conference Emails ─────────────────────────────────────────────────────────

pub fn conference_created_html(
    parent_name: &str,
    title: &str,
    date: &str,
    description: &str,
    school_name: &str,
    child_names: &[String],
    image_url: Option<&str>,
    book_url: &str,
) -> String {
    let accent = "#1e4b83";
    let headline = format!("New Conference Scheduled: {}", html_escape(title));
    let preheader = format!("A parent-teacher conference has been scheduled at {}.", html_escape(school_name));

    let image_block = if let Some(url) = image_url {
        format!(
            r#"<img src="{url}" alt="Conference" style="width:100%;max-height:200px;object-fit:cover;border-radius:6px;margin-bottom:20px;" />"#,
            url = url
        )
    } else {
        String::new()
    };

    let children_block = if !child_names.is_empty() {
        let items: String = child_names.iter()
            .map(|n| format!(r#"<li style="margin:4px 0;color:#333;">{}</li>"#, html_escape(n)))
            .collect();
        format!(
            r#"<p style="margin:0 0 8px 0;color:#444;font-weight:600;">Your child(ren) enrolled in this conference:</p>
               <ul style="margin:0 0 20px 0;padding-left:20px;">{items}</ul>"#,
            items = items
        )
    } else {
        String::new()
    };

    let body = format!(
        r#"{image_block}
          <p style="margin:0 0 16px 0;">Hi <strong>{parent}</strong>,</p>
          <p style="margin:0 0 20px 0;">A new parent-teacher conference has been scheduled at <strong>{school}</strong>.</p>
          <table style="width:100%;border-collapse:collapse;margin:0 0 20px 0;">
            <tr><td style="padding:10px 0;border-bottom:1px solid #e8eaf0;color:#555;width:140px;">Conference</td><td style="padding:10px 0;border-bottom:1px solid #e8eaf0;font-weight:600;color:#1a2332;">{title}</td></tr>
            <tr><td style="padding:10px 0;border-bottom:1px solid #e8eaf0;color:#555;">Date</td><td style="padding:10px 0;border-bottom:1px solid #e8eaf0;font-weight:600;color:#1a2332;">{date}</td></tr>
          </table>
          <p style="margin:0 0 20px 0;color:#444;">{desc}</p>
          {children_block}
          <p style="margin:0 0 20px 0;color:#444;">Please log in to book your preferred time slot. Slots are limited — book early to get your preferred time.</p>
          <p style="text-align:center;margin:28px 0;">
            <a href="{url}" style="display:inline-block;padding:14px 32px;background:{accent};color:#fff;text-decoration:none;border-radius:6px;font-weight:600;font-size:15px;">Book Your Slot</a>
          </p>"#,
        image_block = image_block,
        parent = html_escape(parent_name),
        school = html_escape(school_name),
        title = html_escape(title),
        date = html_escape(date),
        desc = html_escape(description),
        children_block = children_block,
        url = book_url,
        accent = accent,
    );
    render_shell(accent, &headline, &preheader, &body, "")
}

pub fn conference_booking_confirmed_html(
    title: &str,
    date: &str,
    time_slot: &str,
    child_name: &str,
    classroom_name: &str,
    school_name: &str,
    dashboard_url: &str,
) -> String {
    let accent = "#16a34a";
    let headline = format!("Booking Confirmed – {}", html_escape(title));
    let preheader = format!("Your conference slot for {} on {} has been confirmed.", html_escape(child_name), date);
    let body = format!(
        r#"<p style="margin:0 0 16px 0;">Your parent-teacher conference slot has been confirmed at <strong>{school}</strong>.</p>
          <table style="width:100%;border-collapse:collapse;margin:0 0 20px 0;">
            <tr><td style="padding:10px 0;border-bottom:1px solid #e8eaf0;color:#555;width:140px;">Conference</td><td style="padding:10px 0;border-bottom:1px solid #e8eaf0;font-weight:600;color:#1a2332;">{title}</td></tr>
            <tr><td style="padding:10px 0;border-bottom:1px solid #e8eaf0;color:#555;">Child</td><td style="padding:10px 0;border-bottom:1px solid #e8eaf0;font-weight:600;color:#1a2332;">{child}</td></tr>
            <tr><td style="padding:10px 0;border-bottom:1px solid #e8eaf0;color:#555;">Classroom</td><td style="padding:10px 0;border-bottom:1px solid #e8eaf0;font-weight:600;color:#1a2332;">{classroom}</td></tr>
            <tr><td style="padding:10px 0;border-bottom:1px solid #e8eaf0;color:#555;">Date</td><td style="padding:10px 0;border-bottom:1px solid #e8eaf0;font-weight:600;color:#1a2332;">{date}</td></tr>
            <tr><td style="padding:10px 0;color:#555;">Time</td><td style="padding:10px 0;font-weight:600;color:#16a34a;font-size:16px;">{slot}</td></tr>
          </table>
          <p style="margin:0 0 16px 0;color:#444;">Please arrive a few minutes early. You can view or change your booking from your parent portal.</p>
          <p style="text-align:center;margin:28px 0;">
            <a href="{url}" style="display:inline-block;padding:14px 32px;background:{accent};color:#fff;text-decoration:none;border-radius:6px;font-weight:600;font-size:15px;">View My Bookings</a>
          </p>"#,
        school = html_escape(school_name),
        title = html_escape(title),
        child = html_escape(child_name),
        classroom = html_escape(classroom_name),
        date = html_escape(date),
        slot = html_escape(time_slot),
        url = dashboard_url,
        accent = accent,
    );
    render_shell(accent, &headline, &preheader, &body, "")
}

pub fn conference_reminder_html(
    title: &str,
    date: &str,
    deadline: Option<&str>,
    school_name: &str,
    book_url: &str,
) -> String {
    let accent = "#d97706";
    let headline = format!("Reminder: Book Your Conference Slot – {}", html_escape(title));
    let preheader = format!("Don't forget to book your slot for {} at {}.", html_escape(title), html_escape(school_name));
    let deadline_line = deadline.map(|d| format!(
        r#"<p style="margin:0 0 16px 0;color:#b45309;"><strong>Booking deadline: {}</strong></p>"#,
        html_escape(d)
    )).unwrap_or_default();
    let body = format!(
        r#"<p style="margin:0 0 16px 0;">This is a friendly reminder that you haven't booked a slot for the upcoming parent-teacher conference at <strong>{school}</strong>.</p>
          <table style="width:100%;border-collapse:collapse;margin:0 0 20px 0;">
            <tr><td style="padding:10px 0;border-bottom:1px solid #e8eaf0;color:#555;width:140px;">Conference</td><td style="padding:10px 0;border-bottom:1px solid #e8eaf0;font-weight:600;color:#1a2332;">{title}</td></tr>
            <tr><td style="padding:10px 0;color:#555;">Date</td><td style="padding:10px 0;font-weight:600;color:#1a2332;">{date}</td></tr>
          </table>
          {deadline}
          <p style="margin:0 0 20px 0;color:#444;">Slots are filling up — please log in and reserve your time as soon as possible.</p>
          <p style="text-align:center;margin:28px 0;">
            <a href="{url}" style="display:inline-block;padding:14px 32px;background:{accent};color:#fff;text-decoration:none;border-radius:6px;font-weight:600;font-size:15px;">Book My Slot Now</a>
          </p>"#,
        school = html_escape(school_name),
        title = html_escape(title),
        date = html_escape(date),
        deadline = deadline_line,
        url = book_url,
        accent = accent,
    );
    render_shell(accent, &headline, &preheader, &body, "")
}

pub fn document_expiry_reminder_html(
    recipient_name: &str,
    documents_html: &str,
    login_url: &str,
) -> String {
    let accent = "#b45309";
    let headline = "Document expiry — action required";
    let preheader = "One or more of your documents will expire soon. Please upload an updated copy.";
    let cta = cta_button("Upload Updated Document", login_url, accent);
    let body = format!(
        r#"<p>Dear <strong>{recipient_name}</strong>,</p>
          <p>The following document(s) are expiring soon or have already expired. Please upload a renewed copy at your earliest convenience.</p>
          {documents_html}
          <p style="margin-top:20px;">Log in to upload updated documents before the expiry date to avoid any disruption.</p>
          {cta}
          <p style="margin-top:16px;color:#666;font-size:14px;">If you have questions, please contact your school management team.</p>"#,
    );
    render_shell(accent, headline, preheader, &body, "")
}

// ----- Task Management Email Templates -----

pub fn task_assigned_html(
    assignee_name: &str,
    assigner_name: &str,
    task_number: i32,
    task_title: &str,
    project_name: &str,
    priority: &str,
    due_date: Option<&str>,
    task_url: &str,
) -> String {
    let accent = "#4f46e5";
    let headline = format!("[TSK-{:03}] {} — assigned to you", task_number, html_escape(task_title));
    let preheader = format!(
        "{} assigned you a task in {}.",
        html_escape(assigner_name),
        html_escape(project_name)
    );
    let due_text = due_date.unwrap_or("No due date");
    let priority_color = match priority {
        "critical" => "#dc2626",
        "high"     => "#ea580c",
        "medium"   => "#d97706",
        "low"      => "#16a34a",
        _          => "#6b7280",
    };
    let details = format!(
        r#"<table style="width:100%;border-collapse:collapse;margin:20px 0;border:1px solid #e5e7eb;border-radius:8px;overflow:hidden;">
          <tr style="background:#f9fafb;">
            <td style="padding:12px 16px;border-bottom:1px solid #e5e7eb;color:#6b7280;font-size:13px;width:120px;">Task</td>
            <td style="padding:12px 16px;border-bottom:1px solid #e5e7eb;font-weight:600;color:#111827;">TSK-{number:03} — {title}</td>
          </tr>
          <tr><td style="padding:12px 16px;border-bottom:1px solid #e5e7eb;color:#6b7280;font-size:13px;">Project</td><td style="padding:12px 16px;border-bottom:1px solid #e5e7eb;color:#111827;">{project}</td></tr>
          <tr><td style="padding:12px 16px;border-bottom:1px solid #e5e7eb;color:#6b7280;font-size:13px;">Priority</td><td style="padding:12px 16px;border-bottom:1px solid #e5e7eb;"><span style="display:inline-block;padding:2px 10px;background:{pcolor}1a;color:{pcolor};border-radius:12px;font-size:12px;font-weight:600;text-transform:capitalize;">{priority}</span></td></tr>
          <tr><td style="padding:12px 16px;color:#6b7280;font-size:13px;">Due Date</td><td style="padding:12px 16px;color:#111827;">{due}</td></tr>
        </table>"#,
        number = task_number,
        title = html_escape(task_title),
        project = html_escape(project_name),
        pcolor = priority_color,
        priority = html_escape(priority),
        due = html_escape(due_text),
    );
    let body = format!(
        r#"<p>Hi <strong>{assignee}</strong>,</p>
          <p><strong>{assigner}</strong> assigned you a task.</p>
          {details}
          <p style="margin-top:20px;color:#6b7280;font-size:14px;">Log in to view full task details, add comments, or update the status.</p>"#,
        assignee = html_escape(assignee_name),
        assigner = html_escape(assigner_name),
        details = details,
    );
    let cta = cta_button("View Task", task_url, accent);
    render_shell(accent, &headline, &preheader, &body, &cta)
}

pub fn task_created_html(
    creator_name: &str,
    task_number: i32,
    task_title: &str,
    project_name: &str,
    priority: &str,
    due_date: Option<&str>,
    task_url: &str,
) -> String {
    let accent = "#059669";
    let headline = format!("[TSK-{:03}] {} — task created", task_number, html_escape(task_title));
    let preheader = format!("Your task in {} has been created.", html_escape(project_name));
    let due_text = due_date.unwrap_or("No due date");
    let priority_color = match priority {
        "critical" => "#dc2626",
        "high"     => "#ea580c",
        "medium"   => "#d97706",
        "low"      => "#16a34a",
        _          => "#6b7280",
    };
    let details = format!(
        r#"<table style="width:100%;border-collapse:collapse;margin:20px 0;border:1px solid #e5e7eb;border-radius:8px;overflow:hidden;">
          <tr style="background:#f9fafb;">
            <td style="padding:12px 16px;border-bottom:1px solid #e5e7eb;color:#6b7280;font-size:13px;width:120px;">Task</td>
            <td style="padding:12px 16px;border-bottom:1px solid #e5e7eb;font-weight:600;color:#111827;">TSK-{number:03} — {title}</td>
          </tr>
          <tr><td style="padding:12px 16px;border-bottom:1px solid #e5e7eb;color:#6b7280;font-size:13px;">Project</td><td style="padding:12px 16px;border-bottom:1px solid #e5e7eb;color:#111827;">{project}</td></tr>
          <tr><td style="padding:12px 16px;border-bottom:1px solid #e5e7eb;color:#6b7280;font-size:13px;">Priority</td><td style="padding:12px 16px;border-bottom:1px solid #e5e7eb;"><span style="display:inline-block;padding:2px 10px;background:{pcolor}1a;color:{pcolor};border-radius:12px;font-size:12px;font-weight:600;text-transform:capitalize;">{priority}</span></td></tr>
          <tr><td style="padding:12px 16px;color:#6b7280;font-size:13px;">Due Date</td><td style="padding:12px 16px;color:#111827;">{due}</td></tr>
        </table>"#,
        number = task_number,
        title = html_escape(task_title),
        project = html_escape(project_name),
        pcolor = priority_color,
        priority = html_escape(priority),
        due = html_escape(due_text),
    );
    let body = format!(
        r#"<p>Hi <strong>{creator}</strong>,</p>
          <p>Your task has been created successfully.</p>
          {details}
          <p style="margin-top:20px;color:#6b7280;font-size:14px;">Log in to view full task details, add comments, or update the status.</p>"#,
        creator = html_escape(creator_name),
        details = details,
    );
    let cta = cta_button("View Task", task_url, accent);
    render_shell(accent, &headline, &preheader, &body, &cta)
}

pub fn task_comment_html(
    owner_name: &str,
    commenter_name: &str,
    task_number: i32,
    task_title: &str,
    project_name: &str,
    comment: &str,
    task_url: &str,
) -> String {
    let accent = "#4f46e5";
    let headline = format!("[TSK-{:03}] New comment on {}", task_number, html_escape(task_title));
    let preheader = format!("{} commented on your task.", html_escape(commenter_name));
    let comment_preview = if comment.len() > 300 {
        format!("{}…", html_escape(&comment[..300]))
    } else {
        html_escape(comment)
    };
    let details = format!(
        r#"<table style="width:100%;border-collapse:collapse;margin:20px 0;border:1px solid #e5e7eb;border-radius:8px;overflow:hidden;">
          <tr style="background:#f9fafb;">
            <td style="padding:12px 16px;border-bottom:1px solid #e5e7eb;color:#6b7280;font-size:13px;width:120px;">Task</td>
            <td style="padding:12px 16px;border-bottom:1px solid #e5e7eb;font-weight:600;color:#111827;">TSK-{number:03} — {title}</td>
          </tr>
          <tr><td style="padding:12px 16px;border-bottom:1px solid #e5e7eb;color:#6b7280;font-size:13px;">Project</td><td style="padding:12px 16px;border-bottom:1px solid #e5e7eb;color:#111827;">{project}</td></tr>
          <tr><td style="padding:12px 16px;color:#6b7280;font-size:13px;vertical-align:top;">Comment</td>
              <td style="padding:12px 16px;color:#374151;font-style:italic;">&ldquo;{comment}&rdquo;</td></tr>
        </table>"#,
        number = task_number,
        title = html_escape(task_title),
        project = html_escape(project_name),
        comment = comment_preview,
    );
    let body = format!(
        r#"<p>Hi <strong>{owner}</strong>,</p>
          <p><strong>{commenter}</strong> added a comment on your task.</p>
          {details}
          <p style="margin-top:20px;color:#6b7280;font-size:14px;">Log in to reply or view the full conversation.</p>"#,
        owner = html_escape(owner_name),
        commenter = html_escape(commenter_name),
        details = details,
    );
    let cta = cta_button("View Comment", task_url, accent);
    render_shell(accent, &headline, &preheader, &body, &cta)
}

pub fn task_added_to_project_html(
    user_name: &str,
    inviter_name: &str,
    project_name: &str,
    access_level: &str,
    project_url: &str,
) -> String {
    let accent = "#0891b2";
    let headline = format!("You've been added to \"{}\"", html_escape(project_name));
    let preheader = format!(
        "{} added you to the {} project.",
        html_escape(inviter_name),
        html_escape(project_name)
    );
    let level_label = match access_level {
        "admin"  => "Admin — can manage tasks and members",
        "viewer" => "Viewer — read-only access",
        _        => "Member — can create and edit tasks",
    };
    let body = format!(
        r#"<p>Hi <strong>{user}</strong>,</p>
          <p><strong>{inviter}</strong> added you to the <strong>{project}</strong> task project.</p>
          <table style="width:100%;border-collapse:collapse;margin:20px 0;border:1px solid #e5e7eb;border-radius:8px;overflow:hidden;">
            <tr style="background:#f9fafb;">
              <td style="padding:12px 16px;border-bottom:1px solid #e5e7eb;color:#6b7280;font-size:13px;width:120px;">Project</td>
              <td style="padding:12px 16px;border-bottom:1px solid #e5e7eb;font-weight:600;color:#111827;">{project}</td>
            </tr>
            <tr>
              <td style="padding:12px 16px;color:#6b7280;font-size:13px;">Your Role</td>
              <td style="padding:12px 16px;color:#111827;">{level}</td>
            </tr>
          </table>
          <p style="margin-top:20px;color:#6b7280;font-size:14px;">Click below to open the project board.</p>"#,
        user = html_escape(user_name),
        inviter = html_escape(inviter_name),
        project = html_escape(project_name),
        level = level_label,
    );
    let cta = cta_button("Open Project Board", project_url, accent);
    render_shell(accent, &headline, &preheader, &body, &cta)
}

pub fn task_overdue_html(
    assignee_name: &str,
    task_number: i32,
    task_title: &str,
    project_name: &str,
    due_date_str: &str,
    task_url: &str,
) -> String {
    let accent = "#dc2626";
    let headline = format!("[TSK-{:03}] {} — overdue", task_number, html_escape(task_title));
    let preheader = format!(
        "Task TSK-{:03} was due on {} and has not been completed.",
        task_number, due_date_str
    );
    let body = format!(
        r#"<p>Hi <strong>{assignee}</strong>,</p>
          <p>The following task was due on <strong>{due}</strong> and has not been marked as done.</p>
          <table style="width:100%;border-collapse:collapse;margin:20px 0;border:1px solid #fecaca;border-radius:8px;overflow:hidden;">
            <tr style="background:#fef2f2;">
              <td style="padding:12px 16px;border-bottom:1px solid #fecaca;color:#6b7280;font-size:13px;width:120px;">Task</td>
              <td style="padding:12px 16px;border-bottom:1px solid #fecaca;font-weight:600;color:#111827;">TSK-{number:03} — {title}</td>
            </tr>
            <tr style="background:#fef2f2;">
              <td style="padding:12px 16px;border-bottom:1px solid #fecaca;color:#6b7280;font-size:13px;">Project</td>
              <td style="padding:12px 16px;border-bottom:1px solid #fecaca;color:#111827;">{project}</td>
            </tr>
            <tr style="background:#fef2f2;">
              <td style="padding:12px 16px;color:#6b7280;font-size:13px;">Was Due</td>
              <td style="padding:12px 16px;color:#dc2626;font-weight:600;">{due}</td>
            </tr>
          </table>
          <p style="margin-top:20px;color:#6b7280;font-size:14px;">Please update the status or reschedule the due date as soon as possible.</p>"#,
        assignee = html_escape(assignee_name),
        due = html_escape(due_date_str),
        number = task_number,
        title = html_escape(task_title),
        project = html_escape(project_name),
    );
    let cta = cta_button("View Task", task_url, accent);
    render_shell(accent, &headline, &preheader, &body, &cta)
}
