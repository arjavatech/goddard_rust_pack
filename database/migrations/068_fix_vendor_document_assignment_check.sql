-- Allow vendor-only rows in document_request_assignments.
-- Migration 037 defined the check constraint without a vendor_id branch;
-- migration 061 added vendor_id but forgot to update the constraint.
-- Without this, assigning a document to a vendor fails with a CHECK constraint violation.

ALTER TABLE document_request_assignments
  DROP CONSTRAINT IF EXISTS document_request_assignments_check;

ALTER TABLE document_request_assignments
  ADD CONSTRAINT document_request_assignments_check CHECK (
    (child_id IS NOT NULL AND enrollment_id IS NOT NULL AND employee_id IS NULL AND admin_user_id IS NULL AND vendor_id IS NULL) OR
    (employee_id IS NOT NULL AND child_id IS NULL AND enrollment_id IS NULL AND admin_user_id IS NULL AND vendor_id IS NULL) OR
    (admin_user_id IS NOT NULL AND employee_id IS NULL AND child_id IS NULL AND enrollment_id IS NULL AND vendor_id IS NULL) OR
    (vendor_id IS NOT NULL AND child_id IS NULL AND enrollment_id IS NULL AND employee_id IS NULL AND admin_user_id IS NULL)
  );
