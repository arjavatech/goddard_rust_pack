-- ============================================================
-- Migration 060: Full Vendor Feature
-- Consolidates migrations 060–065
-- ============================================================

-- ── 1. Add Vendor role ────────────────────────────────────────
ALTER TABLE users DROP CONSTRAINT IF EXISTS check_role;
ALTER TABLE users ADD CONSTRAINT check_role
  CHECK (role IN ('Owner', 'SuperAdmin', 'Admin', 'Teacher', 'Parent',
                  'primary-parent', 'secondary-parent', 'Employee', 'Vendor'));

-- ── 2. vendors table ─────────────────────────────────────────
CREATE TABLE vendors (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    school_id UUID NOT NULL REFERENCES schools(id),
    phone VARCHAR,
    address TEXT,
    vendor_type VARCHAR,
    joined_on DATE,
    is_active BOOLEAN,
    offer_status VARCHAR,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE (user_id, school_id)
);
CREATE INDEX idx_vendors_school_id ON vendors(school_id);
CREATE INDEX idx_vendors_user_id ON vendors(user_id);

-- ── 3. vendor_form_templates ──────────────────────────────────
CREATE TABLE vendor_form_templates (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    school_id UUID NOT NULL REFERENCES schools(id),
    form_name VARCHAR NOT NULL,
    form_type VARCHAR,
    fillout_form_id VARCHAR,
    pdf_storage_key VARCHAR,
    pdf_file_name VARCHAR,
    pdf_content_type VARCHAR,
    pdf_file_size_bytes BIGINT,
    pdf_uploaded_at TIMESTAMPTZ,
    due_date DATE,
    status VARCHAR DEFAULT 'active',
    is_required BOOLEAN DEFAULT false,
    display_order INTEGER DEFAULT 0,
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);
CREATE INDEX idx_vendor_form_templates_school_id ON vendor_form_templates(school_id);

-- ── 4. vendor_form_assignments ────────────────────────────────
CREATE TABLE vendor_form_assignments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    school_id UUID NOT NULL REFERENCES schools(id),
    vendor_id UUID REFERENCES vendors(id),
    user_id UUID NOT NULL REFERENCES users(id),
    vendor_form_template_id UUID NOT NULL REFERENCES vendor_form_templates(id),
    assignment_source VARCHAR,
    status VARCHAR DEFAULT 'incomplete',
    is_required BOOLEAN DEFAULT false,
    assigned_by UUID REFERENCES users(id),
    assigned_at TIMESTAMPTZ DEFAULT NOW(),
    approved_by UUID REFERENCES users(id),
    approved_on TIMESTAMPTZ,
    notes TEXT,
    recent_edit_link TEXT,
    recent_pdf_link TEXT,
    is_active BOOLEAN DEFAULT true,
    submission_source VARCHAR,
    manual_pdf_storage_key VARCHAR,
    manual_pdf_file_name VARCHAR,
    manual_pdf_content_type VARCHAR,
    manual_pdf_file_size_bytes BIGINT,
    manual_pdf_uploaded_at TIMESTAMPTZ,
    manual_pdf_uploaded_by VARCHAR,
    approved_form_name VARCHAR,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);
CREATE INDEX idx_vendor_form_assignments_school_id ON vendor_form_assignments(school_id);
CREATE INDEX idx_vendor_form_assignments_vendor_id ON vendor_form_assignments(vendor_id);
CREATE UNIQUE INDEX idx_vendor_form_assignments_unique_vendor_template
    ON vendor_form_assignments(vendor_id, vendor_form_template_id)
    WHERE vendor_id IS NOT NULL AND is_active = true;

-- ── 5. vendor_form_assignment_history ────────────────────────
CREATE TABLE vendor_form_assignment_history (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    assignment_id UUID NOT NULL,
    school_id UUID NOT NULL,
    vendor_id UUID,
    user_id UUID,
    vendor_form_template_id UUID,
    action VARCHAR NOT NULL,
    reason TEXT,
    performed_by UUID REFERENCES users(id),
    performed_at TIMESTAMPTZ DEFAULT NOW(),
    snapshot JSONB
);

-- ── 6. vendor_form_submissions ────────────────────────────────
CREATE TABLE vendor_form_submissions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    school_id UUID NOT NULL REFERENCES schools(id),
    vendor_id UUID REFERENCES vendors(id),
    vendor_form_assignment_id UUID NOT NULL REFERENCES vendor_form_assignments(id),
    vendor_form_template_id UUID NOT NULL REFERENCES vendor_form_templates(id),
    fillout_submission_id VARCHAR NOT NULL UNIQUE,
    form_data JSONB,
    metadata JSONB,
    status VARCHAR,
    revision_number INTEGER DEFAULT 1,
    edit_link TEXT,
    pdf_link TEXT,
    submitted_at TIMESTAMPTZ,
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);
CREATE INDEX idx_vendor_form_submissions_assignment_id ON vendor_form_submissions(vendor_form_assignment_id);
CREATE INDEX idx_vendor_form_submissions_school_id ON vendor_form_submissions(school_id);

-- ── 7. vendor_offer_letters ───────────────────────────────────
CREATE TABLE vendor_offer_letters (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    school_id UUID NOT NULL REFERENCES schools(id),
    vendor_id UUID NOT NULL REFERENCES vendors(id),
    first_name VARCHAR NOT NULL,
    last_name VARCHAR NOT NULL,
    email VARCHAR NOT NULL,
    phone VARCHAR,
    custom_fields JSONB,
    fillout_form_id VARCHAR,
    fillout_submission_id VARCHAR,
    fillout_edit_link TEXT,
    fillout_pdf_link TEXT,
    form_data JSONB,
    prefill_url TEXT,
    status VARCHAR NOT NULL DEFAULT 'draft',
    vendor_responded_at TIMESTAMPTZ,
    vendor_rejection_reason TEXT,
    reviewed_by UUID REFERENCES users(id),
    admin_reviewed_at TIMESTAMPTZ,
    admin_rejection_reason TEXT,
    sent_at TIMESTAMPTZ,
    is_current BOOLEAN NOT NULL DEFAULT true,
    vendor_submitted_at TIMESTAMPTZ,
    is_manually_uploaded BOOLEAN NOT NULL DEFAULT false,
    manually_uploaded_pdf_url TEXT,
    role VARCHAR NOT NULL DEFAULT 'vendor',
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);
CREATE INDEX idx_vendor_offer_letters_vendor_id ON vendor_offer_letters(vendor_id);
CREATE INDEX idx_vendor_offer_letters_school_id ON vendor_offer_letters(school_id);

-- ── 8. schools table additions ────────────────────────────────
ALTER TABLE schools ADD COLUMN IF NOT EXISTS vendor_management_enabled BOOLEAN NOT NULL DEFAULT false;
ALTER TABLE schools ADD COLUMN IF NOT EXISTS vendor_offer_letter_fillout_form_id VARCHAR;
