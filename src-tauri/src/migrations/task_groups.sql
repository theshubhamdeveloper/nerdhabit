INSERT OR IGNORE INTO projects(name, is_default) VALUES ('Inbox', 1);
UPDATE tasks SET project_id=(SELECT id FROM projects WHERE name='Inbox') WHERE project_id IS NULL;
ALTER TABLE tasks ADD COLUMN recurrence TEXT CHECK(recurrence IS NULL OR (recurrence IN ('daily','weekly','monthly') AND due_date IS NOT NULL));
ALTER TABLE tasks ADD COLUMN previous_occurrence INTEGER REFERENCES tasks(id) ON DELETE SET NULL;
PRAGMA user_version=4;
CREATE UNIQUE INDEX idx_task_occurrence ON tasks(previous_occurrence);
CREATE TRIGGER repeat_completed_task AFTER UPDATE OF completed ON tasks
WHEN OLD.completed=0 AND NEW.completed=1 AND NEW.recurrence IS NOT NULL
AND NOT EXISTS (SELECT 1 FROM tasks WHERE previous_occurrence=NEW.id)
BEGIN
    INSERT INTO tasks(title,description,project_id,parent_id,status,priority,start_minute,duration_minutes,
                      due_date,recurrence,previous_occurrence,board_position)
    VALUES(NEW.title,NEW.description,NEW.project_id,NEW.parent_id,NEW.status,NEW.priority,NEW.start_minute,
           NEW.duration_minutes,CASE NEW.recurrence
             WHEN 'daily' THEN date(NEW.due_date,'+1 day')
             WHEN 'weekly' THEN date(NEW.due_date,'+7 days')
             WHEN 'monthly' THEN min(date(NEW.due_date,'+1 month'),date(NEW.due_date,'start of month','+2 months','-1 day'))
           END,NEW.recurrence,NEW.id,(SELECT coalesce(max(board_position),0)+1 FROM tasks WHERE status=NEW.status));
END;
CREATE TRIGGER prevent_parent_cycle BEFORE UPDATE OF parent_id ON tasks WHEN NEW.parent_id IS NOT NULL
BEGIN
    WITH RECURSIVE ancestors(id) AS (
        SELECT NEW.parent_id UNION SELECT t.parent_id FROM tasks t JOIN ancestors a ON t.id=a.id WHERE t.parent_id IS NOT NULL
    )
    SELECT RAISE(ABORT,'Choose a parent outside this task’s children.') FROM ancestors WHERE id=NEW.id;
END;
