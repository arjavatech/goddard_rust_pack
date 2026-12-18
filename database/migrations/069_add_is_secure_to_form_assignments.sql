-- Migration 069: Add per-assignment is_secure flag
-- Secure is controlled per-assignment (per user), not at the template level.

ALTER TABLE student_form_assignments
  ADD COLUMN IF NOT EXISTS is_secure BOOLEAN NOT NULL DEFAULT false;

ALTER TABLE employee_form_assignments
  ADD COLUMN IF NOT EXISTS is_secure BOOLEAN NOT NULL DEFAULT false;

ALTER TABLE document_request_assignments
  ADD COLUMN IF NOT EXISTS is_secure BOOLEAN NOT NULL DEFAULT false;
