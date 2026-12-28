# Task Management Feature — Full Specification

## Overview

A project-based task management system built into the Goddard School app, inspired by
GitHub Projects (project/member model), Jira (drag-and-drop Kanban, activity log, TSK-001
sequential IDs), and Monday.com (multiple views, priority labels).

Tasks are organised inside **Projects**. Each project has its own board and member list.
Users only see projects they have been added to. Inside a project, every member sees all tasks.

```
School
 └── Projects  ("2026-27 Curriculum", "Staff Onboarding", "Events Planning")
      └── Tasks  (Kanban: Todo → In Progress → In Review → Done → Cancelled)
           └── Comments · Attachments · Checklist · Activity Log
```

---

## Enabled Roles

Task Management is available to:
- **Super Admin**
- **Admin**
- **Teacher**
- **Mentor**

Parents are excluded entirely.

Controlled by a school-level feature flag: `schools.task_management_enabled` (default `false`).
Super Admin enables it in School Settings. When disabled, the Tasks section is hidden.

---

## Project-Level Access

Each project has members with one of three access levels:

| Level   | Permissions |
|---------|-------------|
| `admin`  | Create/delete project, add/remove members, manage all tasks |
| `member` | Create tasks, edit/delete own tasks, comment, attach files |
| `viewer` | Read-only — can see tasks and comments, cannot edit |

### School Role → Project Permission Defaults

| School Role  | Can create project | Can add any user to project |
|--------------|--------------------|-----------------------------|
| Super Admin  | Yes                | Yes (always admin-level on all projects) |
| Admin        | Yes                | Yes |
| Teacher      | No (must be added) | Only Teachers/Mentors |
| Mentor       | No (must be added) | Only Teachers/Mentors |

---

## Task Fields

| Field          | Type        | Values / Notes |
|----------------|-------------|----------------|
| `task_number`  | auto int    | TSK-001, TSK-002… (sequential per school) |
| `title`        | text        | Required short label |
| `description`  | text        | Full details (plain text) |
| `status`       | fixed enum  | `todo` \| `in_progress` \| `in_review` \| `done` \| `cancelled` |
| `priority`     | fixed enum  | `none` \| `low` \| `medium` \| `high` \| `critical` |
| `created_by`   | user ref    | Task creator |
| `assigned_to`  | user ref    | Primary assignee (must be project member) |
| `watchers`     | UUID[]      | Additional users who receive notifications |
| `due_date`     | timestamp   | Optional deadline |
| `labels`       | TEXT[]      | Free-form tags e.g. `["urgent", "admin"]` |
| `checklist`    | JSONB       | `[{id, title, done, order}]` sub-steps |
| `board_position` | float    | Card order within status column (for drag & drop) |

---

## Drag & Drop Kanban Board (Jira-style)

**Library:** `@dnd-kit/core` + `@dnd-kit/sortable` + `@dnd-kit/utilities`

### Status Columns (fixed, left to right):
```
Todo  |  In Progress  |  In Review  |  Done  |  Cancelled
```

### Drag Behaviour:
- Drag a card to another column → status changes (optimistic update + backend PATCH)
- Drag within the same column → reorder cards
- Ghost card shows the drop position while dragging
- Backend endpoint: `PATCH /tasks/:id/move` with `{ status, position }`

### Position Management (fractional indexing):
- New tasks inserted at: 1000, 2000, 3000…
- Card dropped between two positions: `(pos_above + pos_below) / 2`
- If gap < 1 → backend rebalances entire column (multiples of 1000)

---

## Three Views Per Project

### 1. Board View (default)
- Kanban columns with drag & drop
- Each card shows: task number, title, assignee avatar, priority badge, due date chip, attachment count
- Column header shows task count
- Filter bar: by assignee, priority, label, due date range

### 2. List View
- Table: task number, title, status, priority, assignee, due date, labels
- Sort by any column
- Inline edit: click status/priority/assignee to change without opening drawer
- Bulk select → bulk change status / reassign / delete
- Group by: status | priority | assignee

### 3. Calendar View *(Phase 5)*
- Month grid with tasks placed on their due dates
- Colour-coded by priority
- Click a date → opens create task with that due date pre-filled

---

## Task Detail Side Drawer

Opens from any view without navigating away. URL param `?task=TSK-042` makes it shareable.

### Sections (all editable inline):
1. **Header** — task number (TSK-042), title (click to edit), close button
2. **Metadata row** — status dropdown, priority dropdown, assignee picker, due date picker
3. **Labels** — label chips + add label input
4. **Watchers** — user avatars + add watcher
5. **Description** — editable plain text block
6. **Checklist** — progress bar + item list (check off, add, delete, reorder)
7. **Attachments** — file grid with previews, upload button
8. **Activity / Comments** — unified timeline (system events + user comments)

---

## Activity Log — All Tracked Events

Every mutation writes a row to `task_activity_log`. Comments use `event_type = 'comment'`.

| event_type          | Displayed as |
|---------------------|--------------|
| `created`           | "Mani created this task" |
| `status_changed`    | "Mani changed status: In Progress → Done" |
| `assigned`          | "Mani assigned this task to Rajan" |
| `priority_changed`  | "Mani changed priority: Medium → High" |
| `due_date_set`      | "Mani set due date to 15 Jan 2027" |
| `due_date_cleared`  | "Mani removed the due date" |
| `label_added`       | "Mani added label: urgent" |
| `label_removed`     | "Mani removed label: urgent" |
| `comment`           | User comment text (editable) |
| `attachment_added`  | "Mani attached report.pdf" |
| `attachment_removed`| "Mani removed report.pdf" |
| `watcher_added`     | "Mani added Sara as a watcher" |
| `checklist_done`    | "Rajan completed: Send feedback" |
| `title_edited`      | "Mani updated the title" |
| `description_edited`| "Mani updated the description" |

---

## Notification System

### In-App Notifications
| Trigger                | Notified |
|------------------------|----------|
| Task assigned          | Assignee |
| Comment added          | Assignee + creator + watchers |
| Status changed         | Creator + watchers |
| Attachment added       | Assignee + creator |
| Added as watcher       | The new watcher |
| Added to project       | The new member |
| Due in 1 day           | Assignee *(Phase 5)* |
| Task overdue           | Assignee + creator *(Phase 5)* |

### Email Notifications (HTML-branded, Goddard style)
Triggers: **task assigned**, **task overdue** *(Phase 5)*, **added to project**

Assignment email subject: `[TSK-042] Review lesson plan submissions — assigned to you`

---

## File Attachments

Reuses existing S3 flow (same bucket as form PDFs).

- **S3 path:** `schools/{school_id}/tasks/{task_id}/{uuid}-{filename}`
- **Supported types:** PDF, DOC, DOCX, XLS, XLSX, PNG, JPG, GIF, MP4, MOV, ZIP
- **Max size:** 50 MB per file
- **Display:** thumbnail grid in the task detail drawer
- **Flow:** frontend requests pre-signed upload URL → uploads directly to S3 → registers metadata row

---

## Database Schema (5 Tables)

```sql
-- School feature flag
ALTER TABLE schools ADD COLUMN task_management_enabled BOOLEAN DEFAULT false;

-- Table 1: Projects
CREATE TABLE task_projects (
  id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  school_id   UUID NOT NULL REFERENCES schools(id),
  name        TEXT NOT NULL,
  description TEXT,
  created_by  UUID NOT NULL REFERENCES users(id),
  is_active   BOOLEAN DEFAULT true,
  created_at  TIMESTAMPTZ DEFAULT NOW(),
  updated_at  TIMESTAMPTZ DEFAULT NOW()
);

-- Table 2: Project membership + access control
CREATE TABLE task_project_members (
  project_id   UUID NOT NULL REFERENCES task_projects(id) ON DELETE CASCADE,
  user_id      UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  access_level TEXT NOT NULL DEFAULT 'member', -- admin | member | viewer
  added_by     UUID REFERENCES users(id),
  added_at     TIMESTAMPTZ DEFAULT NOW(),
  PRIMARY KEY (project_id, user_id)
);

-- Table 3: Tasks (checklist, watchers, labels stored inline)
CREATE TABLE tasks (
  id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  project_id     UUID NOT NULL REFERENCES task_projects(id) ON DELETE CASCADE,
  school_id      UUID NOT NULL REFERENCES schools(id),
  task_number    INT NOT NULL,                      -- sequential per school: 1, 2, 3…
  title          TEXT NOT NULL,
  description    TEXT,
  status         TEXT NOT NULL DEFAULT 'todo',      -- todo|in_progress|in_review|done|cancelled
  priority       TEXT NOT NULL DEFAULT 'none',      -- none|low|medium|high|critical
  created_by     UUID NOT NULL REFERENCES users(id),
  assigned_to    UUID REFERENCES users(id),
  due_date       TIMESTAMPTZ,
  board_position FLOAT NOT NULL DEFAULT 1000,       -- for drag & drop ordering
  watchers       UUID[] DEFAULT '{}',               -- user IDs
  labels         TEXT[] DEFAULT '{}',               -- ["urgent", "admin"]
  checklist      JSONB DEFAULT '[]',                -- [{id, title, done, order}]
  created_at     TIMESTAMPTZ DEFAULT NOW(),
  updated_at     TIMESTAMPTZ DEFAULT NOW(),
  UNIQUE (school_id, task_number)
);

-- Table 4: Attachments (separate rows for individual delete + metadata)
CREATE TABLE task_attachments (
  id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  task_id         UUID NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
  s3_key          TEXT NOT NULL,
  file_name       TEXT NOT NULL,
  file_type       TEXT,
  file_size_bytes BIGINT,
  uploaded_by     UUID REFERENCES users(id),
  created_at      TIMESTAMPTZ DEFAULT NOW()
);

-- Table 5: Activity log + comments (unified timeline)
CREATE TABLE task_activity_log (
  id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  task_id    UUID NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
  user_id    UUID REFERENCES users(id),
  event_type TEXT NOT NULL,  -- comment|status_changed|assigned|priority_changed|
                             -- due_date_set|label_added|attachment_added|watcher_added|etc.
  content    TEXT,           -- comment body (when event_type = 'comment')
  field_name TEXT,           -- which field changed (system events)
  old_value  TEXT,
  new_value  TEXT,
  is_edited  BOOLEAN DEFAULT false,
  created_at TIMESTAMPTZ DEFAULT NOW(),
  updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Indexes
CREATE INDEX idx_tasks_project_status ON tasks(project_id, status, board_position);
CREATE INDEX idx_tasks_assigned_to    ON tasks(assigned_to);
CREATE INDEX idx_tasks_school         ON tasks(school_id);
CREATE INDEX idx_activity_task        ON task_activity_log(task_id, created_at DESC);
CREATE INDEX idx_project_members_user ON task_project_members(user_id);
```

---

## Backend API Endpoints

All routes require `jwt_or_api_key_middleware` + school-level feature flag check.

### Projects
| Method | Path | Access | Description |
|--------|------|--------|-------------|
| POST   | `/task-projects` | Admin / SuperAdmin | Create project |
| GET    | `/task-projects` | All roles | List accessible projects |
| GET    | `/task-projects/:id` | Project members | Project detail + member list |
| PATCH  | `/task-projects/:id` | Project admin | Update name/description |
| DELETE | `/task-projects/:id` | School Admin / SuperAdmin | Delete project |
| POST   | `/task-projects/:id/members` | Project admin | Add member |
| PATCH  | `/task-projects/:id/members/:userId` | Project admin | Change access level |
| DELETE | `/task-projects/:id/members/:userId` | Project admin | Remove member |

### Tasks
| Method | Path | Access | Description |
|--------|------|--------|-------------|
| POST   | `/task-projects/:id/tasks` | Member+ | Create task |
| GET    | `/task-projects/:id/tasks` | Member+ | List tasks (filterable) |
| GET    | `/tasks/:taskId` | Member+ | Full task detail |
| PATCH  | `/tasks/:taskId` | Member (own) / Admin | Update fields |
| PATCH  | `/tasks/:taskId/move` | Member+ | Drag & drop (status + position) |
| DELETE | `/tasks/:taskId` | Member (own) / Admin | Delete task |

### Comments
| Method | Path | Description |
|--------|------|-------------|
| POST   | `/tasks/:taskId/comments` | Add comment |
| PATCH  | `/tasks/:taskId/comments/:cid` | Edit own comment |
| DELETE | `/tasks/:taskId/comments/:cid` | Delete own comment (admin: any) |

### Attachments
| Method | Path | Description |
|--------|------|-------------|
| POST   | `/tasks/:taskId/attachments/upload-url` | Get S3 pre-signed URL |
| POST   | `/tasks/:taskId/attachments` | Register attachment after upload |
| DELETE | `/tasks/:taskId/attachments/:aid` | Delete attachment |

### Activity
| Method | Path | Description |
|--------|------|-------------|
| GET    | `/tasks/:taskId/activity` | Activity log (paginated) |

### Watchers
| Method | Path | Description |
|--------|------|-------------|
| POST   | `/tasks/:taskId/watchers` | Add watcher |
| DELETE | `/tasks/:taskId/watchers/:uid` | Remove watcher |

---

## Frontend File Structure

```
src/pages/tasks/
  ProjectsHome.tsx          — Project cards grid (entry point)
  ProjectBoard.tsx          — Kanban board with D&D (default view)
  ProjectListView.tsx       — Table/list view
  ProjectCalendarView.tsx   — Calendar view (Phase 5)

src/components/tasks/
  KanbanColumn.tsx          — Single droppable status column
  TaskCard.tsx              — Draggable task card
  TaskDetailDrawer.tsx      — Full side-panel task detail
  ActivityTimeline.tsx      — Unified comments + activity log
  AttachmentGrid.tsx        — File upload + thumbnail grid
  ChecklistSection.tsx      — Progress bar + item list
  LabelChip.tsx             — Colour tag chip
  PriorityBadge.tsx         — Priority indicator (colour + icon)
  ProjectMembersModal.tsx   — Add/remove/change access level
  CreateTaskModal.tsx       — Quick task creation form
  CreateProjectModal.tsx    — New project form

src/services/api/
  tasks.ts                  — All task-related API calls

src/hooks/
  useTaskBoard.ts           — Board state + D&D logic
  useTaskDetail.ts          — Task detail fetch + mutations
```

**Route structure:**
```
/{school}/tasks                            → ProjectsHome
/{school}/tasks/:projectId                 → ProjectBoard (board view)
/{school}/tasks/:projectId?view=list       → List view
/{school}/tasks/:projectId?view=calendar   → Calendar view
/{school}/tasks/:projectId?task=TSK-042   → Board + detail drawer open
```

---

## Phased Build Plan

### Phase 1 — Foundation *(current)*
**Goal:** Fully working projects + Kanban board + drag & drop + core task CRUD

Backend:
- DB migrations (5 tables + feature flag)
- Endpoints: projects CRUD, project members, tasks CRUD, task move
- Activity log auto-write on every mutation
- In-app notification on task assignment

Frontend:
- ProjectsHome page (project grid + create project modal)
- ProjectBoard with @dnd-kit Kanban (5 columns, drag between + within)
- TaskCard component
- CreateTaskModal (title, description, assignee, priority, due date)

---

### Phase 2 — Task Detail + Attachments + Comments
Backend:
- task_attachments: S3 pre-signed URL endpoint + registration
- Comments: add/edit/delete via activity log (event_type = 'comment')
- Full task detail GET (all sub-data in one response)

Frontend:
- TaskDetailDrawer (all fields editable inline)
- AttachmentGrid with upload + thumbnail preview
- ActivityTimeline (comments + system events unified)

---

### Phase 3 — Labels + Watchers + Checklist
Backend:
- Labels: stored as TEXT[] on tasks (no extra table)
- Watchers: stored as UUID[] on tasks; notify on add
- Checklist: stored as JSONB on tasks; check/uncheck/reorder

Frontend:
- Label chips in card + drawer + filter
- Watchers section in drawer
- ChecklistSection with progress bar

---

### Phase 4 — List View + Email Notifications
Backend:
- HTML email templates (Goddard brand): task assigned, added to project
- Email triggers wired into assignment + project member add handlers

Frontend:
- ProjectListView (sortable table, inline edits, bulk actions, group by)

---

### Phase 5 — Calendar + My Tasks + Overdue Reminders
Backend:
- Background job: due-in-1-day email reminders
- Background job: overdue in-app + email notifications

Frontend:
- ProjectCalendarView (month grid, tasks on due dates, colour by priority)
- "My Tasks" widget on personal dashboard
- Overdue red badge on cards + list rows

---

## Feature Checklist

- [ ] School-level feature flag (`task_management_enabled`)
- [ ] Project-based access (GitHub Projects model)
- [ ] Project membership with 3 access levels (admin / member / viewer)
- [ ] Fixed status columns: Todo / In Progress / In Review / Done / Cancelled
- [ ] Fixed priority levels: None / Low / Medium / High / Critical
- [ ] Sequential task numbers: TSK-001, TSK-002…
- [ ] Drag & drop Kanban (Jira-style) via @dnd-kit
- [ ] Drag to reorder within column
- [ ] Task detail side drawer (shareable URL ?task=TSK-042)
- [ ] Inline field editing from drawer
- [ ] Checklist sub-steps (JSONB, progress bar)
- [ ] File attachments (S3, images/videos/docs, 50 MB max)
- [ ] Comments + activity log (unified timeline)
- [ ] Labels as text tags
- [ ] Watchers (subscribe without being assigned)
- [ ] Board view (Kanban)
- [ ] List view (sortable table, bulk actions)
- [ ] Calendar view (Phase 5)
- [ ] My Tasks dashboard widget (Phase 5)
- [ ] In-app notifications: assigned, comment, added to project
- [ ] HTML-branded email: assigned, overdue (Phase 5), added to project
- [ ] Overdue highlighting (Phase 5)
- [ ] Due-in-1-day reminder (Phase 5)
