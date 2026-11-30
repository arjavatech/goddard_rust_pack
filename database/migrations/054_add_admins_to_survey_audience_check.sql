-- Add 'admins' as a valid survey audience value
ALTER TABLE surveys DROP CONSTRAINT surveys_audience_check;
ALTER TABLE surveys
    ADD CONSTRAINT surveys_audience_check
    CHECK (audience IN ('parents', 'employees', 'all_staff', 'classroom', 'admins', 'everyone'));
