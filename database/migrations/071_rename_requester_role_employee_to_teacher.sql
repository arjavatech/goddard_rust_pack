-- Rename requester_role 'employee' → 'Teacher' in requests table
UPDATE requests
SET requester_role = 'teacher'
WHERE requester_role = 'employee';
