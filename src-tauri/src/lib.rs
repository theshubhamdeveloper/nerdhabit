mod database;

use database::{Database, database_status};
use tauri::Manager;
use tauri_specta::{Builder, collect_commands};

const BINDINGS_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../src/lib/bindings.ts");

#[cfg(debug_assertions)]
use specta_typescript::Typescript;

fn specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new().commands(collect_commands![database_status])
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
