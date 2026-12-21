-- Track who marked a form/document assignment as secure and when.
-- secured_by is cleared (set to NULL) when is_secure is toggled back to false.

ALTER TABLE student_form_assignments
  ADD COLUMN IF NOT EXISTS secured_by UUID REFERENCES users(id),
  ADD COLUMN IF NOT EXISTS secured_at TIMESTAMPTZ;

ALTER TABLE employee_form_assignments
  ADD COLUMN IF NOT EXISTS secured_by UUID REFERENCES users(id),
  ADD COLUMN IF NOT EXISTS secured_at TIMESTAMPTZ;

ALTER TABLE document_request_assignments
  ADD COLUMN IF NOT EXISTS secured_by UUID REFERENCES users(id),
  ADD COLUMN IF NOT EXISTS secured_at TIMESTAMPTZ;
