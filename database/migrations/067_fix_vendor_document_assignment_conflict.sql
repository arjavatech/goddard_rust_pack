-- Migration 067: Fix vendor document assignment ON CONFLICT
-- The partial unique index on (document_request_id, vendor_id) must exist
-- for the ON CONFLICT ... WHERE vendor_id IS NOT NULL clause in the DAO to work.
-- This is idempotent; migration 061 may have already created it.
CREATE UNIQUE INDEX IF NOT EXISTS unique_document_request_vendor
    ON document_request_assignments(document_request_id, vendor_id)
    WHERE vendor_id IS NOT NULL;
