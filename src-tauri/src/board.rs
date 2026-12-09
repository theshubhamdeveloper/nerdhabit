use crate::database::Database;
use rusqlite::params;
use serde::Serialize;
use specta::Type;
use tauri::State;

#[derive(Serialize, Type)]
pub struct BoardStatus {
    pub project_id: Option<i32>,
    pub key: String,
    pub name: String,
}

#[tauri::command]
#[specta::specta]
pub fn list_statuses(database: State<'_, Database>) -> Result<Vec<BoardStatus>, String> {
    let db = database.lock()?;
    let mut stmt = db
        .prepare("SELECT key,coalesce(label,'Not selected'),project_id FROM task_statuses ORDER BY project_id IS NOT NULL,position")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(BoardStatus {
                key: r.get(0)?,
                name: r.get(1)?,
                project_id: r.get(2)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<_>>()
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub fn save_status(
    database: State<'_, Database>,
    key: Option<String>,
    name: String,
    project_id: i32,
) -> Result<(), String> {
    let db = database.lock()?;
    let name = name.trim();
    if !(1..=60).contains(&name.chars().count()) {
        return Err("Use a status name between 1 and 60 characters.".into());
    }
    let result = if let Some(key) = key {
        db.execute(
            "UPDATE task_statuses SET label = ?1 WHERE key = ?2 AND project_id=?3",
            params![name, key, project_id],
        )
    } else {
        db.execute(
            "INSERT INTO task_statuses (key,name,position,label,project_id) SELECT lower(hex(randomblob(12))),hex(randomblob(12)),coalesce(max(position),0)+1,?1,?2 FROM task_statuses WHERE project_id=?2",
            params![name,project_id],
        )
    };
    match result {
        Ok(0) => Err("This status no longer exists.".into()),
        Ok(_) => Ok(()),
        Err(e) if e.sqlite_error_code() == Some(rusqlite::ErrorCode::ConstraintViolation) => {
            Err("That status name is already in use.".into())
        }
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
#[specta::specta]
pub fn remove_status(database: State<'_, Database>, key: String) -> Result<(), String> {
    let db = database.lock()?;
    let changed = db
        .execute(
            "DELETE FROM task_statuses WHERE key = ?1 AND key != 'todo'
        AND NOT EXISTS (SELECT 1 FROM tasks WHERE status = ?1)",
            [key],
        )
        .map_err(|e| e.to_string())?;
    if changed == 0 {
        return Err("Only an empty custom status can be removed.".into());
    }
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn move_card(
    database: State<'_, Database>,
    id: i32,
    status: String,
    before: Option<i32>,
    parent: Option<i32>,
) -> Result<(), String> {
    let mut db = database.lock()?;
    move_in_column(&mut db, id, &status, before, parent)
}

pub(crate) fn move_in_column(
    db: &mut rusqlite::Connection,
    id: i32,
    status: &str,
    before: Option<i32>,
    parent: Option<i32>,
) -> Result<(), String> {
    let tx = db.transaction().map_err(|e| e.to_string())?;
    if before == Some(id) {
        return Ok(());
    }
    let mut ids: Vec<i32> = {
        let mut stmt = tx
            .prepare(
                "SELECT id FROM tasks WHERE status = ?1 AND id != ?2 ORDER BY board_position, id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![status, id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        rows.collect::<rusqlite::Result<_>>()
            .map_err(|e| e.to_string())?
    };
    let index = match before {
        Some(target) => ids
            .iter()
            .position(|n| *n == target)
            .ok_or("The destination card has moved.")?,
        None => ids.len(),
    };
    ids.insert(index, id);
    let changed = tx
        .execute(
            "UPDATE tasks SET status=?1, parent_id=?3, updated_at=CURRENT_TIMESTAMP WHERE id=?2",
            params![status, id, parent],
        )
        .map_err(|e| e.to_string())?;
    if changed == 0 {
        return Err("This task no longer exists.".into());
    }
    tx.execute("WITH RECURSIVE children(id) AS (SELECT id FROM tasks WHERE parent_id=?1 UNION ALL SELECT t.id FROM tasks t JOIN children c ON t.parent_id=c.id)
        UPDATE tasks SET status=?2 WHERE id IN children",params![id,status]).map_err(|e|e.to_string())?;
    for (position, card) in ids.iter().enumerate() {
        tx.execute(
            "UPDATE tasks SET board_position=?1 WHERE id=?2",
            params![position as i64, card],
        )
        .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub fn reorder_group(
    database: State<'_, Database>,
    key: String,
    before: Option<String>,
) -> Result<(), String> {
    let mut db = database.lock()?;
    let tx = db.transaction().map_err(|e| e.to_string())?;
    let mut groups = tx
        .prepare("SELECT key FROM task_statuses WHERE project_id=(SELECT project_id FROM task_statuses WHERE key=?1) ORDER BY position")
        .and_then(|mut stmt| {
            stmt.query_map([&key], |r| r.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()
        })
        .map_err(|e| e.to_string())?;
    if before.as_ref() == Some(&key) {
        return Ok(());
    }
    let index = groups
        .iter()
        .position(|g| g == &key)
        .ok_or("Group no longer exists")?;
    groups.remove(index);
    let dest = match before {
        Some(id) => groups
            .iter()
            .position(|g| g == &id)
            .ok_or("Destination group no longer exists")?,
        None => groups.len(),
    };
    groups.insert(dest, key);
    for (i, id) in groups.iter().enumerate() {
        tx.execute(
            "UPDATE task_statuses SET position=?1 WHERE key=?2",
            params![i as i64, id],
        )
        .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())
}
