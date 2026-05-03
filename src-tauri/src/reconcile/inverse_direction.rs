//! Inverse-direction match — đối soát các giao dịch nội bộ / chuyển TK / đổi tiền
//! mà sao kê và hệ thống ghi NGƯỢC chiều nhau.
//!
//! Tình huống điển hình (xem test 02):
//!   - Sổ tiền mặt ghi "支付/出": tiền mặt giảm → expense
//!   - Sao kê NH ghi income (vì TK NH tăng)
//!   ⇒ Cùng 1 giao dịch vật lý nhưng direction đảo.
//!
//! Cách tiếp cận: sau khi các stage chuẩn chạy xong, nếu 1 sys row + 1 bank row có:
//!   - Cùng số tiền VND tuyệt đối
//!   - Direction NGƯỢC nhau
//!   - Ngày gần (≤ 7 ngày)
//!   - 1-1 unique trong cụm cùng amount (không có đối thủ)
//!   - HOẶC summary chứa keyword nội bộ ("存现金", "结汇", "转", v.v.)
//! → match với rule_code = "inverse_direction".

use std::collections::HashMap;

use chrono::NaiveDate;

use crate::models::{
    BankTransaction, SystemTransaction, MATCH_TYPE_EXACT, STATUS_MATCHED, STATUS_UNMATCHED,
};

use super::Engine;

/// Keyword đánh dấu giao dịch nội bộ (chuyển tiền giữa các tài khoản công ty,
/// nộp/rút tiền mặt, kết hối — những trường hợp direction đảo là bình thường).
///
/// LƯU Ý mở rộng: chỉ thêm keyword khi CHẮC CHẮN nó signal giao dịch nội bộ /
/// chuyển TK / kết hối. Các keyword như "工资" (lương), "支付" (thanh toán) là
/// giao dịch business thường — KHÔNG được thêm (sẽ gây false-positive khi
/// inverse-direction).
const INVERSE_KEYWORDS: &[&str] = &[
    // Tiền mặt
    "存现金", "取现金", "现金", "提现", "提取", "取款", "存款",
    // Forex / kết hối
    "结汇", "购汇", "美金账户", "越南盾账户", "美金", "外汇",
    // Chuyển nội bộ giữa các tài khoản công ty
    "转账", "转入", "转出", "公司转", "内部转", "内部",
    "划款", "划拨", "拨款", "拨付",
    // Hoàn tiền cọc / trả lại tiền (cùng entity, đảo dòng tiền)
    "退货款", "退款", "退回", "退保", "返还",
    // Vay / trả nợ ngân hàng
    "归还", "贷款", "借款", "还款", "利息支出",
];

pub fn match_inverse_direction_pairs(
    _engine: &mut Engine,
    system_rows: &mut [SystemTransaction],
    bank_rows: &mut [BankTransaction],
) -> usize {
    // Group unmatched system by amount (chỉ amount > 0).
    let mut sys_by_amount: HashMap<i64, Vec<usize>> = HashMap::new();
    for (idx, r) in system_rows.iter().enumerate() {
        if r.status == STATUS_UNMATCHED && r.amount > 0 {
            sys_by_amount.entry(r.amount).or_default().push(idx);
        }
    }
    let mut bank_by_amount: HashMap<i64, Vec<usize>> = HashMap::new();
    for (idx, r) in bank_rows.iter().enumerate() {
        if r.status == STATUS_UNMATCHED && r.amount > 0 {
            bank_by_amount.entry(r.amount).or_default().push(idx);
        }
    }

    let mut matched_count = 0usize;

    // Đối với mỗi amount, tìm cặp opposite-direction.
    for (amount, sys_idxs) in sys_by_amount.iter() {
        let bank_idxs = match bank_by_amount.get(amount) {
            Some(v) => v.clone(),
            None => continue,
        };

        // Cụm opposite-direction: sys{income} ↔ bank{expense} HOẶC sys{expense} ↔ bank{income}.
        // Filter cặp có direction NGƯỢC nhau.
        let mut sys_income: Vec<usize> = Vec::new();
        let mut sys_expense: Vec<usize> = Vec::new();
        for &si in sys_idxs {
            if system_rows[si].direction == "income" {
                sys_income.push(si);
            } else {
                sys_expense.push(si);
            }
        }
        let mut bank_income: Vec<usize> = Vec::new();
        let mut bank_expense: Vec<usize> = Vec::new();
        for &bi in &bank_idxs {
            if bank_rows[bi].direction == "income" {
                bank_income.push(bi);
            } else {
                bank_expense.push(bi);
            }
        }

        // Hai cụm opposite: (sys_expense, bank_income) và (sys_income, bank_expense).
        matched_count += try_match_cluster(system_rows, bank_rows, &sys_expense, &bank_income);
        matched_count += try_match_cluster(system_rows, bank_rows, &sys_income, &bank_expense);
    }

    matched_count
}

/// Match 1 cụm opposite-direction. Áp dụng rule:
///   - 1-1 unique + date_gap ≤ 3 → match
///   - Có keyword nội bộ + 1-1 unique + date_gap ≤ 7 → match
///   - Có keyword + 1-N với gap=0 + duy nhất 1 ngày match → match (chuyển nhận đa cặp)
fn try_match_cluster(
    system_rows: &mut [SystemTransaction],
    bank_rows: &mut [BankTransaction],
    sys_idxs: &[usize],
    bank_idxs: &[usize],
) -> usize {
    if sys_idxs.is_empty() || bank_idxs.is_empty() {
        return 0;
    }

    let mut matched = 0usize;
    let mut consumed_bank: std::collections::HashSet<usize> = std::collections::HashSet::new();
    let mut consumed_sys: std::collections::HashSet<usize> = std::collections::HashSet::new();

    // Sắp xếp theo gap nhỏ trước rồi unique trước.
    let mut pairs: Vec<(usize, usize, i64)> = Vec::new();
    for &si in sys_idxs {
        for &bi in bank_idxs {
            let gap = date_gap_days(&system_rows[si], &bank_rows[bi]);
            if gap > 7 {
                continue;
            }
            pairs.push((si, bi, gap));
        }
    }
    // Ưu tiên gap nhỏ.
    pairs.sort_by_key(|&(_, _, g)| g);

    for (si, bi, gap) in pairs {
        if consumed_sys.contains(&si) || consumed_bank.contains(&bi) {
            continue;
        }
        if system_rows[si].status != STATUS_UNMATCHED
            || bank_rows[bi].status != STATUS_UNMATCHED
        {
            continue;
        }

        let has_keyword = sys_has_inverse_keyword(&system_rows[si]);

        // Inverse-direction match cần evidence ngữ nghĩa rõ ràng để tránh false positive
        // với các giao dịch độc lập trùng cờ. Chỉ kích hoạt khi summary hệ thống có
        // keyword nội bộ (存现金/结汇/转/...) — đây là signature của giao dịch
        // chuyển nội bộ / kết hối / cash deposit-withdrawal.
        if !has_keyword {
            continue;
        }

        // Đếm số ứng viên còn lại (chưa consumed) cho cả 2 phía.
        let sys_remaining_for_bank: Vec<usize> = sys_idxs
            .iter()
            .copied()
            .filter(|&s| {
                !consumed_sys.contains(&s)
                    && system_rows[s].status == STATUS_UNMATCHED
                    && date_gap_days(&system_rows[s], &bank_rows[bi]) <= 7
            })
            .collect();
        let bank_remaining_for_sys: Vec<usize> = bank_idxs
            .iter()
            .copied()
            .filter(|&b| {
                !consumed_bank.contains(&b)
                    && bank_rows[b].status == STATUS_UNMATCHED
                    && date_gap_days(&system_rows[si], &bank_rows[b]) <= 7
            })
            .collect();
        let unique_pair = sys_remaining_for_bank.len() == 1 && bank_remaining_for_sys.len() == 1;

        // Có keyword: cho phép gap rộng hơn — chỉ cần ≤ 3 hoặc unique cluster.
        let safe = (gap as i64) <= 3 || unique_pair;

        if safe {
            apply_inverse_pair(&mut system_rows[si], &mut bank_rows[bi], gap, has_keyword);
            consumed_sys.insert(si);
            consumed_bank.insert(bi);
            matched += 1;
        }
    }
    matched
}

fn sys_has_inverse_keyword(sys: &SystemTransaction) -> bool {
    let s = &sys.summary;
    INVERSE_KEYWORDS.iter().any(|kw| s.contains(*kw))
}

fn bank_effective_date(bank_row: &BankTransaction) -> Option<NaiveDate> {
    if let Some(d) = bank_row.transaction_date {
        return Some(d);
    }
    bank_row.requesting_datetime.map(|dt| dt.date())
}

fn date_gap_days(sys: &SystemTransaction, bank: &BankTransaction) -> i64 {
    match (sys.voucher_date, bank_effective_date(bank)) {
        (Some(s), Some(b)) => (s - b).num_days().unsigned_abs() as i64,
        _ => 99,
    }
}

fn apply_inverse_pair(
    sys: &mut SystemTransaction,
    bank: &mut BankTransaction,
    date_gap: i64,
    has_keyword: bool,
) {
    let reasons = vec![
        "Số tiền trùng khớp theo VND".to_string(),
        format!(
            "Khớp ngược chiều — giao dịch nội bộ / chuyển TK / kết hối (sys={}, bank={})",
            sys.direction, bank.direction
        ),
        format!("Lệch ngày: {} ngày", date_gap),
        if has_keyword {
            "Mô tả hệ thống có dấu hiệu chuyển nội bộ (存现金/结汇/转/...)".into()
        } else {
            "1-1 duy nhất trong cụm cùng số tiền + ngược chiều".into()
        },
    ];
    let confidence = if has_keyword && date_gap <= 1 {
        88
    } else if has_keyword {
        80
    } else {
        72
    };
    sys.status = STATUS_MATCHED.to_string();
    bank.status = STATUS_MATCHED.to_string();
    sys.match_type = MATCH_TYPE_EXACT.to_string();
    bank.match_type = MATCH_TYPE_EXACT.to_string();
    sys.rule_code = "inverse_direction".to_string();
    bank.rule_code = "inverse_direction".to_string();
    sys.group_id = None;
    bank.group_id = None;
    sys.group_order = 0;
    bank.group_order = 0;
    sys.review_group_id = None;
    bank.review_group_id = None;
    sys.review_group_order = 0;
    bank.review_group_order = 0;
    sys.confidence = confidence;
    bank.confidence = confidence;
    sys.match_reason = reasons.join("\n");
    bank.match_reason = reasons.join("\n");
    sys.matched_bank_id = Some(bank.row_id.clone());
    bank.matched_system_id = Some(sys.row_id.clone());
    sys.matched_bank_row = Some(bank.excel_row);
    bank.matched_system_row = Some(sys.excel_row);
    sys.review_bank_ids.clear();
    sys.review_bank_rows.clear();
    bank.review_system_ids.clear();
    bank.review_system_rows.clear();
}
