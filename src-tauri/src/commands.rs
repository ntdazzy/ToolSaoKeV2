use crate::history::HistoryStore;
use crate::logging::{LogEntry, LogWriter};
use crate::models::{HistoryEntry, ReconciliationResult};
use std::sync::Arc;
use tauri::State;

/// Phân biệt file: "system" / "bank" / "unknown".
#[tauri::command]
pub async fn detect_file_kind(path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::excel::detect_excel_file_kind(&path).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("join error: {e}"))?
}

/// Chạy đối soát chính. Off-main-thread. Thông báo lỗi tiếng Việt thân thiện.
#[tauri::command]
pub async fn run_scan(
    system_path: String,
    bank_path: String,
    store: State<'_, HistoryStore>,
    log: State<'_, Arc<LogWriter>>,
) -> Result<ReconciliationResult, String> {
    let store = store.inner().clone();
    let log = log.inner().clone();
    let log_for_err = log.clone();

    let result = tauri::async_runtime::spawn_blocking(move || -> Result<ReconciliationResult, String> {
        let res = crate::reconcile::run(&system_path, &bank_path).map_err(|e| {
            let msg = e.to_string();
            let _ = log.append("ERROR", "reconcile::run failed", Some(&msg));
            msg
        })?;
        if let Err(e) = store.add_result(&res) {
            // Lỗi lưu history không nên chặn kết quả — chỉ log warning.
            let _ = log.append(
                "WARN",
                "history.add_result failed (kết quả vẫn trả về cho UI)",
                Some(&e.to_string()),
            );
        }
        Ok(res)
    })
    .await
    .map_err(|e| {
        let msg = format!("Worker thread crash: {e}");
        let _ = log_for_err.append("ERROR", "run_scan join error", Some(&msg));
        msg
    })??;
    Ok(result)
}

/// Lấy N lần scan gần nhất.
#[tauri::command]
pub async fn list_history(
    limit: u32,
    store: State<'_, HistoryStore>,
) -> Result<Vec<HistoryEntry>, String> {
    store.list_recent(limit as usize).map_err(|e| e.to_string())
}

/// Xuất grid sang Excel.
#[derive(serde::Deserialize)]
pub struct ExportRow {
    pub display_values: Vec<String>,
    pub status: String,
}

#[tauri::command]
pub async fn export_grid(
    headers: Vec<String>,
    rows: Vec<ExportRow>,
    output_path: String,
    highlight_unmatched: bool,
    sheet_name: Option<String>,
    attached_statement_path: Option<String>,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::export::export_grid(
            &headers,
            &rows,
            &output_path,
            highlight_unmatched,
            sheet_name.as_deref().unwrap_or("HeThong_Xuat"),
            attached_statement_path.as_deref(),
        )
        .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("join error: {e}"))?
}

/* ================== LOG COMMANDS ================== */

/// Ghi 1 event log từ FE.
#[tauri::command]
pub fn log_event(
    level: String,
    message: String,
    data: Option<String>,
    writer: State<'_, Arc<LogWriter>>,
) -> Result<(), String> {
    writer
        .append(&level, &message, data.as_deref())
        .map_err(|e| e.to_string())
}

/// Đọc log của 1 ngày (yyyymmdd). Truyền chuỗi rỗng → today.
#[tauri::command]
pub fn read_log_day(
    ymd: String,
    writer: State<'_, Arc<LogWriter>>,
) -> Result<Vec<LogEntry>, String> {
    let day = if ymd.is_empty() {
        crate::logging::today_ymd()
    } else {
        ymd
    };
    writer.read_day(&day).map_err(|e| e.to_string())
}

/// Liệt kê các ngày có log.
#[tauri::command]
pub fn list_log_days(writer: State<'_, Arc<LogWriter>>) -> Result<Vec<String>, String> {
    writer
        .list_log_files()
        .map(|v| v.into_iter().map(|(d, _)| d).collect())
        .map_err(|e| e.to_string())
}

/// Mở thư mục log bằng OS file manager (cross-platform).
#[tauri::command]
pub async fn open_log_dir(
    writer: State<'_, Arc<LogWriter>>,
) -> Result<String, String> {
    let path = writer.log_dir.clone();
    // Đảm bảo thư mục tồn tại trước khi mở (lần đầu chưa có log).
    std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    let path_str = path.to_string_lossy().to_string();
    open_in_file_manager(&path_str).map_err(|e| e.to_string())?;
    Ok(path_str)
}

/// Mở 1 path bằng OS native file manager (Finder/Explorer/xdg-open).
fn open_in_file_manager(path: &str) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg(path).spawn()?;
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer").arg(path).spawn()?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open").arg(path).spawn()?;
    }
    Ok(())
}
