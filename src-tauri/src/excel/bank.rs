use calamine::{open_workbook_auto, Reader};
use std::path::Path;

use crate::models::{
    BankMetadata, BankTransaction, DIRECTION_EXPENSE, DIRECTION_INCOME,
};
use crate::normalize::{
    compact_spaces, contains_tax_keywords, extract_reference_prefixes, extract_reference_tokens,
    normalize_text, parse_date, parse_vnd_int, tokenize,
};

use super::{cell_as_str, cell_to_amount, cell_to_date, cell_to_datetime, cell_to_text};

const BANK_COLS: usize = 12;
const BANK_HEADER_KEYWORDS: &[&str] = &[
    "Ngày giao dịch/Transaction date",
    "Số bút toán/Reference number",
];
const FOOTER_MARKERS: &[&str] = &[
    "this paper is printed by techcombank electronic banking",
    "phiếu này được in từ hệ thống ngân hàng điện tử",
];

pub fn load_bank_transactions(
    path: &str,
) -> Result<
    (Vec<String>, Vec<BankTransaction>, BankMetadata),
    Box<dyn std::error::Error + Send + Sync>,
> {
    let mut workbook = open_workbook_auto(Path::new(path)).map_err(|e| {
        format!(
            "Không mở được file sao kê ({}). File có thể bị khóa, hỏng, hoặc không phải Excel hợp lệ.",
            e
        )
    })?;
    let sheet_name = workbook
        .sheet_names()
        .first()
        .cloned()
        .ok_or_else(|| "File sao kê không có sheet nào.".to_string())?;
    let range = workbook
        .worksheet_range(&sheet_name)
        .map_err(|e| format!("Không đọc được sheet '{}' của file sao kê: {}", sheet_name, e))?;

    if range.is_empty() {
        return Err("File sao kê rỗng (không có dữ liệu).".into());
    }

    let all_rows: Vec<Vec<calamine::Data>> = range.rows().map(|r| r.to_vec()).collect();

    // Locate header row.
    let header_row_idx = locate_header_row(&all_rows).ok_or_else(|| {
        format!(
            "Không tìm thấy header row trong file sao kê. Cần các cột: '{}'. \
             Hãy kiểm tra file có đúng định dạng sao kê Techcombank không, \
             hoặc thử file template chuẩn.",
            BANK_HEADER_KEYWORDS.join("' và '")
        )
    })?;

    // Parse metadata từ các hàng trên header.
    let metadata = parse_metadata(&all_rows, header_row_idx);

    // Headers.
    let mut headers: Vec<String> = Vec::with_capacity(BANK_COLS);
    for col in 0..BANK_COLS {
        let val = all_rows
            .get(header_row_idx)
            .and_then(|r| r.get(col))
            .map(cell_to_text)
            .unwrap_or_default();
        headers.push(compact_spaces(&val));
    }

    // Data rows.
    let mut rows: Vec<BankTransaction> = Vec::new();
    for (offset, row) in all_rows.iter().enumerate().skip(header_row_idx + 1) {
        // Footer detection.
        let combined: String = row
            .iter()
            .take(BANK_COLS)
            .map(|c| cell_as_str(c).to_lowercase())
            .collect::<Vec<_>>()
            .join(" ");
        if FOOTER_MARKERS.iter().any(|m| combined.contains(m)) {
            break;
        }

        // Blank row → skip.
        let any_filled = row
            .iter()
            .take(BANK_COLS)
            .any(|c| !cell_as_str(c).is_empty());
        if !any_filled {
            continue;
        }

        let requesting_datetime = row.get(0).and_then(cell_to_datetime);
        let transaction_date = row.get(1).and_then(cell_to_date);
        let reference_number = row.get(2).map(cell_as_str).unwrap_or_default();
        let remitter_bank = row.get(3).map(cell_as_str).unwrap_or_default();
        let remitter_account_number = row.get(4).map(cell_as_str).unwrap_or_default();
        let remitter_account_name = row.get(5).map(cell_as_str).unwrap_or_default();
        let description = row.get(6).map(cell_as_str).unwrap_or_default();
        let debit = row.get(7).map(cell_to_amount).unwrap_or(0);
        let credit = row.get(8).map(cell_to_amount).unwrap_or(0);
        let fee = row.get(9).map(cell_to_amount).unwrap_or(0);
        let vat = row.get(10).map(cell_to_amount).unwrap_or(0);
        let running_balance = row.get(11).and_then(|c| {
            let s = cell_as_str(c);
            if s.is_empty() {
                None
            } else {
                Some(cell_to_amount(c))
            }
        });

        // Direction logic theo Python excel_loader.py:209-210:
        //   credit > 0 ⇒ income, amount = credit
        //   credit <= 0 ⇒ expense, amount = |debit| + |fee| + |vat|
        let credit_abs = credit.abs();
        let debit_abs = debit.abs();
        let fee_abs = fee.abs();
        let vat_abs = vat.abs();

        let (direction, amount) = if credit > 0 {
            (DIRECTION_INCOME.to_string(), credit_abs)
        } else {
            (DIRECTION_EXPENSE.to_string(), debit_abs + fee_abs + vat_abs)
        };

        let mut display_values = Vec::with_capacity(BANK_COLS);
        for col in 0..BANK_COLS {
            let v = row.get(col).map(cell_to_text).unwrap_or_default();
            display_values.push(compact_spaces(&v));
        }

        let combined_text = format!(
            "{} {} {} {} {}",
            reference_number,
            remitter_bank,
            remitter_account_number,
            remitter_account_name,
            description
        );
        let normalized_text = normalize_text(&combined_text);
        let text_tokens = tokenize(&combined_text);
        let reference_tokens = extract_reference_tokens(&combined_text);
        let reference_prefixes = extract_reference_prefixes(&reference_tokens);
        let has_tax = contains_tax_keywords(&[&description, &remitter_account_name]) || vat_abs > 0;

        let mut tx = BankTransaction::new_unmatched(
            format!("bank-{}", offset),
            offset + 1, // 1-based
        );
        tx.display_values = display_values;
        tx.requesting_datetime = requesting_datetime;
        tx.transaction_date = transaction_date;
        tx.reference_number = reference_number;
        tx.remitter_bank = remitter_bank;
        tx.remitter_account_number = remitter_account_number;
        tx.remitter_account_name = remitter_account_name;
        tx.description = description;
        tx.debit = debit_abs;
        tx.credit = credit_abs;
        tx.fee = fee_abs;
        tx.vat = vat_abs;
        tx.amount = amount;
        tx.direction = direction;
        tx.running_balance = running_balance;
        tx.normalized_text = normalized_text;
        tx.text_tokens = text_tokens;
        tx.reference_tokens = reference_tokens;
        tx.reference_prefixes = reference_prefixes;
        tx.has_tax = has_tax;
        rows.push(tx);
    }

    Ok((headers, rows, metadata))
}

fn locate_header_row(rows: &[Vec<calamine::Data>]) -> Option<usize> {
    for (idx, row) in rows.iter().enumerate().take(40) {
        let mut hits = 0usize;
        for cell in row.iter().take(BANK_COLS) {
            let text = compact_spaces(&cell_to_text(cell));
            for kw in BANK_HEADER_KEYWORDS {
                if text == *kw {
                    hits += 1;
                }
            }
        }
        if hits >= BANK_HEADER_KEYWORDS.len() {
            return Some(idx);
        }
    }
    None
}

/// Parse metadata theo đúng layout Techcombank — port label-map từ Python excel_loader._parse_bank_metadata.
fn parse_metadata(rows: &[Vec<calamine::Data>], header_row_idx: usize) -> BankMetadata {
    use once_cell::sync::Lazy;
    use regex::Regex;

    let mut md = BankMetadata::default();

    // Labels khớp chính xác với layout sao kê Techcombank (port từ Python).
    // (label, field setter, is_number)
    enum Field {
        AccountNumber,
        AccountName,
        Currency,
        AccountType,
        OpeningBalance,
        ClosingBalance,
        TotalDebits,
        TotalCredits,
        TotalFees,
        TotalVat,
    }
    let label_map: &[(&str, Field)] = &[
        ("Số tài khoản/Account number", Field::AccountNumber),
        ("Tên tài khoản/Account name", Field::AccountName),
        ("Loại tiền/Currency", Field::Currency),
        ("Loại tài khoản/Account type", Field::AccountType),
        ("Số dư đầu ngày/Opening balance", Field::OpeningBalance),
        ("Số dư cuối ngày/ Closing balance", Field::ClosingBalance),
        ("Tổng ghi nợ/ Total debits", Field::TotalDebits),
        ("Tổng ghi có/ Total credits", Field::TotalCredits),
        ("Tổng phí/ Total fees", Field::TotalFees),
        ("Tổng VAT/ Total VAT", Field::TotalVat),
    ];

    let row0 = rows.first().and_then(|r| r.first()).map(cell_as_str).unwrap_or_default();
    let row1 = rows.get(1).and_then(|r| r.first()).map(cell_as_str).unwrap_or_default();
    let row2 = rows.get(2).and_then(|r| r.first()).map(cell_as_str).unwrap_or_default();
    md.bank_name_vi = compact_spaces(&row0);
    md.bank_name_en = compact_spaces(&row1);

    // Tax code: "MST/Tax code: 0100230800"
    static TAX_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)MST/Tax code:\s*(.+)$").unwrap());
    if let Some(cap) = TAX_RE.captures(&row2) {
        md.tax_code = compact_spaces(&cap[1]);
    }

    // Period line (row index 4): "From YYYY-MM-DD ... To YYYY-MM-DD"
    if let Some(row4) = rows.get(4) {
        let line: String = row4
            .iter()
            .map(cell_as_str)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        static PERIOD_RE: Lazy<Regex> = Lazy::new(|| {
            Regex::new(r"(?i)From\s+(\d{4}-\d{2}-\d{2}).*?To\s+(\d{4}-\d{2}-\d{2})").unwrap()
        });
        if let Some(cap) = PERIOD_RE.captures(&line) {
            md.from_date = parse_date(&cap[1]);
            md.to_date = parse_date(&cap[2]);
        }
    }

    // Quét hàng trên header_row để khớp label → giá trị (next non-empty cell).
    let scan_until = header_row_idx.min(rows.len()).min(20);
    for row in rows.iter().take(scan_until) {
        let cleaned: Vec<String> = row.iter().map(|c| compact_spaces(&cell_as_str(c))).collect();
        for (idx, cell) in cleaned.iter().enumerate() {
            for (label, field) in label_map {
                if cell == label {
                    if let Some(value) = next_non_empty(&cleaned, idx + 1) {
                        match field {
                            Field::AccountNumber => md.account_number = value,
                            Field::AccountName => md.account_name = value,
                            Field::Currency => md.currency = value,
                            Field::AccountType => md.account_type = value,
                            Field::OpeningBalance => {
                                md.opening_balance = Some(parse_vnd_int(&value))
                            }
                            Field::ClosingBalance => {
                                md.closing_balance = Some(parse_vnd_int(&value))
                            }
                            Field::TotalDebits => md.total_debits = Some(parse_vnd_int(&value)),
                            Field::TotalCredits => md.total_credits = Some(parse_vnd_int(&value)),
                            Field::TotalFees => md.total_fees = Some(parse_vnd_int(&value)),
                            Field::TotalVat => md.total_vat = Some(parse_vnd_int(&value)),
                        }
                    }
                    break;
                }
            }
        }
    }

    if md.currency.is_empty() {
        md.currency = "VND".to_string();
    }
    md
}

fn next_non_empty(values: &[String], start: usize) -> Option<String> {
    values
        .iter()
        .skip(start)
        .find(|v| !v.is_empty())
        .cloned()
}
