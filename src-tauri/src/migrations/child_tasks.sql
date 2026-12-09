CREATE TABLE tasks_new (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL CHECK(length(trim(title)) > 0),
    description TEXT,
    project_id INTEGER REFERENCES projects(id) ON DELETE SET NULL,
    due_date TEXT,
    priority TEXT NOT NULL DEFAULT 'medium' CHECK(priority IN ('low','medium','high')),
    status TEXT NOT NULL DEFAULT 'todo' REFERENCES task_statuses(key),
    completed INTEGER NOT NULL DEFAULT 0 CHECK(completed IN (0,1)),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    start_minute INTEGER CHECK(start_minute IS NULL OR (start_minute BETWEEN 0 AND 1439 AND due_date IS NOT NULL)),
    duration_minutes INTEGER CHECK(duration_minutes >= 1),
    board_position INTEGER NOT NULL DEFAULT 0,
    parent_id INTEGER REFERENCES tasks_new(id) ON DELETE CASCADE,
    CHECK(start_minute IS NULL OR duration_minutes IS NOT NULL)
);
INSERT INTO tasks_new(id,title,description,project_id,due_date,priority,status,completed,created_at,updated_at,start_minute,duration_minutes,board_position)
SELECT id,title,description,project_id,due_date,priority,status,completed,created_at,updated_at,start_minute,duration_minutes,board_position FROM tasks;
INSERT INTO tasks_new(parent_id, title, project_id, completed, status, board_position)
SELECT s.task_id, s.title, t.project_id, s.completed,
       CASE WHEN s.completed THEN 'done' ELSE 'todo' END, s.position
FROM subtasks s JOIN tasks t ON t.id = s.task_id ORDER BY s.position, s.id;
DROP TABLE subtasks;
DROP TABLE tasks;
ALTER TABLE tasks_new RENAME TO tasks;
CREATE INDEX idx_tasks_due_date ON tasks(due_date);
CREATE INDEX idx_tasks_project_id ON tasks(project_id);
CREATE INDEX idx_tasks_board ON tasks(status, board_position, id);
CREATE INDEX idx_tasks_parent ON tasks(parent_id);
PRAGMA user_version = 3;
