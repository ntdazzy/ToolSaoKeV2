//! Engine đối soát — orchestrator của 7 cycle.
//!
//! Quy tắc bất di bất dịch (giữ tuyệt đối):
//! 1. Sao kê là nguồn chuẩn — review > matched sai
//! 2. n-n không bao giờ auto-match
//! 3. Cùng direction + amount = điều kiện cứng
//! 4. Reference token trùng = bằng chứng mạnh nhất (+40 điểm)
//! 5. Ngưỡng cứng: MIN_SCORE=50, GREEN=82, SAFETY_GAP=12

mod composite_split;
mod inverse_direction;
mod pairing;
mod review_group;
mod score;
mod status;
mod tax_aggregate;

pub use score::PairScore;

use chrono::Utc;
use std::collections::{BTreeSet, HashMap};

use crate::excel::{load_bank_transactions, load_system_transactions};
use crate::models::{
    BankTransaction, ReconciliationResult, ReconciliationSummary, SystemTransaction,
    DIRECTION_EXPENSE, DIRECTION_INCOME, MATCH_TYPE_EXACT, MATCH_TYPE_NONE, STATUS_MATCHED,
    STATUS_REVIEW, STATUS_UNMATCHED,
};

pub const MINIMUM_MATCH_SCORE: i32 = 50;
pub const GREEN_THRESHOLD: i32 = 82;
pub const SAFETY_GAP: i32 = 12;
pub const STRICT_STAGES: &[&str] = &[
    "reference",
    "phonetic_voucher",
    "voucher_unique",
    "derived_unique",
];
pub const FINAL_STAGE: &str = "scored";

pub struct Engine {
    pub group_sequence: u32,
}

impl Engine {
    pub fn new() -> Self {
        Self { group_sequence: 0 }
    }

    pub fn next_group_id(&mut self, prefix: &str) -> String {
        self.group_sequence += 1;
        format!("{}-{:04}", prefix.to_uppercase(), self.group_sequence)
    }
}

pub fn run(
    system_path: &str,
    bank_path: &str,
) -> Result<ReconciliationResult, Box<dyn std::error::Error + Send + Sync>> {
    let t_start = std::time::Instant::now();
    log::info!("=== BẮT ĐẦU DÒ ===");
    log::info!("System file: {}", system_path);
    log::info!("Bank file:   {}", bank_path);

    let t0 = std::time::Instant::now();
    let (system_headers, mut system_rows) = load_system_transactions(system_path)?;
    log::info!(
        "Parse system OK: {} rows, {} cột header, {}ms",
        system_rows.len(),
        system_headers.len(),
        t0.elapsed().as_millis()
    );

    let t0 = std::time::Instant::now();
    let (bank_headers, mut bank_rows, metadata) = load_bank_transactions(bank_path)?;
    log::info!(
        "Parse bank OK: {} rows, {} cột header, {}ms",
        bank_rows.len(),
        bank_headers.len(),
        t0.elapsed().as_millis()
    );
    log::info!(
        "Bank metadata: tk={} tên={} kỳ={:?}→{:?} sd_dau={:?} sd_cuoi={:?}",
        metadata.account_number,
        metadata.account_name,
        metadata.from_date,
        metadata.to_date,
        metadata.opening_balance,
        metadata.closing_balance,
    );

    let mut engine = Engine::new();
    let t0 = std::time::Instant::now();
    run_matching_cycles(&mut engine, &mut system_rows, &mut bank_rows);
    log::info!("Matching cycles xong: {}ms", t0.elapsed().as_millis());

    let summary = build_summary(&system_rows, &bank_rows);
    log::info!(
        "=== KẾT QUẢ ===  Sys: {}/{} match · {} review · {} unmatched | Bank: {}/{} match · {} review · {} unmatched",
        summary.matched_system,
        summary.total_system,
        summary.review_system,
        summary.unmatched_system,
        summary.matched_bank,
        summary.total_bank,
        summary.review_bank,
        summary.unmatched_bank,
    );

    // Diagnostic: log chi tiết lý do unmatched/review (giúp debug "đáng lẽ phải khớp").
    log_unmatched_diagnostics(&system_rows, &bank_rows);

    log::info!("Tổng thời gian dò: {}ms", t_start.elapsed().as_millis());

    Ok(ReconciliationResult {
        scanned_at: Utc::now(),
        system_file: system_path.to_string(),
        bank_file: bank_path.to_string(),
        system_headers,
        bank_headers,
        system_rows,
        bank_rows,
        metadata,
        summary,
    })
}

/// Cho mỗi system row UNMATCHED có amount > 0, log top 3 ứng viên bank
/// (cùng amount + direction nếu có, hoặc opposite direction) để user biết
/// vì sao thuật toán không match được. Cap 50 dòng để tránh log spam.
fn log_unmatched_diagnostics(
    system_rows: &[SystemTransaction],
    bank_rows: &[BankTransaction],
) {
    let unmatched_sys: Vec<&SystemTransaction> = system_rows
        .iter()
        .filter(|r| r.status == STATUS_UNMATCHED && r.amount > 0)
        .collect();
    let unmatched_bank: Vec<&BankTransaction> = bank_rows
        .iter()
        .filter(|r| r.status == STATUS_UNMATCHED && r.amount > 0)
        .collect();

    if unmatched_sys.is_empty() && unmatched_bank.is_empty() {
        log::info!("Diagnostic: KHÔNG có row UNMATCHED — match đầy đủ.");
        return;
    }

    log::info!(
        "Diagnostic UNMATCHED: sys={} bank={}",
        unmatched_sys.len(),
        unmatched_bank.len()
    );

    let cap = 50;
    for (i, s) in unmatched_sys.iter().take(cap).enumerate() {
        // Cùng amount + cùng direction
        let mut nearest: Vec<(i64, &BankTransaction)> = Vec::new();
        let mut opp_dir_count = 0usize;
        for b in bank_rows.iter() {
            if b.amount == s.amount {
                if b.direction == s.direction {
                    let gap = match (s.voucher_date, b.transaction_date) {
                        (Some(a), Some(c)) => (a - c).num_days().abs(),
                        _ => 999,
                    };
                    nearest.push((gap, b));
                } else {
                    opp_dir_count += 1;
                }
            }
        }
        nearest.sort_by_key(|(g, _)| *g);
        let top = nearest
            .iter()
            .take(3)
            .map(|(g, b)| {
                format!(
                    "bank#{}({}, gap={}d, {})",
                    b.excel_row,
                    b.status,
                    g,
                    b.transaction_date
                        .map(|d| d.to_string())
                        .unwrap_or_else(|| "no-date".into())
                )
            })
            .collect::<Vec<_>>()
            .join(" | ");

        log::info!(
            "DIAG sys#{} amt={} {} {} '{}' → same-dir-cands: {}{}",
            s.excel_row,
            s.amount,
            s.direction,
            s.voucher_date.map(|d| d.to_string()).unwrap_or_default(),
            truncate(&s.summary, 40),
            if top.is_empty() { "(không có)".to_string() } else { top },
            if opp_dir_count > 0 {
                format!(
                    " [+{} bank ngược chiều — có thể là chuyển nội bộ]",
                    opp_dir_count
                )
            } else {
                String::new()
            }
        );
        if i + 1 == cap && unmatched_sys.len() > cap {
            log::info!(
                "Diagnostic: chỉ log {} dòng đầu ({} còn lại)",
                cap,
                unmatched_sys.len() - cap
            );
        }
    }

    // Bank unmatched: log top 20 với sys candidates
    for b in unmatched_bank.iter().take(20) {
        let mut nearest: Vec<(i64, &SystemTransaction)> = Vec::new();
        for s in system_rows.iter() {
            if s.amount == b.amount && s.direction == b.direction {
                let gap = match (s.voucher_date, b.transaction_date) {
                    (Some(a), Some(c)) => (a - c).num_days().abs(),
                    _ => 999,
                };
                nearest.push((gap, s));
            }
        }
        nearest.sort_by_key(|(g, _)| *g);
        let top = nearest
            .iter()
            .take(3)
            .map(|(g, s)| format!("sys#{}({}, gap={}d)", s.excel_row, s.status, g))
            .collect::<Vec<_>>()
            .join(" | ");
        log::info!(
            "DIAG bank#{} amt={} {} {} '{}' → same-dir sys-cands: {}",
            b.excel_row,
            b.amount,
            b.direction,
            b.transaction_date.map(|d| d.to_string()).unwrap_or_default(),
            truncate(&b.description, 40),
            if top.is_empty() { "(không có)".to_string() } else { top }
        );
    }
}

fn truncate(s: &str, n: usize) -> String {
    let cleaned = s.replace('\n', " ");
    if cleaned.chars().count() <= n {
        cleaned
    } else {
        let mut out: String = cleaned.chars().take(n).collect();
        out.push('…');
        out
    }
}

/// Chạy 7 cycle: 3 strict pass (lặp tới khi progress=0) → tax → composite → final scored → review marking.
///
/// Public để dùng trong integration tests (port từ test_reconciliation_logic.py — gọi `_run_matching_cycles`
/// trực tiếp với rows đã build sẵn, không qua excel loader).
pub fn run_matching_cycles(
    engine: &mut Engine,
    system_rows: &mut Vec<SystemTransaction>,
    bank_rows: &mut Vec<BankTransaction>,
) {
    /// Hard safety cap — tránh trường hợp pathological data làm loop chạy mãi.
    /// 50 vòng là dư xa cho mọi dataset thực tế (mỗi vòng giảm số UNMATCHED).
    const MAX_CYCLES: u32 = 50;

    let mut iteration = 0u32;
    loop {
        iteration += 1;
        let mut total_progress = 0usize;
        let mut stage_log: Vec<String> = Vec::new();
        for stage in STRICT_STAGES {
            let p = match_transactions_pass(system_rows, bank_rows, stage, false);
            if p > 0 {
                stage_log.push(format!("{stage}={p}"));
            }
            total_progress += p;
        }
        let tax_p = tax_aggregate::match_tax_aggregates(engine, system_rows, bank_rows);
        if tax_p > 0 {
            stage_log.push(format!("tax_aggregate={tax_p}"));
        }
        let cmp_p = composite_split::match_bank_component_splits(engine, system_rows, bank_rows);
        if cmp_p > 0 {
            stage_log.push(format!("composite_split={cmp_p}"));
        }
        total_progress += tax_p + cmp_p;
        if total_progress > 0 {
            log::info!(
                "Vòng dò #{}: matched {} cặp [{}]",
                iteration,
                total_progress,
                stage_log.join(", ")
            );
        } else {
            log::info!("Vòng dò #{}: không có thêm cặp nào, dừng strict loop", iteration);
        }
        if total_progress == 0 {
            break;
        }
        if iteration >= MAX_CYCLES {
            log::warn!(
                "run_matching_cycles: vượt {} vòng, dừng để tránh loop vô hạn",
                MAX_CYCLES
            );
            break;
        }
    }
    let final_p = match_transactions_pass(system_rows, bank_rows, FINAL_STAGE, true);
    log::info!("Vòng final scored: matched {} cặp", final_p);
    // FIX D.12: thử match ngược chiều cho giao dịch nội bộ / chuyển TK / kết hối.
    let inv_p = inverse_direction::match_inverse_direction_pairs(engine, system_rows, bank_rows);
    log::info!("Vòng inverse-direction: matched {} cặp", inv_p);
    let rev_p = review_group::mark_remaining_review_candidates(engine, system_rows, bank_rows);
    log::info!("Vòng review-group marking: đánh dấu {} cụm/dòng", rev_p);
}

/// Match transactions trong 1 stage. allow_review=false → strict, true → có thể review.
pub(crate) fn match_transactions_pass(
    system_rows: &mut [SystemTransaction],
    bank_rows: &mut [BankTransaction],
    stage: &str,
    allow_review: bool,
) -> usize {
    // Group by (direction, amount).
    let mut system_groups: HashMap<(String, i64), Vec<usize>> = HashMap::new();
    let mut bank_groups: HashMap<(String, i64), Vec<usize>> = HashMap::new();
    for (idx, row) in system_rows.iter().enumerate() {
        if row.status == STATUS_UNMATCHED && row.amount > 0 {
            system_groups
                .entry((row.direction.clone(), row.amount))
                .or_default()
                .push(idx);
        }
    }
    for (idx, row) in bank_rows.iter().enumerate() {
        if row.status == STATUS_UNMATCHED && row.amount > 0 {
            bank_groups
                .entry((row.direction.clone(), row.amount))
                .or_default()
                .push(idx);
        }
    }

    let mut all_keys: BTreeSet<(String, i64)> = BTreeSet::new();
    for k in system_groups.keys() {
        all_keys.insert(k.clone());
    }
    for k in bank_groups.keys() {
        all_keys.insert(k.clone());
    }

    let mut matched_count = 0usize;
    for key in all_keys {
        let sys_idxs = system_groups.get(&key).cloned().unwrap_or_default();
        let bank_idxs = bank_groups.get(&key).cloned().unwrap_or_default();
        if sys_idxs.is_empty() || bank_idxs.is_empty() {
            continue;
        }
        // Quy tắc: n-n không auto-match ở final stage.
        if stage == FINAL_STAGE && sys_idxs.len() > 1 && bank_idxs.len() > 1 {
            continue;
        }

        // Snapshot rows để score (immutable).
        let sys_snapshot: Vec<SystemTransaction> =
            sys_idxs.iter().map(|&i| system_rows[i].clone()).collect();
        let bank_snapshot: Vec<BankTransaction> =
            bank_idxs.iter().map(|&i| bank_rows[i].clone()).collect();

        let (candidate_map, per_system_scores, per_bank_scores) =
            score::build_stage_candidates(&sys_snapshot, &bank_snapshot, stage);
        if candidate_map.is_empty() {
            continue;
        }

        let selected_pairs = pairing::optimal_pairings(&sys_snapshot, &bank_snapshot, &candidate_map);

        for (sys_id, bank_id) in selected_pairs {
            let pair = match candidate_map.get(&(sys_id.clone(), bank_id.clone())) {
                Some(p) => p.clone(),
                None => continue,
            };

            // Tính best_gap.
            let sys_gap = best_gap(per_system_scores.get(&sys_id).cloned().unwrap_or_default(), pair.score);
            let bank_gap = best_gap(per_bank_scores.get(&bank_id).cloned().unwrap_or_default(), pair.score);
            let new_status = status::resolve_status(&pair, stage, allow_review, sys_gap, bank_gap);

            // Apply pair (mutate).
            let sys_idx = sys_idxs.iter().find(|&&i| system_rows[i].row_id == sys_id);
            let bank_idx = bank_idxs.iter().find(|&&i| bank_rows[i].row_id == bank_id);
            if let (Some(&si), Some(&bi)) = (sys_idx, bank_idx) {
                apply_pair(&mut system_rows[si], &mut bank_rows[bi], &pair, &new_status);
                matched_count += 1;
            }
        }
    }
    matched_count
}

fn best_gap(scores: Vec<i32>, best_score: i32) -> i32 {
    let mut ordered = scores;
    ordered.sort_unstable_by(|a, b| b.cmp(a));
    if ordered.is_empty() {
        return 0;
    }
    if ordered.len() == 1 {
        return best_score;
    }
    best_score - ordered[1]
}

fn apply_pair(
    system_row: &mut SystemTransaction,
    bank_row: &mut BankTransaction,
    pair: &PairScore,
    new_status: &str,
) {
    let bank_has_vat = bank_row.vat.abs() > 0;
    system_row.status = new_status.to_string();
    bank_row.status = new_status.to_string();
    system_row.match_type = MATCH_TYPE_EXACT.to_string();
    bank_row.match_type = MATCH_TYPE_EXACT.to_string();
    system_row.rule_code = MATCH_TYPE_EXACT.to_string();
    bank_row.rule_code = MATCH_TYPE_EXACT.to_string();
    system_row.group_id = None;
    bank_row.group_id = None;
    system_row.group_order = 0;
    bank_row.group_order = 0;
    system_row.review_group_id = None;
    bank_row.review_group_id = None;
    system_row.review_group_order = 0;
    bank_row.review_group_order = 0;
    system_row.confidence = pair.score;
    bank_row.confidence = pair.score;
    system_row.match_reason = pair.reasons.join("\n");
    bank_row.match_reason = pair.reasons.join("\n");
    system_row.matched_bank_id = Some(bank_row.row_id.clone());
    bank_row.matched_system_id = Some(system_row.row_id.clone());
    system_row.matched_bank_row = Some(bank_row.excel_row);
    bank_row.matched_system_row = Some(system_row.excel_row);
    system_row.review_bank_ids.clear();
    system_row.review_bank_rows.clear();
    bank_row.review_system_ids.clear();
    bank_row.review_system_rows.clear();
    system_row.has_tax = system_row.has_tax || bank_row.has_tax;
    system_row.matched_tax = system_row.matched_tax || bank_has_vat;
    bank_row.matched_tax = bank_row.matched_tax || bank_has_vat;

    let mut shared = system_row.reference_prefixes.clone();
    shared.extend(bank_row.reference_prefixes.iter().cloned());
    system_row.reference_prefixes = shared.clone();
    bank_row.reference_prefixes = shared;
}

fn build_summary(
    system_rows: &[SystemTransaction],
    bank_rows: &[BankTransaction],
) -> ReconciliationSummary {
    let mut s = ReconciliationSummary {
        total_system: system_rows.len(),
        total_bank: bank_rows.len(),
        ..Default::default()
    };
    for row in system_rows {
        match row.status.as_str() {
            STATUS_MATCHED => s.matched_system += 1,
            STATUS_REVIEW => s.review_system += 1,
            _ => s.unmatched_system += 1,
        }
    }
    for row in bank_rows {
        match row.status.as_str() {
            STATUS_MATCHED => s.matched_bank += 1,
            STATUS_REVIEW => s.review_bank += 1,
            _ => s.unmatched_bank += 1,
        }
    }
    s
}

#[allow(dead_code)]
pub(crate) fn _refs() {
    let _ = (DIRECTION_INCOME, DIRECTION_EXPENSE, MATCH_TYPE_NONE);
}
