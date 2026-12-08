-- Migration 058: Verification — pre-existing documents are safely null for expiry fields
--
-- No schema changes. This script documents and verifies that all pre-existing
-- document_request_assignments have NULL expiry fields (correct behavior).
-- NULL document_expires_on = "no expiry tracking" — these documents will never
-- appear in the expiry dashboard, never show expiry badges, and never receive
-- expiry reminders.
--
-- Run the SELECT below to verify counts before and after going live.

-- Verification query (read-only — does not change any data):
SELECT
  COUNT(*) FILTER (WHERE document_expires_on IS NULL)     AS no_expiry_set,
  COUNT(*) FILTER (WHERE document_expires_on IS NOT NULL) AS expiry_tracked,
  COUNT(*)                                                 AS total
FROM document_request_assignments;

-- Expected result after running migration 057 on a live system:
--   no_expiry_set  = all existing rows (100% of current assignments)
--   expiry_tracked = 0 (no rows have expiry yet — correct)
--   total          = all rows
--
-- Expiry will only appear on future assignments where:
--   1. The document request has validity_period_months set, AND
--   2. The user enters an issue date in the upload modal, OR
--   3. An admin explicitly sets it via PATCH /document-assignments/:id/expiry
--
-- Pre-existing approved documents are NOT affected — they remain visible and
-- usable with no expiry tracking applied.
