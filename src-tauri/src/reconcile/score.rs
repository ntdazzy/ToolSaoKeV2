//! Scoring + Pair candidate building.
//! Áp dụng fix D.7 (reference family soft boost), giữ nguyên signature điểm cũ.

use chrono::{Duration, NaiveDate};
use std::collections::HashMap;

use crate::models::{BankTransaction, SystemTransaction};
use crate::normalize::{find_cross_matches, normalize_text, shared_name_token_count, text_similarity};

use super::{FINAL_STAGE, MINIMUM_MATCH_SCORE};

#[derive(Debug, Clone)]
pub struct PairScore {
    pub score: i32,
    pub reasons: Vec<String>,
    pub date_gap: i32,
    pub date_source: String,
    pub unique_group: bool,
    pub has_reference: bool,
    pub text_score: f64,
    pub mutual_closest: bool,
    /// Phonetic match: tên Trung văn ↔ phiên âm Việt cross-match (D.13).
    pub phonetic_match: bool,
    /// Số bút toán hệ thống xuất hiện trong sao kê (D.14).
    pub voucher_in_bank: bool,
}

pub fn score_pair(
    system_row: &SystemTransaction,
    bank_row: &BankTransaction,
    system_group_size: usize,
    bank_group_size: usize,
) -> PairScore {
    let mut score: i32 = 35;
    let mut reasons: Vec<String> = vec!["Số tiền trùng khớp theo VND".to_string()];

    // Reference token overlap (+40).
    let overlap: Vec<&String> = system_row
        .reference_tokens
        .intersection(&bank_row.reference_tokens)
        .collect();
    let has_reference = !overlap.is_empty();
    if has_reference {
        score += 40;
        let mut sorted: Vec<&String> = overlap.into_iter().collect();
        sorted.sort();
        let joined: Vec<String> = sorted.iter().map(|s| s.to_string()).collect();
        reasons.push(format!("Trùng mã tham chiếu: {}", joined.join(", ")));
    } else {
        // FIX D.7: cùng prefix family (FT-FT, LD-LD…) +10 soft boost.
        let prefix_overlap: Vec<&String> = system_row
            .reference_prefixes
            .intersection(&bank_row.reference_prefixes)
            .collect();
        if !prefix_overlap.is_empty() {
            score += 10;
            let mut sorted: Vec<&String> = prefix_overlap.into_iter().collect();
            sorted.sort();
            let joined: Vec<String> = sorted.iter().map(|s| s.to_string()).collect();
            reasons.push(format!(
                "Cùng họ mã tham chiếu (prefix): {}",
                joined.join(", ")
            ));
        }
    }

    // Tính text_similarity sớm để có context khi cap date_gap (FIX D.8).
    let combined_sys = format!("{} {}", system_row.summary, system_row.counterpart_account);
    let combined_bank = format!(
        "{} {} {}",
        bank_row.description, bank_row.remitter_account_name, bank_row.reference_number
    );
    let text_score = text_similarity(&combined_sys, &combined_bank);
    let unique_group = system_group_size == 1 && bank_group_size == 1;

    // Date gap.
    let (date_gap, date_source) = date_gap_info(system_row, bank_row);
    let gap_label = match date_gap {
        0 => Some("same"),
        1 => Some("near_1"),
        g if g <= 3 => Some("near"),
        g if g <= 7 => Some("acceptable"),
        _ => None,
    };
    let raw_gap_score = match date_gap {
        0 => 24,
        1 => 18,
        g if g <= 3 => 12,
        g if g <= 7 => 6,
        g if g <= 15 => 2,
        _ => 0,
    };
    // FIX D.8: nếu không có reference + text yếu (<0.5) + cụm không unique → cap ngày ở 12
    // để date coincidence không thể tự đẩy 1 cặp lờ mờ vượt MIN_SCORE.
    let gap_score =
        if !has_reference && text_score < 0.5 && !unique_group && raw_gap_score > 12 {
            12
        } else {
            raw_gap_score
        };
    score += gap_score;
    if let Some(level) = gap_label {
        reasons.push(date_reason(&date_source, level).to_string());
    }
    if gap_score < raw_gap_score {
        reasons.push("Điểm ngày bị giới hạn vì thiếu mã tham chiếu và mô tả khớp".into());
    }

    // FIX D.9: nâng floor text_score 0.3 → 0.45 cho cụm không unique.
    // Cụm unique + ngày sát có thể giữ +3 nhỏ để không đánh rớt 1-1 hợp lệ.
    if text_score >= 0.75 {
        score += 18;
        reasons.push("Mô tả đối ứng rất giống nhau".into());
    } else if text_score >= 0.5 {
        score += 12;
        reasons.push("Mô tả đối ứng giống nhau".into());
    } else if text_score >= 0.45 {
        score += 6;
        reasons.push("Mô tả đối ứng có điểm gần nhau".into());
    } else if text_score >= 0.3 && unique_group && date_gap <= 1 {
        score += 3;
        reasons.push("Mô tả tương đối gần (cụm unique + ngày sát)".into());
    }

    // Cùng có VAT/thuế.
    if system_row.has_tax && bank_row.has_tax {
        score += 8;
        reasons.push("Cùng có dấu hiệu VAT/thuế".into());
    }

    // FIX D.13: Phonetic match (中原↔TRUNG NGUYEN, 宏星↔HONG TINH, …).
    // Kiểm tra trên text raw (chưa normalize) để giữ Trung văn. Đây là signal
    // mạnh vì 2 ngôn ngữ khác nhau gặp nhau qua phiên âm = bằng chứng rõ ràng.
    let combined_sys_raw = format!(
        "{} {} {}",
        system_row.summary, system_row.counterpart_account, system_row.voucher_number
    );
    let combined_bank_raw = format!(
        "{} {} {}",
        bank_row.description, bank_row.remitter_account_name, bank_row.reference_number
    );
    let phonetic_hits = find_cross_matches(&combined_sys_raw, &combined_bank_raw);
    let dict_phonetic = !phonetic_hits.is_empty();
    if dict_phonetic {
        score += 12;
        reasons.push(format!(
            "Tên phiên âm khớp: {}",
            phonetic_hits.join(", ")
        ));
    }

    // FIX D.15: auto-detect tên doanh nghiệp Latin chia sẻ giữa sys / bank
    // (xử lý các tên không có trong static dict). Vd. "HUA YANG", "CHI LIEN",
    // "BINH AN", "VUNG PHAT" — nếu xuất hiện ở cả 2 phía với ≥ 2 token chung
    // (sau khi loại stopwords) → bằng chứng đối tác mạnh.
    let sys_norm = normalize_text(&combined_sys_raw);
    let bank_norm = normalize_text(&combined_bank_raw);
    let shared_names = shared_name_token_count(&sys_norm, &bank_norm);
    let auto_name_match = shared_names >= 2;
    if auto_name_match && !dict_phonetic {
        score += 12;
        reasons.push(format!(
            "Tên đối tác trùng tự động ({} token chung)",
            shared_names
        ));
    }
    let phonetic_match = dict_phonetic || auto_name_match;

    // FIX D.14: số bút toán hệ thống xuất hiện trong description / reference của bank.
    // Vd. system "记-0501" → bank.description chứa "0501" → boost.
    // Phải dùng digit-boundary để tránh false-positive "0001" ⊂ "26000000001".
    let voucher_in_bank = if let Some(digits) = extract_voucher_digits(&system_row.voucher_number) {
        if digit_run_present(&combined_bank_raw, &digits) {
            score += 12;
            reasons.push(format!(
                "Số bút toán '{}' xuất hiện trong sao kê",
                digits
            ));
            true
        } else {
            false
        }
    } else {
        false
    };

    if unique_group {
        score += 10;
        reasons.push("Nhóm số tiền này là duy nhất".into());
    }

    // Hint từ kế toán Trung: 收款 / 支付 / 付款 / 利息 / 取现金.
    if system_row.direction == "income" && system_row.summary.contains("收款") {
        score += 4;
    }
    if system_row.direction == "expense" {
        for marker in &["支付", "付款", "利息", "取现金"] {
            if system_row.summary.contains(marker) {
                score += 4;
                break;
            }
        }
    }

    PairScore {
        score,
        reasons,
        date_gap,
        date_source,
        unique_group,
        has_reference,
        text_score,
        mutual_closest: false,
        phonetic_match,
        voucher_in_bank,
    }
}

fn date_reason(source: &str, level: &str) -> &'static str {
    match (source, level) {
        ("reference", "same") => "Ngày theo mã nội bộ trùng ngày",
        ("reference", "near_1") => "Ngày theo mã nội bộ lệch 1 ngày",
        ("reference", "near") => "Ngày theo mã nội bộ gần nhau",
        ("reference", "acceptable") => "Ngày theo mã nội bộ có thể chấp nhận",
        (_, "same") => "Ngày giao dịch trùng ngày",
        (_, "near_1") => "Ngày giao dịch lệch 1 ngày",
        (_, "near") => "Ngày giao dịch gần nhau",
        (_, "acceptable") => "Ngày giao dịch có thể chấp nhận",
        _ => "",
    }
}

pub fn bank_effective_date(bank_row: &BankTransaction) -> Option<NaiveDate> {
    if let Some(d) = bank_row.transaction_date {
        return Some(d);
    }
    bank_row.requesting_datetime.map(|dt| dt.date())
}

fn system_reference_dates(row: &SystemTransaction) -> Vec<NaiveDate> {
    let mut out = Vec::new();
    for token in &row.reference_tokens {
        // SK20260310-0021 → 2026-03-10
        if let Some(rest) = token.strip_prefix("SK") {
            if let Some(date_part) = rest.split('-').next() {
                if date_part.len() == 8 {
                    if let Ok(d) = NaiveDate::parse_from_str(date_part, "%Y%m%d") {
                        out.push(d);
                    }
                }
            }
        }
    }
    out
}

pub fn date_gap_info(
    system_row: &SystemTransaction,
    bank_row: &BankTransaction,
) -> (i32, String) {
    let bank_date = match bank_effective_date(bank_row) {
        Some(d) => d,
        None => return (99, "missing".into()),
    };
    let mut candidates: Vec<(i32, &'static str)> = Vec::new();
    if let Some(vd) = system_row.voucher_date {
        let gap = (vd - bank_date).num_days().unsigned_abs() as i32;
        candidates.push((gap, "voucher"));
    }
    for d in system_reference_dates(system_row) {
        let gap = (d - bank_date).num_days().unsigned_abs() as i32;
        candidates.push((gap, "reference"));
    }
    if candidates.is_empty() {
        return (99, "missing".into());
    }
    // Min by (gap, voucher preference).
    candidates.sort_by_key(|(g, src)| (*g, if *src == "voucher" { 0 } else { 1 }));
    let (g, src) = &candidates[0];
    (*g, (*src).to_string())
}

/// Build candidates với scoring + mutual_closest flag.
pub fn build_stage_candidates(
    system_group: &[SystemTransaction],
    bank_group: &[BankTransaction],
    stage: &str,
) -> (
    HashMap<(String, String), PairScore>,
    HashMap<String, Vec<i32>>,
    HashMap<String, Vec<i32>>,
) {
    let mut pair_scores: HashMap<(String, String), PairScore> = HashMap::new();
    for sys in system_group {
        for bank in bank_group {
            let pair = score_pair(sys, bank, system_group.len(), bank_group.len());
            pair_scores.insert((sys.row_id.clone(), bank.row_id.clone()), pair);
        }
    }

    // Closest date stats.
    let mut sys_closest: HashMap<String, (i32, usize)> = HashMap::new();
    let mut bank_closest: HashMap<String, (i32, usize)> = HashMap::new();
    for ((sid, bid), pair) in &pair_scores {
        let entry_s = sys_closest.entry(sid.clone()).or_insert((pair.date_gap, 0));
        if pair.date_gap < entry_s.0 {
            *entry_s = (pair.date_gap, 1);
        } else if pair.date_gap == entry_s.0 {
            entry_s.1 += 1;
        }
        let entry_b = bank_closest.entry(bid.clone()).or_insert((pair.date_gap, 0));
        if pair.date_gap < entry_b.0 {
            *entry_b = (pair.date_gap, 1);
        } else if pair.date_gap == entry_b.0 {
            entry_b.1 += 1;
        }
    }

    // FIX D.3: dynamic mutual_closest threshold theo cluster size.
    let cluster_size = system_group.len().max(bank_group.len());
    let mc_threshold: i32 = if cluster_size <= 4 { 3 } else { 1 };

    // Mark mutual_closest + boost.
    let keys: Vec<(String, String)> = pair_scores.keys().cloned().collect();
    for key in &keys {
        let pair_mut = pair_scores.get_mut(key).unwrap();
        let s_gap = sys_closest.get(&key.0);
        let b_gap = bank_closest.get(&key.1);
        let is_mc = match (s_gap, b_gap) {
            (Some(sg), Some(bg)) => {
                pair_mut.date_gap <= mc_threshold
                    && pair_mut.date_gap == sg.0
                    && pair_mut.date_gap == bg.0
                    && sg.1 == 1
                    && bg.1 == 1
            }
            _ => false,
        };
        // D.11 đã revert — date asymmetry với count=1 hai chiều là evidence đủ mạnh.
        // Trong dataset Trung-Việt, text similarity hầu như luôn thấp do khác ngôn ngữ
        // nên gate text_score sẽ chặn quá nhiều legit matches. Nếu user gặp false
        // positive, hướng tốt hơn là build phonetic dict (中原↔TRUNG NGUYEN…) chứ
        // không phải gate mutual_closest.
        if is_mc {
            pair_mut.mutual_closest = true;
            pair_mut.score += 8;
            pair_mut.reasons.push("Ngày giao dịch là cặp gần nhất hai chiều".into());
        }
    }

    // Filter theo stage.
    let mut candidate_map: HashMap<(String, String), PairScore> = HashMap::new();
    let mut per_sys: HashMap<String, Vec<i32>> = HashMap::new();
    let mut per_bank: HashMap<String, Vec<i32>> = HashMap::new();
    for (key, pair) in pair_scores {
        if !candidate_allowed_for_stage(&pair, stage) {
            continue;
        }
        per_sys.entry(key.0.clone()).or_default().push(pair.score);
        per_bank.entry(key.1.clone()).or_default().push(pair.score);
        candidate_map.insert(key, pair);
    }
    (candidate_map, per_sys, per_bank)
}

fn candidate_allowed_for_stage(pair: &PairScore, stage: &str) -> bool {
    match stage {
        "reference" => pair.has_reference,
        // FIX D.13/D.14: phonetic match (中原↔TRUNG NGUYEN) hoặc voucher digit
        // ('记-0501' xuất hiện trong bank.description) là evidence đối tác mạnh
        // gần như reference. Stage này chạy strict (allow_review=false) để các
        // cặp này auto-match, kể cả trong cụm n-n.
        "phonetic_voucher" => (pair.phonetic_match || pair.voucher_in_bank) && pair.date_gap <= 7,
        "voucher_unique" => {
            pair.date_gap == 0
                && pair.date_source == "voucher"
                && (pair.unique_group || pair.mutual_closest)
        }
        "derived_unique" => {
            pair.date_gap == 0
                && pair.date_source == "reference"
                && (pair.unique_group || pair.mutual_closest)
        }
        FINAL_STAGE => {
            pair.score >= MINIMUM_MATCH_SCORE
                || pair.date_gap == 0
                || pair.date_gap == 1
                || pair.mutual_closest
                || (pair.unique_group && pair.date_gap <= 7)
        }
        _ => false,
    }
}

/// Priority tuple cho sort/tiebreak. Higher = better.
pub fn pair_priority(pair: &PairScore) -> (i32, i32, i32, i32, i32, i32, i64) {
    (
        if pair.has_reference { 1 } else { 0 },
        if pair.date_gap == 0 { 1 } else { 0 },
        if pair.date_gap <= 1 { 1 } else { 0 },
        if pair.mutual_closest { 1 } else { 0 },
        -pair.date_gap,
        pair.score,
        (pair.text_score * 100.0) as i64,
    )
}

/// Tie score cho recursive solve.
pub fn pair_tie_score(pair: &PairScore) -> i64 {
    let p = pair_priority(pair);
    let mut s: i64 = 0;
    if p.0 == 1 {
        s += 1_000_000;
    }
    if p.1 == 1 {
        s += 100_000;
    }
    if p.2 == 1 {
        s += 10_000;
    }
    if p.3 == 1 {
        s += 1_000;
    }
    s + (200 - pair.date_gap.min(200)) as i64
        + (pair.score.max(0) as i64) * 5
        + (pair.text_score * 100.0) as i64
}

#[allow(dead_code)]
fn _unused_dur() {
    let _ = Duration::days(1);
}

/// Extract chuỗi digit voucher ưu tiên cụm CUỐI cùng (vì voucher format
/// chuẩn là "记-0501", "PT-1865" với trailing serial number).
///
/// Loại trừ các giá trị 4-digit nhìn giống NĂM (1900-2100) để tránh
/// false-positive: vd voucher "记-2025" + bank desc "ngay 2025-12-01"
/// → "2025" trùng nhưng là năm chứ không phải voucher serial.
pub(crate) fn extract_voucher_digits(s: &str) -> Option<String> {
    // Lấy trailing digit run.
    let mut tail = String::new();
    for c in s.chars().rev() {
        if c.is_ascii_digit() {
            tail.insert(0, c);
        } else if !tail.is_empty() {
            break;
        }
    }
    if tail.len() < 3 {
        return None;
    }
    // Nếu là 4-digit nhìn giống year (1900-2100) → bỏ.
    if tail.len() == 4 {
        if let Ok(n) = tail.parse::<i32>() {
            if (1900..=2100).contains(&n) {
                return None;
            }
        }
    }
    Some(tail)
}

/// Kiểm tra `needle` (digit run) xuất hiện trong `haystack` như 1 cụm digit
/// đứng riêng (không nằm giữa các digit khác).
/// `digit_run_present("FT-1001", "1001") = true`
/// `digit_run_present("FT26000000001", "0001") = false`
pub(crate) fn digit_run_present(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    let bytes = haystack.as_bytes();
    let nlen = needle.len();
    let mut start = 0usize;
    while let Some(pos) = haystack[start..].find(needle) {
        let abs = start + pos;
        let prev_ok = abs == 0 || !bytes[abs - 1].is_ascii_digit();
        let end = abs + nlen;
        let next_ok = end == bytes.len() || !bytes[end].is_ascii_digit();
        if prev_ok && next_ok {
            return true;
        }
        start = abs + 1;
    }
    false
}

#[cfg(test)]
mod voucher_tests {
    use super::*;

    #[test]
    fn extract_voucher_digits_typical() {
        assert_eq!(extract_voucher_digits("记-0501"), Some("0501".into()));
        assert_eq!(extract_voucher_digits("记-1865"), Some("1865".into()));
        // No digits → None
        assert_eq!(extract_voucher_digits("abc"), None);
        // Too short → None
        assert_eq!(extract_voucher_digits("记-12"), None);
        // Trailing digits — bỏ phần đầu
        assert_eq!(
            extract_voucher_digits("记-12-34567"),
            Some("34567".into())
        );
        // Year-like (1900-2100) → bỏ tránh false positive
        assert_eq!(extract_voucher_digits("记-2025"), None);
        assert_eq!(extract_voucher_digits("记-2026"), None);
        assert_eq!(extract_voucher_digits("记-1999"), None);
        // 5+ digits năm-like vẫn nhận
        assert_eq!(extract_voucher_digits("记-20250"), Some("20250".into()));
    }

    #[test]
    fn digit_run_boundary_check() {
        // Match khi digit run đứng riêng
        assert!(digit_run_present("FT-1001", "1001"));
        assert!(digit_run_present("phieu 0501 ngay", "0501"));
        assert!(digit_run_present("0501-end", "0501"));
        // KHÔNG match khi digit run nằm giữa digits khác
        assert!(!digit_run_present("FT26000000001", "0001"));
        assert!(!digit_run_present("FT26100A02007488", "0501"));
        assert!(!digit_run_present("12345", "234"));
    }
}
