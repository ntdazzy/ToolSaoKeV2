use calamine::{open_workbook_auto, Reader};
use std::path::Path;

use crate::normalize::compact_spaces;

const SYSTEM_REQUIRED: &[&str] = &[
    "凭证日期",
    "凭证字号",
    "摘要",
    "对方科目",
    "金额贷方",
    "金额借方",
];
const BANK_REQUIRED: &[&str] = &[
    "Ngày giao dịch/Transaction date",
    "Số bút toán/Reference number",
];

/// Trả về "system" / "bank" / "unknown".
pub fn detect_excel_file_kind(path: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let path_obj = Path::new(path);
    let ext = path_obj
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    let mut workbook = open_workbook_auto(path_obj).map_err(|e| format!("{e}"))?;
    let sheet_name = workbook
        .sheet_names()
        .first()
        .cloned()
        .ok_or_else(|| "không có sheet nào".to_string())?;
    let range = workbook
        .worksheet_range(&sheet_name)
        .map_err(|e| format!("{e}"))?;

    // .xls thường là file hệ thống — tin Header check xác nhận.
    let scan_rows = if ext == "xls" { 8 } else { 40 };
    let scan_cols = 12;

    let mut found_system = 0usize;
    let mut found_bank = 0usize;

    for (idx, row) in range.rows().enumerate() {
        if idx >= scan_rows {
            break;
        }
        for (col_idx, cell) in row.iter().enumerate() {
            if col_idx >= scan_cols {
                break;
            }
            let text = compact_spaces(&super::cell_to_text(cell));
            for h in SYSTEM_REQUIRED {
                if text == *h {
                    found_system += 1;
                }
            }
            for h in BANK_REQUIRED {
                if text == *h {
                    found_bank += 1;
                }
            }
        }
    }

    if found_bank >= BANK_REQUIRED.len() {
        return Ok("bank".to_string());
    }
    if found_system >= SYSTEM_REQUIRED.len() - 1 {
        // Cho phép thiếu 1 (vì có file thiếu cột "余额" → tha)
        return Ok("system".to_string());
    }
    Ok("unknown".to_string())
}
