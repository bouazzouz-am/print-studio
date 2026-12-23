//! Tauri backend for Print Studio.
//!
//! Layer boundaries: `commands` -> `services` -> `core` (pure logic) and
//! `db` (SQLite persistence). Commands stay thin; UI never receives cost or
//! margin fields when the role forbids them.

pub mod bindings;
pub mod commands;
pub mod errors;
pub mod models;
pub mod services;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let specta_builder = bindings::builder();

    tauri::Builder::default()
        .invoke_handler(specta_builder.invoke_handler())
        .setup(|app| {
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
