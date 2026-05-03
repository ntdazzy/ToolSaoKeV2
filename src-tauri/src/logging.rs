//! Logging — file log mỗi ngày tại `<app_data_dir>/logs/log-yyyymmdd.log`.
//! Mỗi event là 1 dòng JSON với timestamp + level + message + optional data.
//!
//! Custom `log::Log` implementation `AppLogger` route TOÀN BỘ `log::info!` /
//! `log::debug!` / `log::error!` từ mọi module backend → file. Bằng cách này,
//! một mình LogViewer trên FE đủ để debug toàn bộ pipeline (parse / dò / export).

use chrono::{Datelike, Local, Timelike};
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LogEntry {
    pub timestamp: String,
    pub level: String,
    pub message: String,
    pub data: Option<String>,
    /// Module path nguồn của log (vd. "tool_saoke_v2_lib::reconcile::mod")
    #[serde(default)]
    pub source: Option<String>,
}

pub struct LogWriter {
    pub log_dir: PathBuf,
    file: Mutex<Option<(String, File)>>, // (yyyymmdd, handle)
}

impl LogWriter {
    pub fn new(log_dir: PathBuf) -> std::io::Result<Self> {
        std::fs::create_dir_all(&log_dir)?;
        Ok(Self {
            log_dir,
            file: Mutex::new(None),
        })
    }

    /// Append 1 entry vào file của ngày hiện tại.
    pub fn append(&self, level: &str, message: &str, data: Option<&str>) -> std::io::Result<()> {
        self.append_full(level, message, data, None)
    }

    pub fn append_full(
        &self,
        level: &str,
        message: &str,
        data: Option<&str>,
        source: Option<&str>,
    ) -> std::io::Result<()> {
        let now = Local::now();
        let ymd = format!(
            "{:04}{:02}{:02}",
            now.year(),
            now.month(),
            now.day()
        );
        let ts = format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03}",
            now.year(),
            now.month(),
            now.day(),
            now.hour(),
            now.minute(),
            now.second(),
            now.timestamp_subsec_millis()
        );

        let entry = LogEntry {
            timestamp: ts,
            level: level.to_string(),
            message: message.to_string(),
            data: data.map(String::from),
            source: source.map(String::from),
        };
        let line = serde_json::to_string(&entry).unwrap_or_else(|_| "{}".to_string());

        let mut guard = self.file.lock().map_err(|_| {
            std::io::Error::new(std::io::ErrorKind::Other, "log mutex poisoned")
        })?;
        let need_open = match guard.as_ref() {
            Some((day, _)) => day != &ymd,
            None => true,
        };
        if need_open {
            let path = self.log_dir.join(format!("log-{ymd}.log"));
            let f = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)?;
            *guard = Some((ymd.clone(), f));
        }
        if let Some((_, f)) = guard.as_mut() {
            writeln!(f, "{line}")?;
            f.flush()?;
        }
        Ok(())
    }

    /// Đọc toàn bộ entries của 1 ngày (yyyymmdd). Nếu file không tồn tại → vec rỗng.
    pub fn read_day(&self, ymd: &str) -> std::io::Result<Vec<LogEntry>> {
        let path = self.log_dir.join(format!("log-{ymd}.log"));
        if !path.exists() {
            return Ok(Vec::new());
        }
        let f = File::open(path)?;
        let r = BufReader::new(f);
        let mut out = Vec::new();
        for line in r.lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            if let Ok(e) = serde_json::from_str::<LogEntry>(&line) {
                out.push(e);
            } else {
                out.push(LogEntry {
                    timestamp: "".into(),
                    level: "INFO".into(),
                    message: line,
                    data: None,
                    source: None,
                });
            }
        }
        Ok(out)
    }

    /// Liệt kê tất cả file log có trong dir. Return list (yyyymmdd, full_path).
    pub fn list_log_files(&self) -> std::io::Result<Vec<(String, PathBuf)>> {
        let mut out = Vec::new();
        if !self.log_dir.exists() {
            return Ok(out);
        }
        for entry in std::fs::read_dir(&self.log_dir)? {
            let entry = entry?;
            let path = entry.path();
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if let Some(rest) = name.strip_prefix("log-") {
                    if let Some(ymd) = rest.strip_suffix(".log") {
                        if ymd.len() == 8 && ymd.chars().all(|c| c.is_ascii_digit()) {
                            out.push((ymd.to_string(), path));
                        }
                    }
                }
            }
        }
        out.sort_by(|a, b| b.0.cmp(&a.0));
        Ok(out)
    }
}

pub fn today_ymd() -> String {
    let n = Local::now();
    format!("{:04}{:02}{:02}", n.year(), n.month(), n.day())
}

pub fn resolve_log_dir(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("logs")
}

/* ============================================================
 * AppLogger — bridge log::Log facade → LogWriter file
 * ============================================================ */

struct AppLogger {
    writer: Arc<LogWriter>,
    /// Min level cho file log (typically Debug)
    file_level: log::LevelFilter,
    /// Min level cho stderr (typically Info)
    console_level: log::LevelFilter,
}

impl log::Log for AppLogger {
    fn enabled(&self, m: &log::Metadata) -> bool {
        // Để max permissive, log() filter sau.
        m.level() <= log::Level::Trace
    }

    fn log(&self, record: &log::Record) {
        let lvl = record.level();
        let lvl_filter: log::LevelFilter = lvl.to_level_filter();

        let msg = format!("{}", record.args());
        let target = record.target().to_string();

        // Console (stderr) — như env_logger
        if lvl_filter <= self.console_level {
            eprintln!("[{}] {}: {}", lvl, target, msg);
        }
        // File — best-effort, không panic nếu fail
        if lvl_filter <= self.file_level {
            let _ = self
                .writer
                .append_full(lvl.as_str(), &msg, None, Some(&target));
        }
    }

    fn flush(&self) {}
}

/// Cài đặt logger global — gọi 1 lần trong setup(). Nếu fail thì in stderr,
/// app vẫn chạy được nhưng không log file.
pub fn install_global_logger(writer: Arc<LogWriter>) {
    // Đọc env RUST_LOG để override level (vd. `RUST_LOG=debug`).
    let env_level = std::env::var("RUST_LOG")
        .ok()
        .and_then(|s| s.parse::<log::LevelFilter>().ok())
        .unwrap_or(log::LevelFilter::Info);

    let logger = AppLogger {
        writer,
        // File ghi tất cả ≥ Debug để có trace chi tiết khi debug.
        file_level: log::LevelFilter::Debug,
        // Console hiển thị theo RUST_LOG (default Info để đỡ rối stdout).
        console_level: env_level,
    };
    if let Err(e) = log::set_boxed_logger(Box::new(logger)) {
        eprintln!("Không cài đặt được global logger: {e}");
        return;
    }
    log::set_max_level(log::LevelFilter::Debug);
}
