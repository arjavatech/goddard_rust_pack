-- Migration 055: Create history tables for revoked assignments
-- Stores a full copy of each assignment row when it is hard-deleted via the revoke feature.

CREATE TABLE student_form_assignment_history (
  id                     UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  original_id            UUID NOT NULL,
  school_id              UUID,
  enrollment_id          UUID,
  child_id               UUID,
  form_template_id       UUID,
  assignment_source      VARCHAR(50),
  status                 VARCHAR(50),
  is_required            BOOLEAN,
  assigned_at            TIMESTAMPTZ,
  updated_at             TIMESTAMPTZ,
  submission_source      VARCHAR,
  manual_pdf_storage_key VARCHAR,
  manual_pdf_file_name   VARCHAR,
  form_academic_year     VARCHAR,
  approved_form_name     VARCHAR,
  revoked_by             UUID NOT NULL,
  revoke_reason          TEXT NOT NULL,
  revoked_at             TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE employee_form_assignment_history (
  id                        UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  original_id               UUID NOT NULL,
  school_id                 UUID,
  employee_id               UUID,
  user_id                   UUID,
  employee_form_template_id UUID,
  assignment_source         VARCHAR(50),
  status                    VARCHAR(50),
  is_required               BOOLEAN,
  assigned_by               UUID,
  assigned_at               TIMESTAMPTZ,
  approved_by               UUID,
  approved_on               TIMESTAMPTZ,
  notes                     TEXT,
  recent_edit_link          TEXT,
  recent_pdf_link           TEXT,
  submission_source         VARCHAR,
  manual_pdf_storage_key    VARCHAR,
  manual_pdf_file_name      VARCHAR,
  approved_form_name        VARCHAR,
  created_at                TIMESTAMPTZ,
  updated_at                TIMESTAMPTZ,
  revoked_by                UUID NOT NULL,
  revoke_reason             TEXT NOT NULL,
  revoked_at                TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE document_request_assignment_history (
  id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  original_id         UUID NOT NULL,
  document_request_id UUID,
  school_id           UUID,
  enrollment_id       UUID,
  child_id            UUID,
  employee_id         UUID,
  admin_user_id       UUID,
  status              VARCHAR(16),
  assigned_at         TIMESTAMPTZ,
  submitted_at        TIMESTAMPTZ,
  reviewed_at         TIMESTAMPTZ,
  reviewed_by         UUID,
  rejection_reason    TEXT,
  created_at          TIMESTAMPTZ,
  updated_at          TIMESTAMPTZ,
  revoked_by          UUID NOT NULL,
  revoke_reason       TEXT NOT NULL,
  revoked_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
