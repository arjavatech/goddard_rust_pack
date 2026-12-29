CREATE TABLE IF NOT EXISTS school_calendar_tasks (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    school_id   UUID NOT NULL REFERENCES schools(id) ON DELETE CASCADE,
    title       TEXT NOT NULL,
    description TEXT,
    due_date    DATE NOT NULL,
    priority    TEXT NOT NULL DEFAULT 'none',
    created_by  UUID REFERENCES users(id),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_school_calendar_tasks_school_due
    ON school_calendar_tasks(school_id, due_date);
