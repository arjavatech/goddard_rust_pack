-- Extend survey audience CHECK constraint to support per-role targeting
ALTER TABLE surveys DROP CONSTRAINT IF EXISTS surveys_audience_check;
ALTER TABLE surveys ADD CONSTRAINT surveys_audience_check
  CHECK (audience IN (
    'parents', 'employees', 'all_staff', 'classroom', 'admins', 'everyone',
    'owners_only', 'superadmin_only', 'admin_leadership', 'vendors', 'employee_vendors',
    'all_staff_full'
  ));
