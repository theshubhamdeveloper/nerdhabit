ALTER TABLE task_statuses ADD COLUMN project_id INTEGER REFERENCES projects(id) ON DELETE CASCADE;
ALTER TABLE task_statuses ADD COLUMN label TEXT COLLATE NOCASE;
CREATE UNIQUE INDEX project_group_names ON task_statuses(project_id,label);
CREATE TEMP TABLE imported_groups AS SELECT DISTINCT t.project_id,t.status AS old_key,s.name,s.position,
    'group-'||t.project_id||'-'||s.key AS new_key FROM tasks t JOIN task_statuses s ON s.key=t.status WHERE t.status NOT IN ('todo','doing','done');
INSERT INTO task_statuses(key,name,position,project_id,label) SELECT new_key,new_key,position,project_id,name FROM imported_groups;
UPDATE tasks SET status=coalesce((SELECT new_key FROM imported_groups g WHERE g.old_key=tasks.status AND g.project_id=tasks.project_id),'todo');
DROP TABLE imported_groups;
DELETE FROM task_statuses WHERE project_id IS NULL AND key!='todo';
ALTER TABLE tasks ADD COLUMN repeat_rule TEXT;
UPDATE tasks SET repeat_rule=recurrence;
DROP TRIGGER repeat_completed_task;
CREATE TRIGGER repeat_completed_task AFTER UPDATE OF completed ON tasks WHEN OLD.completed=0 AND NEW.completed=1 AND NEW.repeat_rule IS NOT NULL AND NEW.due_date IS NOT NULL
AND NOT EXISTS(SELECT 1 FROM tasks WHERE previous_occurrence=NEW.id)
BEGIN
 INSERT INTO tasks(title,description,project_id,parent_id,status,priority,start_minute,duration_minutes,due_date,repeat_rule,previous_occurrence,board_position)
 SELECT NEW.title,NEW.description,NEW.project_id,NEW.parent_id,NEW.status,NEW.priority,NEW.start_minute,NEW.duration_minutes,next_date,CASE WHEN json_valid(NEW.repeat_rule) AND remaining IS NOT NULL THEN json_set(NEW.repeat_rule,'$.remaining',remaining-1) ELSE NEW.repeat_rule END,NEW.id,NEW.board_position
 FROM (SELECT CASE unit WHEN 'monthly' THEN min(date(NEW.due_date,'+'||n||' months'),date(NEW.due_date,'start of month','+'||(n+1)||' months','-1 day'))
 WHEN 'weekly' THEN CASE WHEN days IS NULL OR json_array_length(days)=0 THEN date(NEW.due_date,'+'||(n*7)||' days')
 ELSE (SELECT min(date(NEW.due_date,'+'||(CASE WHEN value>weekday THEN value-weekday ELSE 7*n+value-weekday END)||' days')) FROM json_each(days)) END
 ELSE date(NEW.due_date,'+'||(n*CASE unit WHEN 'weekly' THEN 7 ELSE 1 END)||' days') END AS next_date,until_date,remaining
 FROM (SELECT CASE WHEN json_valid(NEW.repeat_rule) THEN json_extract(NEW.repeat_rule,'$.unit') ELSE NEW.repeat_rule END unit,
 CASE WHEN json_valid(NEW.repeat_rule) THEN max(1,json_extract(NEW.repeat_rule,'$.interval')) ELSE 1 END n,
 CASE WHEN json_valid(NEW.repeat_rule) THEN json_extract(NEW.repeat_rule,'$.until') END until_date,
 CASE WHEN json_valid(NEW.repeat_rule) THEN json_extract(NEW.repeat_rule,'$.days') END days,
 CASE WHEN json_valid(NEW.repeat_rule) THEN json_extract(NEW.repeat_rule,'$.remaining') END remaining,
 (cast(strftime('%w',NEW.due_date) as integer)+6)%7 weekday))
 WHERE (remaining IS NULL OR remaining>1) AND (until_date IS NULL OR next_date<=until_date);
END;
UPDATE tasks SET recurrence=NULL;
PRAGMA user_version=5;
