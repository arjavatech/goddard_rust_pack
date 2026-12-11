-- Migration 063: Drop vendor-specific form tables
-- Data was migrated to employee_form_* tables in migration 062.
-- Backend Rust code now routes all vendor form operations through the employee DAOs.

DROP TABLE IF EXISTS vendor_form_submissions;
DROP TABLE IF EXISTS vendor_form_assignment_history;
DROP TABLE IF EXISTS vendor_form_assignments;
DROP TABLE IF EXISTS vendor_form_templates;
DROP TABLE IF EXISTS vendor_offer_letters;
