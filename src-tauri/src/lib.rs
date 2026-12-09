mod board;
mod database;
use board::{list_statuses, move_card, remove_status, reorder_group, save_status};

use database::{
    Database, add_subtask, create_project, create_task, database_status, delete_project,
    delete_subtask, delete_task, list_projects, list_tasks, rename_project, set_project_icon,
    set_subtask_completed, set_task_completed, set_task_status, update_task,
};
use tauri::Manager;
use tauri_specta::{Builder, collect_commands};

const BINDINGS_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../src/lib/bindings.ts");

#[cfg(debug_assertions)]
use specta_typescript::Typescript;

fn specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new().commands(collect_commands![
        database_status,
        set_project_icon,
        list_tasks,
        list_statuses,
        save_status,
        remove_status,
        move_card,
        reorder_group,
        list_projects,
        create_task,
        update_task,
        set_task_status,
        set_task_completed,
        delete_task,
        create_project,
        rename_project,
        delete_project,
        add_subtask,
        set_subtask_completed,
        delete_subtask
    ])
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let specta = specta_builder();

    #[cfg(debug_assertions)]
    specta
        .export(Typescript::default(), BINDINGS_PATH)
        .expect("Failed to export Tauri bindings");

    tauri::Builder::default()
        .invoke_handler(specta.invoke_handler())
        .setup(|app| {
            let database_path = app.path().app_data_dir()?.join("nerdhabit.sqlite3");
            app.manage(Database::open(&database_path)?);

            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}

#[cfg(test)]
mod tests {
    use super::{BINDINGS_PATH, specta_builder};
    use specta_typescript::Typescript;

    #[test]
    fn export_bindings() {
        let specta = specta_builder();
        specta
            .export(Typescript::default(), BINDINGS_PATH)
            .expect("Failed to export Tauri bindings");
    }
}
