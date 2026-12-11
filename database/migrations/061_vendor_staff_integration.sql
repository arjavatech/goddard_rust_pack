-- Migration 061: Vendor Staff Integration
-- Allow employee form templates and document requests to be assigned to vendors,
-- making them first-class staff members alongside employees and admins.

-- ── employee_form_assignments ─────────────────────────────────────────────────
ALTER TABLE employee_form_assignments ALTER COLUMN employee_id DROP NOT NULL;
ALTER TABLE employee_form_assignments ADD COLUMN IF NOT EXISTS vendor_id UUID REFERENCES vendors(id);

CREATE UNIQUE INDEX IF NOT EXISTS unique_vendor_employee_form_assignment
    ON employee_form_assignments(vendor_id, employee_form_template_id)
    WHERE vendor_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_efa_vendor_id ON employee_form_assignments(vendor_id);

-- ── document_request_assignments ──────────────────────────────────────────────
ALTER TABLE document_request_assignments ADD COLUMN IF NOT EXISTS vendor_id UUID REFERENCES vendors(id);

CREATE UNIQUE INDEX IF NOT EXISTS unique_document_request_vendor
    ON document_request_assignments(document_request_id, vendor_id)
    WHERE vendor_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_document_assignments_vendor ON document_request_assignments(vendor_id);
