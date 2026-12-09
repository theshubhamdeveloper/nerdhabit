use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::{fs, path::Path, sync::Mutex, time::Duration};
use tauri::State;

pub struct Database {
    connection: Mutex<Connection>,
}

#[derive(Debug, Clone, Serialize, Type)]
pub struct DatabaseStatus {
    pub sqlite_version: String,
    pub schema_version: i32,
}

#[derive(Debug, Clone, Serialize, Type)]
pub struct Project {
    pub icon: String,
    pub id: i32,
    pub name: String,
    pub color: String,
    pub task_count: i32,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Type)]
pub struct Subtask {
    pub id: i32,
    pub task_id: i32,
    pub title: String,
    pub completed: bool,
    pub position: i32,
}

#[derive(Debug, Clone, Serialize, Type)]
pub struct Task {
    pub id: i32,
    pub title: String,
    pub description: Option<String>,
    pub project_id: Option<i32>,
    pub project_name: Option<String>,
    pub due_date: Option<String>,
    pub start_minute: Option<i32>,
    pub duration_minutes: Option<i32>,
    pub recurrence: Option<String>,
    pub priority: String,
    pub status: String,
    pub completed: bool,
    pub created_at: String,
    pub updated_at: String,
    pub board_position: i32,
    pub parent_id: Option<i32>,
    pub subtasks: Vec<Subtask>,
}

#[derive(Debug, Deserialize, Type)]
pub struct NewTask {
    pub parent_id: Option<i32>,
    pub title: String,
    pub description: Option<String>,
    pub project_id: Option<i32>,
    pub due_date: Option<String>,
    pub start_minute: Option<i32>,
    pub duration_minutes: Option<i32>,
    pub recurrence: Option<String>,
    pub priority: String,
    pub status: String,
    pub completed: bool,
}

#[derive(Debug, Deserialize, Type)]
pub struct TaskChanges {
    pub parent_id: Option<i32>,
    pub id: i32,
    pub title: String,
    pub description: Option<String>,
    pub project_id: Option<i32>,
    pub due_date: Option<String>,
    pub start_minute: Option<i32>,
    pub duration_minutes: Option<i32>,
    pub recurrence: Option<String>,
    pub priority: String,
    pub status: String,
    pub completed: bool,
}

#[derive(Debug, Deserialize, Type)]
pub struct NewProject {
    pub name: String,
    pub color: Option<String>,
}

fn last_id(connection: &Connection) -> Result<i32, String> {
    i32::try_from(connection.last_insert_rowid())
        .map_err(|_| "This database has reached the task ID limit.".to_string())
}

impl Database {
    pub fn open(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let connection = Connection::open(path)?;
        connection.busy_timeout(Duration::from_secs(5))?;
        connection.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")?;
        Self::migrate(&connection)?;
        Self::finish_migration(&connection)?;

        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    fn finish_migration(connection: &Connection) -> rusqlite::Result<()> {
        let version: i32 = connection.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version < 7 {
            connection.execute_batch("BEGIN;
            ALTER TABLE tasks ADD COLUMN priority_value TEXT NOT NULL DEFAULT 'none' CHECK(priority_value IN ('none','low','medium','high'));
            UPDATE tasks SET priority_value=priority;
            PRAGMA user_version=7; COMMIT;")?;
        }
        let trigger: String = connection.query_row(
            "SELECT sql FROM sqlite_master WHERE type='trigger' AND name='repeat_completed_task'",
            [],
            |r| r.get(0),
        )?;
        if !trigger.contains("priority_value") {
            connection.execute_batch(&format!(
                "DROP TRIGGER repeat_completed_task; {}",
                trigger.replace("priority", "priority_value")
            ))?;
        }
        Ok(())
    }
    fn migrate(connection: &Connection) -> rusqlite::Result<()> {
        let version: i32 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if version >= 6 {
            return Ok(());
        }
        if version == 5 {
            connection.execute_batch("ALTER TABLE projects ADD COLUMN icon TEXT NOT NULL DEFAULT 'folder'; UPDATE projects SET icon='inbox' WHERE name='Inbox'; PRAGMA user_version=6;")?;
            return Ok(());
        }
        if version == 4 {
            let tx = connection.unchecked_transaction()?;
            tx.execute_batch(include_str!("migrations/project_groups.sql"))?;
            tx.execute_batch("ALTER TABLE projects ADD COLUMN icon TEXT NOT NULL DEFAULT 'folder'; UPDATE projects SET icon='inbox' WHERE name='Inbox'; PRAGMA user_version=6;")?;
            return tx.commit();
        }
        if version >= 2 {
            let tx = connection.unchecked_transaction()?;
            if version == 2 {
                tx.execute_batch(include_str!("migrations/child_tasks.sql"))?;
            }
            tx.execute_batch(include_str!("migrations/task_groups.sql"))?;
            tx.execute_batch(include_str!("migrations/project_groups.sql"))?;
            tx.execute_batch("ALTER TABLE projects ADD COLUMN icon TEXT NOT NULL DEFAULT 'folder'; UPDATE projects SET icon='inbox' WHERE name='Inbox'; PRAGMA user_version=6;")?;
            return tx.commit();
        }
        // Rebuild the status constraint while keeping task IDs and child rows.
        connection.pragma_update(None, "foreign_keys", false)?;
        let tx = connection.unchecked_transaction()?;
        if version == 0 {
            tx.execute_batch(include_str!("migrations/initial.sql"))?;
            tx.execute(
                "INSERT INTO projects(name,is_default) VALUES ('Inbox',1)",
                [],
            )?;
        }
        tx.execute_batch(include_str!("migrations/task_planning.sql"))?;
        tx.execute_batch(include_str!("migrations/child_tasks.sql"))?;
        tx.execute_batch(include_str!("migrations/task_groups.sql"))?;
        tx.execute_batch(include_str!("migrations/project_groups.sql"))?;
        tx.execute_batch("ALTER TABLE projects ADD COLUMN icon TEXT NOT NULL DEFAULT 'folder'; UPDATE projects SET icon='inbox' WHERE name='Inbox'; PRAGMA user_version=6;")?;
        {
            let mut check = tx.prepare("PRAGMA foreign_key_check")?;
            if check.exists([])? {
                return Err(rusqlite::Error::InvalidQuery);
            }
        }
        tx.commit()?;
        connection.pragma_update(None, "foreign_keys", true)?;
        Ok(())
    }

    pub(crate) fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, String> {
        self.connection
            .lock()
            .map_err(|error| format!("Database lock was poisoned: {error}"))
    }

    fn status(&self) -> Result<DatabaseStatus, String> {
        let connection = self.lock()?;
        let sqlite_version = connection
            .query_row("SELECT sqlite_version()", [], |row| row.get(0))
            .map_err(|error| format!("Failed to read SQLite version: {error}"))?;
        let schema_version = connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .map_err(|error| format!("Failed to read schema version: {error}"))?;
        Ok(DatabaseStatus {
            sqlite_version,
            schema_version,
        })
    }

    fn list_tasks(&self) -> Result<Vec<Task>, String> {
        let connection = self.lock()?;
        let mut statement = connection
            .prepare(
                "SELECT t.id, t.title, t.description, t.project_id, p.name, t.due_date,
                        t.priority_value, t.status, t.completed, t.created_at, t.updated_at, t.start_minute, t.duration_minutes, t.board_position, t.parent_id, t.repeat_rule
                 FROM tasks t
                 LEFT JOIN projects p ON p.id = t.project_id
                 ORDER BY t.completed ASC, t.due_date IS NULL ASC, t.due_date ASC, t.id DESC",
            )
            .map_err(|error| format!("Failed to prepare task query: {error}"))?;
        let rows = statement
            .query_map([], |row| {
                Ok(Task {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    description: row.get(2)?,
                    project_id: row.get(3)?,
                    project_name: row.get(4)?,
                    due_date: row.get(5)?,
                    priority: row.get(6)?,
                    status: row.get(7)?,
                    completed: row.get::<_, i64>(8)? != 0,
                    created_at: row.get(9)?,
                    updated_at: row.get(10)?,
                    start_minute: row.get(11)?,
                    duration_minutes: row.get(12)?,
                    board_position: row.get(13)?,
                    parent_id: row.get(14)?,
                    recurrence: row.get(15)?,
                    subtasks: Vec::new(),
                })
            })
            .map_err(|error| format!("Failed to read tasks: {error}"))?;
        let mut tasks = rows
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|error| format!("Failed to collect tasks: {error}"))?;
        drop(statement);

        for task in &mut tasks {
            task.subtasks = Self::list_subtasks_for(&connection, task.id)?;
        }
        Ok(tasks)
    }

    fn list_subtasks_for(connection: &Connection, task_id: i32) -> Result<Vec<Subtask>, String> {
        let mut statement = connection
            .prepare(
                "SELECT id, parent_id, title, completed, board_position
                 FROM tasks WHERE parent_id = ?1 ORDER BY board_position, id",
            )
            .map_err(|error| format!("Failed to prepare subtask query: {error}"))?;
        let rows = statement
            .query_map([task_id], |row| {
                Ok(Subtask {
                    id: row.get(0)?,
                    task_id: row.get(1)?,
                    title: row.get(2)?,
                    completed: row.get::<_, i64>(3)? != 0,
                    position: row.get(4)?,
                })
            })
            .map_err(|error| format!("Failed to read subtasks: {error}"))?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|error| format!("Failed to collect subtasks: {error}"))
    }

    fn list_projects(&self) -> Result<Vec<Project>, String> {
        let connection = self.lock()?;
        let mut statement = connection
            .prepare(
                "SELECT p.id, p.name, p.color, COUNT(t.id), p.is_default,p.icon
                 FROM projects p LEFT JOIN tasks t ON t.project_id = p.id
                 GROUP BY p.id ORDER BY p.is_default DESC, p.name COLLATE NOCASE",
            )
            .map_err(|error| format!("Failed to prepare project query: {error}"))?;
        let rows = statement
            .query_map([], |row| {
                Ok(Project {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    color: row.get(2)?,
                    task_count: row.get(3)?,
                    icon: row.get(5)?,
                    is_default: row.get::<_, i64>(4)? != 0,
                })
            })
            .map_err(|error| format!("Failed to read projects: {error}"))?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|error| format!("Failed to collect projects: {error}"))
    }

    fn create_task(&self, input: NewTask) -> Result<Task, String> {
        let title = input.title.trim();
        if title.is_empty() {
            return Err("Task title can't be empty.".into());
        }
        validate_priority(&input.priority)?;

        let completed = input.completed;
        let status = input.status.as_str();
        let connection = self.lock()?;
        connection
            .execute(
                "INSERT INTO tasks (title, description, project_id, due_date, priority_value, status, completed, start_minute, duration_minutes, repeat_rule, parent_id, board_position)
                 VALUES (?1, ?2, COALESCE(?3,(SELECT id FROM projects WHERE name='Inbox')), ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11,
                         (SELECT COALESCE(MAX(board_position), -1) + 1 FROM tasks WHERE status = ?6))",
                params![title, input.description, input.project_id, input.due_date, input.priority, status, completed, input.start_minute, input.duration_minutes, input.recurrence, input.parent_id],
            )
            .map_err(|error| format!("Failed to create task: {error}"))?;
        let id = last_id(&connection)?;
        load_task(&connection, id)
    }

    fn update_task(&self, changes: TaskChanges) -> Result<Task, String> {
        let title = changes.title.trim();
        if title.is_empty() {
            return Err("Task title can't be empty.".into());
        }
        validate_priority(&changes.priority)?;

        let completed = changes.completed;
        let status = changes.status.as_str();
        let connection = self.lock()?;
        let changed = connection
            .execute(
                "UPDATE tasks
                 SET title = ?1, description = ?2, project_id = COALESCE(?3,(SELECT id FROM projects WHERE name='Inbox')), due_date = ?4,
                     priority_value = ?5, status = ?6, completed = ?7, start_minute = ?9, duration_minutes = ?10, repeat_rule=?11, parent_id=?12,
                     updated_at = CURRENT_TIMESTAMP
                 WHERE id = ?8",
                params![
                    title,
                    changes.description,
                    changes.project_id,
                    changes.due_date,
                    changes.priority,
                    status,
                    completed,
                    changes.id, changes.start_minute, changes.duration_minutes, changes.recurrence, changes.parent_id
                ],
            )
            .map_err(|error| format!("Failed to update task: {error}"))?;
        if changed == 0 {
            return Err("That task no longer exists.".into());
        }
        load_task(&connection, changes.id)
    }

    fn set_task_status(&self, id: i32, status: String) -> Result<Task, String> {
        let connection = self.lock()?;
        let changed = connection
            .execute(
                "UPDATE tasks SET status = ?1,
                 updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
                params![status, id],
            )
            .map_err(|error| format!("Failed to move task: {error}"))?;
        if changed == 0 {
            return Err("That task no longer exists.".into());
        }
        load_task(&connection, id)
    }

    fn set_task_completed(&self, id: i32, completed: bool) -> Result<Task, String> {
        let connection = self.lock()?;
        let changed = connection
            .execute(
                "UPDATE tasks
                 SET completed = ?1,
                     updated_at = CURRENT_TIMESTAMP
                 WHERE id = ?2",
                params![completed, id],
            )
            .map_err(|error| format!("Failed to update task completion: {error}"))?;
        if changed == 0 {
            return Err("That task no longer exists.".into());
        }
        load_task(&connection, id)
    }

    fn delete_task(&self, id: i32) -> Result<(), String> {
        let connection = self.lock()?;
        let changed = connection
            .execute("DELETE FROM tasks WHERE id = ?1", [id])
            .map_err(|error| format!("Failed to delete task: {error}"))?;
        if changed == 0 {
            return Err("That task no longer exists.".into());
        }
        Ok(())
    }

    fn create_project(&self, input: NewProject) -> Result<Project, String> {
        let name = input.name.trim();
        if name.is_empty() {
            return Err("Project name can't be empty.".into());
        }
        let color = input.color.unwrap_or_else(|| "#e2b714".into());
        let connection = self.lock()?;
        connection
            .execute(
                "INSERT INTO projects (name, color) VALUES (?1, ?2)",
                params![name, color],
            )
            .map_err(|error| {
                if error.to_string().contains("UNIQUE constraint failed") {
                    "A project with that name already exists.".to_string()
                } else {
                    format!("Failed to create project: {error}")
                }
            })?;
        let id = last_id(&connection)?;
        connection
            .query_row(
                "SELECT id, name, color, 0, is_default,icon FROM projects WHERE id = ?1",
                [id],
                |row| {
                    Ok(Project {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        color: row.get(2)?,
                        task_count: row.get(3)?,
                        icon: row.get(5)?,
                        is_default: row.get::<_, i64>(4)? != 0,
                    })
                },
            )
            .map_err(|error| format!("Failed to load project: {error}"))
    }

    fn add_subtask(&self, task_id: i32, title: String) -> Result<Subtask, String> {
        let title = title.trim();
        if title.is_empty() {
            return Err("Subtask title can't be empty.".into());
        }
        let connection = self.lock()?;
        let position: i32 = connection
            .query_row(
                "SELECT COALESCE(MAX(board_position), -1) + 1 FROM tasks WHERE parent_id = ?1",
                [task_id],
                |row| row.get(0),
            )
            .map_err(|error| format!("Failed to find subtask position: {error}"))?;
        let id: i32 = connection
            .query_row(
                "INSERT INTO tasks (parent_id, title, board_position, project_id, status) SELECT id, ?2, ?3, project_id, status FROM tasks WHERE id = ?1 RETURNING id",
                params![task_id, title, position], |row| row.get(0),
            )
            .map_err(|error| format!("Failed to add subtask: {error}"))?;
        connection
            .query_row(
                "SELECT id, parent_id, title, completed, board_position FROM tasks WHERE id = ?1",
                [id],
                |row| {
                    Ok(Subtask {
                        id: row.get(0)?,
                        task_id: row.get(1)?,
                        title: row.get(2)?,
                        completed: row.get::<_, i64>(3)? != 0,
                        position: row.get(4)?,
                    })
                },
            )
            .map_err(|error| format!("Failed to load subtask: {error}"))
    }

    fn set_subtask_completed(&self, id: i32, completed: bool) -> Result<(), String> {
        let connection = self.lock()?;
        let changed = connection
            .execute(
                "UPDATE tasks SET completed = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2 AND parent_id IS NOT NULL",
                params![completed, id],
            )
            .map_err(|error| format!("Failed to update subtask: {error}"))?;
        if changed == 0 {
            return Err("That subtask no longer exists.".into());
        }
        Ok(())
    }

    fn delete_subtask(&self, id: i32) -> Result<(), String> {
        let connection = self.lock()?;
        let changed = connection
            .execute(
                "DELETE FROM tasks WHERE id = ?1 AND parent_id IS NOT NULL",
                [id],
            )
            .map_err(|error| format!("Failed to delete subtask: {error}"))?;
        if changed == 0 {
            return Err("That subtask no longer exists.".into());
        }
        Ok(())
    }
}

fn validate_priority(priority: &str) -> Result<(), String> {
    if ["none", "low", "medium", "high"].contains(&priority) {
        Ok(())
    } else {
        Err("Priority must be low, medium, or high.".into())
    }
}

fn load_task(connection: &Connection, id: i32) -> Result<Task, String> {
    connection
        .query_row(
            "SELECT t.id, t.title, t.description, t.project_id, p.name, t.due_date,
                    t.priority_value, t.status, t.completed, t.created_at, t.updated_at, t.start_minute, t.duration_minutes, t.board_position, t.parent_id, t.repeat_rule
             FROM tasks t LEFT JOIN projects p ON p.id = t.project_id WHERE t.id = ?1",
            [id],
            |row| {
                Ok(Task {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    description: row.get(2)?,
                    project_id: row.get(3)?,
                    project_name: row.get(4)?,
                    due_date: row.get(5)?,
                    priority: row.get(6)?,
                    status: row.get(7)?,
                    completed: row.get::<_, i64>(8)? != 0,
                    created_at: row.get(9)?,
                    updated_at: row.get(10)?,
                    start_minute: row.get(11)?,
                    duration_minutes: row.get(12)?,
                    board_position: row.get(13)?,
                    parent_id: row.get(14)?,
                    recurrence: row.get(15)?,
                    subtasks: Vec::new(),
                })
            },
        )
        .map_err(|error| format!("Failed to load task: {error}"))
        .and_then(|mut task| {
            task.subtasks = Database::list_subtasks_for(connection, task.id)?;
            Ok(task)
        })
}

#[tauri::command]
#[specta::specta]
pub fn database_status(database: State<'_, Database>) -> Result<DatabaseStatus, String> {
    database.status()
}

#[tauri::command]
#[specta::specta]
pub fn list_tasks(database: State<'_, Database>) -> Result<Vec<Task>, String> {
    database.list_tasks()
}

#[tauri::command]
#[specta::specta]
pub fn list_projects(database: State<'_, Database>) -> Result<Vec<Project>, String> {
    database.list_projects()
}

#[tauri::command]
#[specta::specta]
pub fn create_task(database: State<'_, Database>, input: NewTask) -> Result<Task, String> {
    database.create_task(input)
}

#[tauri::command]
#[specta::specta]
pub fn update_task(database: State<'_, Database>, changes: TaskChanges) -> Result<Task, String> {
    database.update_task(changes)
}

#[tauri::command]
#[specta::specta]
pub fn set_task_status(
    database: State<'_, Database>,
    id: i32,
    status: String,
) -> Result<Task, String> {
    database.set_task_status(id, status)
}

#[tauri::command]
#[specta::specta]
pub fn set_task_completed(
    database: State<'_, Database>,
    id: i32,
    completed: bool,
) -> Result<Task, String> {
    database.set_task_completed(id, completed)
}

#[tauri::command]
#[specta::specta]
pub fn delete_task(database: State<'_, Database>, id: i32) -> Result<(), String> {
    database.delete_task(id)
}

#[tauri::command]
#[specta::specta]
pub fn create_project(database: State<'_, Database>, input: NewProject) -> Result<Project, String> {
    database.create_project(input)
}

#[tauri::command]
#[specta::specta]
pub fn add_subtask(
    database: State<'_, Database>,
    task_id: i32,
    title: String,
) -> Result<Subtask, String> {
    database.add_subtask(task_id, title)
}

#[tauri::command]
#[specta::specta]
pub fn set_subtask_completed(
    database: State<'_, Database>,
    id: i32,
    completed: bool,
) -> Result<(), String> {
    database.set_subtask_completed(id, completed)
}

#[tauri::command]
#[specta::specta]
pub fn delete_subtask(database: State<'_, Database>, id: i32) -> Result<(), String> {
    database.delete_subtask(id)
}

#[cfg(test)]
mod planning_tests {
    use super::*;

    #[test]
    fn upgrades_existing_tasks_without_losing_children_or_inventing_times() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(include_str!("migrations/initial.sql"))
            .unwrap();
        db.execute_batch(
            "INSERT INTO projects(id,name) VALUES (3,'Project');
            INSERT INTO tasks(id,title,status,project_id) VALUES(7,'Existing','doing',3);
            INSERT INTO subtasks(task_id,title) VALUES(7,'Existing step');",
        )
        .unwrap();
        Database::migrate(&db).unwrap();
        Database::finish_migration(&db).unwrap();
        Database::migrate(&db).unwrap();
        Database::finish_migration(&db).unwrap();
        let task = load_task(&db, 7).unwrap();
        assert_eq!(task.project_id, Some(3));
        assert_eq!(task.status, "todo");
        assert_eq!(task.start_minute, None);
        assert_eq!(task.subtasks[0].title, "Existing step");
        assert_eq!(
            db.query_row("PRAGMA foreign_keys", [], |r| r.get::<_, i32>(0))
                .unwrap(),
            1
        );
    }

    #[test]
    fn none_priority_roundtrips_after_migration() {
        let db = Connection::open_in_memory().unwrap();
        Database::migrate(&db).unwrap();
        Database::finish_migration(&db).unwrap();
        assert!(validate_priority("none").is_ok());
        db.execute(
            "INSERT INTO tasks(title, priority_value) VALUES ('Unprioritized', 'none')",
            [],
        )
        .unwrap();
        let id = db.last_insert_rowid() as i32;
        assert_eq!(load_task(&db, id).unwrap().priority, "none");
        db.execute("UPDATE tasks SET priority_value='high' WHERE id=?1", [id])
            .unwrap();
        assert_eq!(load_task(&db, id).unwrap().priority, "high");
        Database::finish_migration(&db).unwrap();
        assert_eq!(load_task(&db, id).unwrap().priority, "high");
    }

    #[test]
    fn schedules_and_reorders_tasks_in_custom_columns() {
        let mut db = Connection::open_in_memory().unwrap();
        Database::migrate(&db).unwrap();
        Database::finish_migration(&db).unwrap();
        db.execute(
            "INSERT INTO task_statuses(key,name,position) VALUES ('review','Review',4)",
            [],
        )
        .unwrap();
        let storage = Database {
            connection: Mutex::new(db),
        };
        let create = |title: &str| {
            storage
                .create_task(NewTask {
                    title: title.into(),
                    recurrence: None,
                    parent_id: None,
                    project_id: None,
                    description: None,
                    due_date: Some("2026-12-08".into()),
                    start_minute: Some(570),
                    duration_minutes: Some(90),
                    priority: "low".into(),
                    status: "todo".into(),
                    completed: false,
                })
                .unwrap()
                .id
        };
        let first = create("First");
        let second = create("Second");
        db = storage.connection.into_inner().unwrap();
        crate::board::move_in_column(&mut db, first, "review", None, None).unwrap();
        crate::board::move_in_column(&mut db, second, "review", Some(first), None).unwrap();
        assert!(crate::board::move_in_column(&mut db, second, "doing", Some(first), None).is_err());
        let task = load_task(&db, second).unwrap();
        assert_eq!(task.status, "review");
        assert_eq!(
            (task.start_minute, task.duration_minutes),
            (Some(570), Some(90))
        );
        assert!(task.board_position < load_task(&db, first).unwrap().board_position);
        crate::board::move_in_column(&mut db, second, "todo", None, None).unwrap();
        crate::board::move_in_column(&mut db, second, "review", None, Some(first)).unwrap();
        assert_eq!(load_task(&db, second).unwrap().parent_id, Some(first));
        assert!(
            crate::board::move_in_column(&mut db, first, "review", None, Some(second)).is_err()
        );
        crate::board::move_in_column(&mut db, first, "todo", None, None).unwrap();
        assert_eq!(load_task(&db, second).unwrap().status, "todo");
        crate::board::move_in_column(&mut db, second, "todo", None, None).unwrap();
        assert_eq!(load_task(&db, second).unwrap().parent_id, None);
        assert!(!load_task(&db, second).unwrap().completed);
    }
}

#[tauri::command]
#[specta::specta]
pub fn rename_project(database: State<'_, Database>, id: i32, name: String) -> Result<(), String> {
    let db = database.lock()?;
    if name.trim().is_empty() {
        return Err("Enter a project name.".into());
    }
    let count = db
        .execute(
            "UPDATE projects SET name=?1 WHERE id=?2 AND name!='Inbox'",
            params![name.trim(), id],
        )
        .map_err(|e| e.to_string())?;
    if count == 0 {
        return Err("This project cannot be renamed.".into());
    }
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn delete_project(database: State<'_, Database>, id: i32) -> Result<(), String> {
    let mut db = database.lock()?;
    let tx = db.transaction().map_err(|e| e.to_string())?;
    let inbox: i32 = tx
        .query_row("SELECT id FROM projects WHERE name='Inbox'", [], |r| {
            r.get(0)
        })
        .map_err(|e| e.to_string())?;
    if id == inbox {
        return Err("Inbox is the default project.".into());
    }
    tx.execute(
        "UPDATE tasks SET project_id=?1,status='todo' WHERE project_id=?2",
        params![inbox, id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM projects WHERE id=?1", [id])
        .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub fn set_project_icon(
    database: State<'_, Database>,
    id: i32,
    icon: String,
) -> Result<(), String> {
    if !icon.starts_with("emoji:")
        && ![
            "folder", "inbox", "book", "work", "home", "heart", "study", "code", "star", "music",
            "fitness", "travel",
        ]
        .contains(&icon.as_str())
    {
        return Err("Unknown icon".into());
    }
    database
        .lock()?
        .execute("UPDATE projects SET icon=?1 WHERE id=?2", params![icon, id])
        .map_err(|e| e.to_string())?;
    Ok(())
}
