-- Migration 057: Document expiry / validity tracking
--
-- Adds validity period to document request templates and per-assignment expiry fields.
-- All columns are nullable — only document types with a validity period use them.
-- Expiry status is always computed at query time using school_local_now(); never stored.

-- Template level: how long this document type remains valid
ALTER TABLE document_requests
  ADD COLUMN IF NOT EXISTS validity_period_months INTEGER,
  ADD COLUMN IF NOT EXISTS expiry_reminder_days   INTEGER DEFAULT 14;

-- Per-assignment: set at upload time (or by admin after approval)
ALTER TABLE document_request_assignments
  ADD COLUMN IF NOT EXISTS document_issued_on      DATE,
  ADD COLUMN IF NOT EXISTS document_expires_on     DATE,
  ADD COLUMN IF NOT EXISTS expiry_reminder_sent_at TIMESTAMP;

-- Index for the Expiry dashboard query (approved assignments with an expiry date)
CREATE INDEX IF NOT EXISTS idx_dra_expiry
  ON document_request_assignments (school_id, document_expires_on)
  WHERE document_expires_on IS NOT NULL AND status = 'approved';

COMMENT ON COLUMN document_requests.validity_period_months
  IS 'How many months this document type remains valid. NULL = no expiry tracking.';
COMMENT ON COLUMN document_requests.expiry_reminder_days
  IS 'Days before expiry_date to include in the Expiry dashboard reminder window.';
COMMENT ON COLUMN document_request_assignments.document_issued_on
  IS 'Date the user received/obtained the actual document. Entered at upload time.';
COMMENT ON COLUMN document_request_assignments.document_expires_on
  IS 'Calculated (issued_on + validity_period_months) or manually overridden.';
COMMENT ON COLUMN document_request_assignments.expiry_reminder_sent_at
  IS 'Last time an expiry reminder email was sent for this assignment.';
