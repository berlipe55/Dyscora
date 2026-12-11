#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod state;
mod views;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(state::AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::list_drives,
            commands::start_scan,
            commands::cancel_scan,
            commands::get_overview,
            commands::get_children,
            commands::get_breadcrumbs,
            commands::search_nodes,
            commands::find_duplicates,
            commands::cancel_duplicates,
            commands::export_report,
            commands::history_list,
            commands::history_clear,
        ])
        .run(tauri::generate_context!())
        .expect("Dyscora failed to start");
}
