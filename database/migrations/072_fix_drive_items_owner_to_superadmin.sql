-- Fix drive_items.drive_type: rename 'owner' → 'superadmin'
-- Migration 070 tried this but checked for table 'drives' (incorrect — table is 'drive_items'), so it was silently skipped.

-- Step 1: Drop old CHECK constraint
ALTER TABLE drive_items DROP CONSTRAINT IF EXISTS drive_items_drive_type_check;

-- Step 2: Migrate old 'owner' rows to 'superadmin'
UPDATE drive_items SET drive_type = 'superadmin' WHERE drive_type = 'owner';

-- Step 3: Add updated CHECK constraint
ALTER TABLE drive_items
  ADD CONSTRAINT drive_items_drive_type_check
  CHECK (drive_type IN ('admin', 'superadmin'));
