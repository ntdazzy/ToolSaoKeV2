// Tauri entry — register IPC commands.

pub mod commands;
pub mod excel;
pub mod export;
pub mod history;
pub mod logging;
pub mod models;
pub mod normalize;
pub mod reconcile;

use std::sync::Arc;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            // Khởi tạo SQLite history store ngay khi app start.
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("không lấy được app_data_dir");
            std::fs::create_dir_all(&app_data_dir).ok();
            let db_path = app_data_dir.join("history.db");
            history::init_store(&db_path).expect("không khởi tạo được SQLite history");
            app.manage(history::HistoryStore::new(db_path));

            // File logger (1 file/ngày trong <app_data_dir>/logs/).
            let log_dir = logging::resolve_log_dir(&app_data_dir);
            let log_writer = Arc::new(
                logging::LogWriter::new(log_dir.clone()).expect("không khởi tạo được log writer"),
            );
            // Cài bridge `log::*` → file LogWriter ngay từ đầu để mọi log của
            // backend (parse / reconcile / export) được route vào file.
            logging::install_global_logger(log_writer.clone());
            log::info!("App started, log_dir={}", log_dir.display());
            app.manage(log_writer);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::detect_file_kind,
            commands::run_scan,
            commands::list_history,
            commands::export_grid,
            commands::log_event,
            commands::read_log_day,
            commands::list_log_days,
            commands::open_log_dir,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
