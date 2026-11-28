-- Add role column to offer_letters to distinguish employee vs admin offer letters
ALTER TABLE offer_letters
  ADD COLUMN IF NOT EXISTS role VARCHAR NOT NULL DEFAULT 'employee';

-- Backfill existing admin offer letters based on the user's role in the users table
UPDATE offer_letters ol
SET role = 'admin'
FROM employees e
JOIN users u ON u.id = e.user_id
WHERE ol.employee_id = e.id
  AND u.role IN ('Admin', 'SuperAdmin', 'Owner');
