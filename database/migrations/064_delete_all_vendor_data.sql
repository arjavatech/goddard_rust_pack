-- Migration 064: Delete all vendor data (clean slate)
-- Removes all vendor records and their associated data from the database.
-- Schema (tables, columns, indexes, FKs) is preserved for future vendor re-setup.
-- Run manually — do not auto-apply.

-- 1. Document submissions tied to vendor document assignments
DELETE FROM document_submissions
WHERE assignment_id IN (
  SELECT id FROM document_request_assignments WHERE vendor_id IS NOT NULL
);

-- 2. Document request assignments for vendors
DELETE FROM document_request_assignments WHERE vendor_id IS NOT NULL;

-- 3. Form submissions for vendors
DELETE FROM employee_form_submissions WHERE vendor_id IS NOT NULL;

-- 4. Form assignments for vendors
DELETE FROM employee_form_assignments WHERE vendor_id IS NOT NULL;

-- 5. Offer letters for vendors (records from migration 062 consolidation)
DELETE FROM offer_letters WHERE vendor_id IS NOT NULL;

-- 6. Notifications sent to vendor users
DELETE FROM notifications
WHERE user_id IN (SELECT id FROM users WHERE role = 'Vendor');

-- 7. Notifications about vendor entities
DELETE FROM notifications
WHERE related_entity_type IN ('vendor', 'vendor_offer_letter', 'vendor_form_assignment');

-- 8. Unused invite tokens for vendor role
DELETE FROM user_invitations WHERE role = 'Vendor';

-- 9. All vendor records
DELETE FROM vendors;

-- 10. Vendor-only form templates (applicable_roles = '{vendor}' only)
DELETE FROM employee_form_templates
WHERE applicable_roles = ARRAY['vendor']::text[];

-- 11. Mixed templates: strip 'vendor' from applicable_roles, keep for employees
UPDATE employee_form_templates
SET applicable_roles = ARRAY['employee']::text[]
WHERE 'vendor' = ANY(applicable_roles) AND 'employee' = ANY(applicable_roles);

-- 12. Delete from Supabase auth layer FIRST (while public.users still has vendor rows)
DELETE FROM auth.users WHERE id IN (SELECT id FROM users WHERE role = 'Vendor');

-- 13. Delete from public users table
DELETE FROM users WHERE role = 'Vendor';

-- Verification queries (run after to confirm clean slate):
-- SELECT COUNT(*) FROM vendors;                                                -- expect 0
-- SELECT COUNT(*) FROM offer_letters WHERE vendor_id IS NOT NULL;             -- expect 0
-- SELECT COUNT(*) FROM employee_form_assignments WHERE vendor_id IS NOT NULL; -- expect 0
-- SELECT COUNT(*) FROM users WHERE role = 'Vendor';                           -- expect 0
-- SELECT COUNT(*) FROM auth.users WHERE raw_user_meta_data->>'role' = 'Vendor'; -- expect 0
