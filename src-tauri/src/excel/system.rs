use calamine::{open_workbook_auto, Reader};
use std::path::Path;

use crate::models::{
    SystemTransaction, DIRECTION_EXPENSE, DIRECTION_INCOME,
};
use crate::normalize::{
    compact_spaces, contains_tax_keywords, extract_reference_prefixes, extract_reference_tokens,
    normalize_text, tokenize,
};

use super::{cell_as_str, cell_to_amount, cell_to_date, cell_to_text};

const SYSTEM_HEADERS_LIMIT: usize = 12;

/// Map từ tên cột chuẩn → index trong file. Vì layout file Trung văn có thể
/// khác nhau (vd. có/không có 登账标志), ta resolve dynamic theo header.
#[derive(Default)]
struct ColMap {
    voucher_date: Option<usize>,
    voucher_number: Option<usize>,
    summary: Option<usize>,
    counterpart_account: Option<usize>,
    amount_debit: Option<usize>,
    amount_credit: Option<usize>,
    balance: Option<usize>,
    data_source: Option<usize>,
}

impl ColMap {
    fn resolve(headers: &[String]) -> Self {
        let mut m = ColMap::default();
        for (idx, h) in headers.iter().enumerate() {
            let h = h.trim();
            // Date
            if matches_any(h, &["凭证日期", "日期", "记帐日期", "记账日期"]) && m.voucher_date.is_none() {
                m.voucher_date = Some(idx);
            }
            // Voucher number (字号)
            else if matches_any(h, &["凭证字号", "凭证编号", "字号", "凭证号"]) && m.voucher_number.is_none() {
                m.voucher_number = Some(idx);
            }
            // Summary (摘要)
            else if matches_any(h, &["摘要", "说明", "备注"]) && m.summary.is_none() {
                m.summary = Some(idx);
            }
            // Counterpart account (对方科目)
            else if matches_any(h, &["对方科目", "对应科目", "对方账户", "对方"]) && m.counterpart_account.is_none() {
                m.counterpart_account = Some(idx);
            }
            // Debit amount (金额借方 / 借方金额 / 借方)
            else if matches_any(h, &["金额借方", "借方金额", "借方"]) && m.amount_debit.is_none() {
                m.amount_debit = Some(idx);
            }
            // Credit amount (金额贷方 / 贷方金额 / 贷方)
            else if matches_any(h, &["金额贷方", "贷方金额", "贷方"]) && m.amount_credit.is_none() {
                m.amount_credit = Some(idx);
            }
            // Balance (余额)
            else if matches_any(h, &["余额", "结余"]) && m.balance.is_none() {
                m.balance = Some(idx);
            }
            // Data source / creator (数据来源 / 制单人 / 录入人)
            else if matches_any(h, &["数据来源", "制单人", "录入人", "操作员"]) && m.data_source.is_none() {
                m.data_source = Some(idx);
            }
        }
        m
    }
}

fn matches_any(s: &str, candidates: &[&str]) -> bool {
    candidates.iter().any(|c| s == *c)
}

/// Đọc file `Hệ Thống.xls` → (headers, rows).
pub fn load_system_transactions(
    path: &str,
) -> Result<(Vec<String>, Vec<SystemTransaction>), Box<dyn std::error::Error + Send + Sync>> {
    let mut workbook = open_workbook_auto(Path::new(path)).map_err(|e| {
        format!(
            "Không mở được file hệ thống ({}). File có thể bị khóa, hỏng, hoặc không phải Excel hợp lệ.",
            e
        )
    })?;
    let sheet_name = workbook
        .sheet_names()
        .first()
        .cloned()
        .ok_or_else(|| "File hệ thống không có sheet nào.".to_string())?;
    let range = workbook
        .worksheet_range(&sheet_name)
        .map_err(|e| format!("Không đọc được sheet '{}' của file hệ thống: {}", sheet_name, e))?;

    if range.is_empty() {
        return Err("File hệ thống rỗng (không có dữ liệu).".into());
    }

    let mut headers: Vec<String> = Vec::new();
    let mut rows: Vec<SystemTransaction> = Vec::new();
    let mut colmap = ColMap::default();

    for (idx, row) in range.rows().enumerate() {
        if idx == 0 {
            for (col_idx, cell) in row.iter().enumerate() {
                if col_idx >= SYSTEM_HEADERS_LIMIT {
                    break;
                }
                headers.push(compact_spaces(&cell_to_text(cell)));
            }
            colmap = ColMap::resolve(&headers);
            log::info!(
                "System col map: date={:?} num={:?} summary={:?} acc={:?} dr={:?} cr={:?} bal={:?} src={:?}",
                colmap.voucher_date,
                colmap.voucher_number,
                colmap.summary,
                colmap.counterpart_account,
                colmap.amount_debit,
                colmap.amount_credit,
                colmap.balance,
                colmap.data_source,
            );

            // Validate cột tối thiểu — phải có 1 trong (date / voucher_number) +
            // ít nhất 1 cột tiền (debit / credit). Các cột khác không bắt buộc.
            let has_anchor = colmap.voucher_date.is_some() || colmap.voucher_number.is_some();
            let has_amount = colmap.amount_debit.is_some() || colmap.amount_credit.is_some();
            if !has_anchor || !has_amount {
                let mut missing = Vec::new();
                if !has_anchor {
                    missing.push("[凭证日期/Ngày kế toán hoặc 凭证字号/Số bút toán]");
                }
                if !has_amount {
                    missing.push("[金额借方/Nợ hoặc 金额贷方/Có]");
                }
                return Err(format!(
                    "File hệ thống thiếu cột bắt buộc: {}. Header tìm thấy: [{}]. \
                     Vui lòng kiểm tra cột header có đúng định dạng không.",
                    missing.join(", "),
                    headers.join(", ")
                )
                .into());
            }
            continue;
        }

        // Skip blank rows.
        let any_filled = row
            .iter()
            .take(SYSTEM_HEADERS_LIMIT)
            .any(|c| !cell_as_str(c).is_empty());
        if !any_filled {
            continue;
        }

        // Helpers truy cập theo colmap; fallback index nếu thiếu header (file lạ).
        let cell_at = |opt: Option<usize>, fallback: usize| -> Option<&calamine::Data> {
            row.get(opt.unwrap_or(fallback))
        };

        // Skip "上期结转" (chuyển từ kỳ trước).
        let summary_cell = cell_at(colmap.summary, 2)
            .map(cell_as_str)
            .unwrap_or_default();
        if summary_cell == "上期结转" {
            continue;
        }

        let voucher_date = cell_at(colmap.voucher_date, 0).and_then(cell_to_date);
        let voucher_number = cell_at(colmap.voucher_number, 1)
            .map(cell_as_str)
            .unwrap_or_default();
        let summary = summary_cell.clone();
        let counterpart_account = cell_at(colmap.counterpart_account, 3)
            .map(cell_as_str)
            .unwrap_or_default();
        let amount_debit = cell_at(colmap.amount_debit, 4)
            .map(cell_to_amount)
            .unwrap_or(0)
            .abs();
        let amount_credit = cell_at(colmap.amount_credit, 5)
            .map(cell_to_amount)
            .unwrap_or(0)
            .abs();
        let balance = cell_at(colmap.balance, 7).and_then(|c| {
            let s = cell_as_str(c);
            if s.is_empty() {
                None
            } else {
                Some(cell_to_amount(c))
            }
        });
        let data_source = cell_at(colmap.data_source, 9)
            .map(cell_as_str)
            .unwrap_or_default();

        // Direction + amount theo convention kế toán Trung (port từ excel_loader.py:120-121):
        //   借方 (col 4 = amount_debit) > 0 và 貸方 (col 5 = amount_credit) == 0 ⇒ income (tiền vào TK)
        //   ngược lại ⇒ expense (tiền ra TK)
        let (direction, amount) = if amount_debit > 0 && amount_credit == 0 {
            (DIRECTION_INCOME.to_string(), amount_debit)
        } else {
            (DIRECTION_EXPENSE.to_string(), amount_credit)
        };

        // Display values.
        let mut display_values: Vec<String> = Vec::with_capacity(SYSTEM_HEADERS_LIMIT);
        for col in 0..SYSTEM_HEADERS_LIMIT {
            let v = row.get(col).map(cell_to_text).unwrap_or_default();
            display_values.push(compact_spaces(&v));
        }

        // Normalized text + tokens + references.
        let combined = format!(
            "{} {} {} {}",
            voucher_number, summary, counterpart_account, data_source
        );
        let normalized_text = normalize_text(&combined);
        let text_tokens = tokenize(&combined);
        let reference_tokens = extract_reference_tokens(&combined);
        let reference_prefixes = extract_reference_prefixes(&reference_tokens);
        let has_tax = contains_tax_keywords(&[&summary, &counterpart_account]);

        let mut tx = SystemTransaction::new_unmatched(
            format!("sys-{}", idx),
            idx + 1, // 1-based excel_row
        );
        tx.display_values = display_values;
        tx.voucher_date = voucher_date;
        tx.voucher_number = voucher_number;
        tx.summary = summary;
        tx.counterpart_account = counterpart_account;
        tx.amount_debit = amount_debit;
        tx.amount_credit = amount_credit;
        tx.direction = direction;
        tx.amount = amount;
        tx.balance = balance;
        tx.data_source = data_source;
        tx.normalized_text = normalized_text;
        tx.text_tokens = text_tokens;
        tx.reference_tokens = reference_tokens;
        tx.reference_prefixes = reference_prefixes;
        tx.has_tax = has_tax;
        rows.push(tx);
    }

    Ok((headers, rows))
}
