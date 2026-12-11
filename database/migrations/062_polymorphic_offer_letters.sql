-- Migration 062: Polymorphic Offer Letters + Form Table Consolidation
-- Remove role-specific tables; use shared tables with entity_type discriminator.
-- Forms and documents were already consolidated in 061; this finishes offer letters.

-- ── 1. Make offer_letters polymorphic ─────────────────────────────────────────

ALTER TABLE offer_letters ALTER COLUMN employee_id DROP NOT NULL;
ALTER TABLE offer_letters DROP CONSTRAINT IF EXISTS unique_offer_per_employee;

ALTER TABLE offer_letters ADD COLUMN IF NOT EXISTS vendor_id UUID REFERENCES vendors(id);
ALTER TABLE offer_letters ADD COLUMN IF NOT EXISTS entity_type VARCHAR NOT NULL DEFAULT 'employee';

-- Partial unique index: one active offer per employee
CREATE UNIQUE INDEX IF NOT EXISTS idx_offer_letters_unique_employee
    ON offer_letters(employee_id)
    WHERE employee_id IS NOT NULL AND is_current = true;

-- Partial unique index: one active offer per vendor
CREATE UNIQUE INDEX IF NOT EXISTS idx_offer_letters_unique_vendor
    ON offer_letters(vendor_id)
    WHERE vendor_id IS NOT NULL AND is_current = true;

CREATE INDEX IF NOT EXISTS idx_offer_letters_vendor_id ON offer_letters(vendor_id);

-- ── 2. Migrate vendor_offer_letters → offer_letters ───────────────────────────

INSERT INTO offer_letters (
    id, school_id, vendor_id, entity_type,
    first_name, last_name, email, phone, role,
    custom_fields, fillout_form_id, fillout_submission_id,
    fillout_edit_link, fillout_pdf_link, form_data, prefill_url,
    status,
    employee_responded_at,
    employee_rejection_reason,
    employee_submitted_at,
    reviewed_by, admin_reviewed_at, admin_rejection_reason,
    sent_at, is_current, is_manually_uploaded, manually_uploaded_pdf_url,
    created_at, updated_at
)
SELECT
    id, school_id, vendor_id, 'vendor',
    first_name, last_name, email, phone,
    COALESCE(role, 'vendor'),
    custom_fields, fillout_form_id, fillout_submission_id,
    fillout_edit_link, fillout_pdf_link, form_data, prefill_url,
    status,
    vendor_responded_at,
    vendor_rejection_reason,
    vendor_submitted_at,
    reviewed_by, admin_reviewed_at, admin_rejection_reason,
    sent_at, is_current, is_manually_uploaded, manually_uploaded_pdf_url,
    created_at, updated_at
FROM vendor_offer_letters
ON CONFLICT DO NOTHING;

-- ── 3. Add applicable_roles to employee_form_templates ───────────────────────

ALTER TABLE employee_form_templates
    ADD COLUMN IF NOT EXISTS applicable_roles TEXT[] DEFAULT '{employee}';

-- ── 4. Migrate vendor_form_templates → employee_form_templates ────────────────

INSERT INTO employee_form_templates (
    id, school_id, form_name, form_type, fillout_form_id,
    due_date, status, is_required, display_order, is_active,
    created_at, updated_at, applicable_roles
)
SELECT
    id, school_id, form_name, form_type, fillout_form_id,
    due_date, status, is_required, display_order, is_active,
    created_at, updated_at, '{vendor}'
FROM vendor_form_templates
ON CONFLICT DO NOTHING;

-- ── 5. Migrate vendor_form_assignments → employee_form_assignments ────────────
-- vendor_form_template_id FKs are now valid in employee_form_templates (same UUIDs, migrated above)

INSERT INTO employee_form_assignments (
    id, school_id, vendor_id, user_id, employee_form_template_id,
    assignment_source, status, is_required, assigned_by, assigned_at,
    approved_by, approved_on, notes, recent_edit_link, recent_pdf_link,
    is_active, manual_pdf_storage_key, manual_pdf_file_name, manual_pdf_content_type,
    manual_pdf_file_size_bytes, manual_pdf_uploaded_at, manual_pdf_uploaded_by,
    approved_form_name, created_at, updated_at
)
SELECT
    id, school_id, vendor_id, user_id, vendor_form_template_id,
    assignment_source, status, is_required, assigned_by, assigned_at,
    approved_by, approved_on, notes, recent_edit_link, recent_pdf_link,
    is_active, manual_pdf_storage_key, manual_pdf_file_name, manual_pdf_content_type,
    manual_pdf_file_size_bytes, manual_pdf_uploaded_at, manual_pdf_uploaded_by,
    approved_form_name, created_at, updated_at
FROM vendor_form_assignments
ON CONFLICT DO NOTHING;

-- ── 6. Add vendor_id to employee_form_submissions ────────────────────────────

ALTER TABLE employee_form_submissions
    ADD COLUMN IF NOT EXISTS vendor_id UUID REFERENCES vendors(id);

-- ── 7. Migrate vendor_form_submissions → employee_form_submissions ────────────

INSERT INTO employee_form_submissions (
    id, school_id, vendor_id, employee_form_assignment_id, employee_form_template_id,
    fillout_submission_id, form_data, status, revision_number,
    edit_link, pdf_link, submitted_at, is_active, created_at, updated_at
)
SELECT
    id, school_id, vendor_id, vendor_form_assignment_id, vendor_form_template_id,
    fillout_submission_id, form_data, status, revision_number,
    edit_link, pdf_link, submitted_at, is_active, created_at, updated_at
FROM vendor_form_submissions
ON CONFLICT DO NOTHING;

-- ── 8. NOTE: Old vendor tables are retained until backend code is updated ─────
-- Once the following tables are no longer referenced in app code, run:
--   DROP TABLE IF EXISTS vendor_form_submissions;
--   DROP TABLE IF EXISTS vendor_form_assignment_history;
--   DROP TABLE IF EXISTS vendor_form_assignments;
--   DROP TABLE IF EXISTS vendor_form_templates;
--   DROP TABLE IF EXISTS vendor_offer_letters;
