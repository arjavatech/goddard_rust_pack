-- Replace 'backlog' status with 'scheduled' (safe no-op if no backlog tasks exist)
UPDATE tasks SET status = 'todo', updated_at = NOW() WHERE status = 'backlog';
