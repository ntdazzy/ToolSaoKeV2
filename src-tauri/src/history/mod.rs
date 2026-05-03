use rusqlite::{params, Connection};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::models::{HistoryEntry, ReconciliationResult};

#[derive(Clone)]
pub struct HistoryStore {
    inner: Arc<Mutex<Connection>>,
}

impl HistoryStore {
    pub fn new(path: PathBuf) -> Self {
        let conn = Connection::open(&path).expect("open history db");
        Self {
            inner: Arc::new(Mutex::new(conn)),
        }
    }

    pub fn add_result(&self, r: &ReconciliationResult) -> rusqlite::Result<()> {
        let conn = self.inner.lock().unwrap();
        conn.execute(
            "INSERT INTO reconciliation_history(
                scanned_at, system_file, bank_file,
                total_system, total_bank,
                matched_system, review_system, unmatched_system,
                matched_bank, review_bank, unmatched_bank
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                r.scanned_at.to_rfc3339(),
                r.system_file,
                r.bank_file,
                r.summary.total_system as i64,
                r.summary.total_bank as i64,
                r.summary.matched_system as i64,
                r.summary.review_system as i64,
                r.summary.unmatched_system as i64,
                r.summary.matched_bank as i64,
                r.summary.review_bank as i64,
                r.summary.unmatched_bank as i64,
            ],
        )?;
        Ok(())
    }

    pub fn list_recent(&self, limit: usize) -> rusqlite::Result<Vec<HistoryEntry>> {
        let conn = self.inner.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, scanned_at, system_file, bank_file,
                    total_system, total_bank,
                    matched_system, review_system, unmatched_system,
                    matched_bank, review_bank, unmatched_bank
             FROM reconciliation_history
             ORDER BY id DESC LIMIT ?",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(HistoryEntry {
                id: row.get(0)?,
                scanned_at: row.get(1)?,
                system_file: row.get(2)?,
                bank_file: row.get(3)?,
                total_system: row.get(4)?,
                total_bank: row.get(5)?,
                matched_system: row.get(6)?,
                review_system: row.get(7)?,
                unmatched_system: row.get(8)?,
                matched_bank: row.get(9)?,
                review_bank: row.get(10)?,
                unmatched_bank: row.get(11)?,
            })
        })?;
        rows.collect()
    }
}

pub fn init_store(path: &Path) -> rusqlite::Result<()> {
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS reconciliation_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            scanned_at TEXT NOT NULL,
            system_file TEXT NOT NULL,
            bank_file TEXT NOT NULL,
            total_system INTEGER NOT NULL,
            total_bank INTEGER NOT NULL,
            matched_system INTEGER NOT NULL,
            review_system INTEGER NOT NULL,
            unmatched_system INTEGER NOT NULL,
            matched_bank INTEGER NOT NULL,
            review_bank INTEGER NOT NULL,
            unmatched_bank INTEGER NOT NULL
        );",
    )?;
    Ok(())
}
