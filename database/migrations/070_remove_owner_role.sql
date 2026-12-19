-- Migration: Remove Owner role, merge into SuperAdmin
-- After this migration, there is no Owner role. All existing Owners become SuperAdmin.

-- Step 1: Convert existing Owner users to SuperAdmin
UPDATE users SET role = 'SuperAdmin' WHERE role = 'Owner';

-- Step 2: Migrate owners_only surveys to superadmin_only
UPDATE surveys SET audience = 'superadmin_only' WHERE audience = 'owners_only';

-- Step 2b: Rename employees survey audience to teachers
UPDATE surveys SET audience = 'teachers' WHERE audience = 'employees';

-- Step 3: Update drives: owner drive type → superadmin (skipped if table does not exist)
DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM information_schema.tables WHERE table_name = 'drives') THEN
    UPDATE drives SET drive_type = 'superadmin' WHERE drive_type = 'owner';
  END IF;
END $$;

-- Step 4: Migrate staff_owners permission → staff_superadmins for all admin users
UPDATE users
SET permissions = (
    SELECT jsonb_agg(
        CASE WHEN perm::text = '"staff_owners"' THEN '"staff_superadmins"'::jsonb ELSE perm END
    )
    FROM jsonb_array_elements(COALESCE(permissions, '[]'::jsonb)) AS perm
)
WHERE permissions @> '["staff_owners"]'::jsonb;

-- Step 5: Update users.role CHECK constraint to remove 'Owner'
ALTER TABLE users DROP CONSTRAINT IF EXISTS check_role;
ALTER TABLE users ADD CONSTRAINT check_role
  CHECK (role IN ('SuperAdmin', 'Admin', 'Teacher', 'Parent', 'Vendor', 'secondary-parent'));

-- Step 6: Update survey audience constraint to remove 'owners_only'
ALTER TABLE surveys DROP CONSTRAINT IF EXISTS surveys_audience_check;
ALTER TABLE surveys ADD CONSTRAINT surveys_audience_check
  CHECK (audience IN (
    'parents', 'teachers', 'all_staff', 'classroom', 'admins', 'everyone',
    'superadmin_only', 'admin_leadership', 'vendors', 'employee_vendors',
    'all_staff_full'
  ));

-- Step 7: Update auth.users metadata so existing Owner JWTs reflect SuperAdmin on next login
UPDATE auth.users
SET raw_user_meta_data = jsonb_set(raw_user_meta_data, '{role}', '"SuperAdmin"')
WHERE raw_user_meta_data->>'role' = 'Owner';
