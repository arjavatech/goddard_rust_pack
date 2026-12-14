-- Migration 065: Rename 'Employee' role to 'Teacher'
-- Updates all role string values from 'Employee' to 'Teacher' across public.users and auth.users.
-- Run manually — do not auto-apply.

-- 1. Update role value in public users table
UPDATE users SET role = 'Teacher' WHERE role = 'Employee';

-- 2. Drop old role constraint and add new one (removes 'Employee', ensures 'Teacher')
ALTER TABLE users DROP CONSTRAINT IF EXISTS users_role_check;
ALTER TABLE users ADD CONSTRAINT users_role_check
  CHECK (role IN ('SuperAdmin', 'Admin', 'Teacher', 'Parent', 'Owner', 'Vendor', 'secondary-parent'));

-- 3. Update Supabase auth.users raw_user_meta_data (stores role for JWT claims)
UPDATE auth.users
SET raw_user_meta_data = jsonb_set(raw_user_meta_data, '{role}', '"teacher"')
WHERE raw_user_meta_data->>'role' = 'employee';

-- 4. Update Supabase auth.users raw_app_meta_data (stores TapTime claims)
UPDATE auth.users
SET raw_app_meta_data = jsonb_set(raw_app_meta_data, '{role}', '"teacher"')
WHERE raw_app_meta_data->>'role' = 'employee';

-- Verification queries (run after to confirm):
-- SELECT role, COUNT(*) FROM users GROUP BY role;                         -- should show 'Teacher', not 'Employee'
-- SELECT COUNT(*) FROM auth.users WHERE raw_user_meta_data->>'role' = 'employee'; -- expect 0
-- SELECT COUNT(*) FROM auth.users WHERE raw_app_meta_data->>'role' = 'employee';  -- expect 0
