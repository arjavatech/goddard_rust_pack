-- NULL = visible to Admin/SuperAdmin only; non-null array = visible to those roles + admins
ALTER TABLE school_activity_tags
  ADD COLUMN IF NOT EXISTS visible_to TEXT[];
