ALTER TABLE school_activities
  ADD COLUMN recurrence_group_id UUID,
  ADD COLUMN recurrence_rule JSONB,
  ADD COLUMN meeting_url TEXT;

CREATE INDEX idx_school_activities_recurrence_group
  ON school_activities(recurrence_group_id)
  WHERE recurrence_group_id IS NOT NULL;
