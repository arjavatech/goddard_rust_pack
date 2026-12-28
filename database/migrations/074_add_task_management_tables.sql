-- Task Management — Unified Migration
-- Covers: projects, members, tasks (with type + notes), attachments, activity log, labels

-- School feature flag
ALTER TABLE schools ADD COLUMN IF NOT EXISTS task_management_enabled BOOLEAN DEFAULT false;

-- Table 1: Projects (boards/workspaces)
CREATE TABLE IF NOT EXISTS task_projects (
  id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  school_id   UUID NOT NULL REFERENCES schools(id),
  name        TEXT NOT NULL,
  description TEXT,
  created_by  UUID NOT NULL REFERENCES users(id),
  is_active   BOOLEAN NOT NULL DEFAULT true,
  created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Table 2: Project membership + access control
CREATE TABLE IF NOT EXISTS task_project_members (
  project_id   UUID NOT NULL REFERENCES task_projects(id) ON DELETE CASCADE,
  user_id      UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  access_level TEXT NOT NULL DEFAULT 'member',  -- admin | member | viewer
  added_by     UUID REFERENCES users(id),
  added_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  PRIMARY KEY (project_id, user_id)
);

-- Table 3: Tasks
CREATE TABLE IF NOT EXISTS tasks (
  id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  project_id     UUID NOT NULL REFERENCES task_projects(id) ON DELETE CASCADE,
  school_id      UUID NOT NULL REFERENCES schools(id),
  task_number    INT NOT NULL,
  title          TEXT NOT NULL,
  description    TEXT,
  status         TEXT NOT NULL DEFAULT 'todo',   -- todo | in_progress | in_review | done | cancelled
  priority       TEXT NOT NULL DEFAULT 'none',   -- none | low | medium | high | urgent
  task_type      TEXT NOT NULL DEFAULT 'task',   -- task | feature | improvement | event | communication | review | compliance | maintenance | hiring | training | education | qa | operations | policies
  created_by     UUID NOT NULL REFERENCES users(id),
  assigned_to    UUID REFERENCES users(id),
  due_date       TIMESTAMPTZ,
  board_position FLOAT8 NOT NULL DEFAULT 1000,
  watchers       UUID[] NOT NULL DEFAULT '{}',
  labels         TEXT[] NOT NULL DEFAULT '{}',
  checklist      JSONB NOT NULL DEFAULT '[]',
  notes          TEXT,
  created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  UNIQUE (school_id, task_number)
);

-- Table 4: Attachments
CREATE TABLE IF NOT EXISTS task_attachments (
  id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  task_id         UUID NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
  s3_key          TEXT NOT NULL,
  file_name       TEXT NOT NULL,
  file_type       TEXT,
  file_size_bytes BIGINT,
  uploaded_by     UUID REFERENCES users(id),
  created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Table 5: Activity log + comments (unified timeline)
CREATE TABLE IF NOT EXISTS task_activity_log (
  id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  task_id    UUID NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
  user_id    UUID REFERENCES users(id),
  event_type TEXT NOT NULL,
  content    TEXT,
  field_name TEXT,
  old_value  TEXT,
  new_value  TEXT,
  is_edited  BOOLEAN NOT NULL DEFAULT false,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Table 6: Labels
CREATE TABLE IF NOT EXISTS task_labels (
  id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  school_id  UUID NOT NULL REFERENCES schools(id) ON DELETE CASCADE,
  name       TEXT NOT NULL,
  color      TEXT NOT NULL DEFAULT '#6B7280',
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  UNIQUE (school_id, name)
);

-- Indexes
CREATE INDEX IF NOT EXISTS idx_tasks_project_status  ON tasks(project_id, status, board_position);
CREATE INDEX IF NOT EXISTS idx_tasks_assigned_to     ON tasks(assigned_to);
CREATE INDEX IF NOT EXISTS idx_tasks_school          ON tasks(school_id);
CREATE INDEX IF NOT EXISTS idx_activity_task         ON task_activity_log(task_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_project_members_user  ON task_project_members(user_id);
CREATE INDEX IF NOT EXISTS idx_task_attachments_task ON task_attachments(task_id);
CREATE INDEX IF NOT EXISTS idx_task_labels_school    ON task_labels(school_id);
