use rusqlite::Connection;
use serde::Serialize;
use specta::Type;
use std::{fs, path::Path, sync::Mutex, time::Duration};
use tauri::State;

pub struct Database {
    connection: Mutex<Connection>,
}

#[derive(Serialize, Type)]
pub struct DatabaseStatus {
    pub sqlite_version: String,
    pub schema_version: i32,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let connection = Connection::open(path)?;
        connection.busy_timeout(Duration::from_secs(5))?;
        connection.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")?;

        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    fn status(&self) -> Result<DatabaseStatus, String> {
        let connection = self
            .connection
            .lock()
            .map_err(|error| format!("Database lock was poisoned: {error}"))?;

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
}

#[tauri::command]
#[specta::specta]
pub fn database_status(database: State<'_, Database>) -> Result<DatabaseStatus, String> {
    database.status()
}

#[cfg(test)]
mod tests {
    use super::Database;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn opens_sqlite_database_and_reads_status() {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after Unix epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!("nerdhabit-{timestamp}.sqlite3"));

        let database = Database::open(&path).expect("database should open");
        let status = database.status().expect("database status should load");

        assert!(!status.sqlite_version.is_empty());
        assert_eq!(status.schema_version, 0);

        drop(database);
        std::fs::remove_file(&path).expect("temporary database should be removed");
        let _ = std::fs::remove_file(path.with_extension("sqlite3-wal"));
        let _ = std::fs::remove_file(path.with_extension("sqlite3-shm"));
    }
}
