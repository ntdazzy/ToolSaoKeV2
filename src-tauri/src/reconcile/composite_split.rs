//! Cycle 5: Bank composite split — 1 dòng sao kê (chi+phí+VAT) → N dòng hệ thống.
//! FIX D.5: subset-sum DP tổng quát N components (thay 2-3 hardcode).

use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;

use crate::models::{
    BankTransaction, SystemTransaction, DIRECTION_EXPENSE, MATCH_TYPE_GROUP, STATUS_MATCHED,
    STATUS_UNMATCHED,
};

use super::score::date_gap_info;
use super::Engine;

pub fn match_bank_component_splits(
    engine: &mut Engine,
    system_rows: &mut Vec<SystemTransaction>,
    bank_rows: &mut Vec<BankTransaction>,
) -> usize {
    let unmatched_sys_idxs: Vec<usize> = system_rows
        .iter()
        .enumerate()
        .filter(|(_, r)| {
            r.status == STATUS_UNMATCHED && r.direction == DIRECTION_EXPENSE && r.amount > 0
        })
        .map(|(i, _)| i)
        .collect();
    let unmatched_bank_idxs: Vec<usize> = bank_rows
        .iter()
        .enumerate()
        .filter(|(_, r)| {
            r.status == STATUS_UNMATCHED
                && r.direction == DIRECTION_EXPENSE
                && bank_component_values(r).len() >= 2
        })
        .map(|(i, _)| i)
        .collect();
    if unmatched_sys_idxs.is_empty() || unmatched_bank_idxs.is_empty() {
        return 0;
    }

    // Sort bank theo (effective_date, excel_row).
    let mut bank_order = unmatched_bank_idxs.clone();
    bank_order.sort_by_key(|&i| {
        let r = &bank_rows[i];
        let d = r
            .transaction_date
            .or_else(|| r.requesting_datetime.map(|x| x.date()))
            .unwrap_or(NaiveDate::from_ymd_opt(1970, 1, 1).unwrap());
        (d, r.excel_row)
    });

    let mut matched_sys: HashSet<String> = HashSet::new();
    let mut matched_bank: HashSet<String> = HashSet::new();
    let mut count = 0usize;

    for bank_idx in bank_order {
        let bank_id_clone = bank_rows[bank_idx].row_id.clone();
        if matched_bank.contains(&bank_id_clone) {
            continue;
        }
        if bank_rows[bank_idx].status != STATUS_UNMATCHED {
            continue;
        }
        let component_values = bank_component_values(&bank_rows[bank_idx]);
        if component_values.len() < 2 {
            continue;
        }

        // Filter candidate system theo gate (date_gap <= 7).
        let mut candidate_sys_idxs: Vec<usize> = Vec::new();
        for &si in &unmatched_sys_idxs {
            let s = &system_rows[si];
            if matched_sys.contains(&s.row_id) || s.status != STATUS_UNMATCHED {
                continue;
            }
            let (gap, _) = date_gap_info(s, &bank_rows[bank_idx]);
            if gap <= 7 {
                candidate_sys_idxs.push(si);
            }
        }
        if candidate_sys_idxs.is_empty() {
            continue;
        }

        let matches = find_composite_matches(system_rows, &candidate_sys_idxs, &component_values);
        if matches.len() != 1 {
            continue;
        }

        let selected_sys_idxs = &matches[0];
        mark_composite_group(engine, system_rows, bank_rows, bank_idx, selected_sys_idxs, &component_values);
        matched_bank.insert(bank_id_clone);
        for &si in selected_sys_idxs {
            matched_sys.insert(system_rows[si].row_id.clone());
        }
        count += 1;
    }
    count
}

fn bank_component_values(bank_row: &BankTransaction) -> Vec<(&'static str, i64)> {
    let mut out = Vec::new();
    if bank_row.debit != 0 {
        out.push(("debit", bank_row.debit.abs()));
    }
    if bank_row.fee != 0 {
        out.push(("fee", bank_row.fee.abs()));
    }
    if bank_row.vat != 0 {
        out.push(("vat", bank_row.vat.abs()));
    }
    out
}

/// Sinh tất cả partition tổng quát: chia N components thành K nhóm rỗng/không-rỗng.
/// Mỗi partition là tuple các tổng (sorted desc, unique).
fn component_partitions(components: &[(&str, i64)]) -> Vec<Vec<i64>> {
    let values: Vec<i64> = components.iter().filter(|(_, v)| *v > 0).map(|(_, v)| *v).collect();
    if values.len() < 2 {
        return Vec::new();
    }
    let mut seen: HashSet<Vec<i64>> = HashSet::new();
    let n = values.len();
    // Mỗi partition = assignment label[i] ∈ [0, k-1] với k ∈ [1..n].
    // Sinh bằng restricted growth strings.
    fn rec(
        values: &[i64],
        idx: usize,
        labels: &mut Vec<usize>,
        max_label: usize,
        seen: &mut HashSet<Vec<i64>>,
    ) {
        if idx == values.len() {
            let mut sums: HashMap<usize, i64> = HashMap::new();
            for (i, &lbl) in labels.iter().enumerate() {
                *sums.entry(lbl).or_default() += values[i];
            }
            let mut ordered: Vec<i64> = sums.values().copied().collect();
            ordered.sort_unstable_by(|a, b| b.cmp(a));
            seen.insert(ordered);
            return;
        }
        for lbl in 0..=max_label {
            labels.push(lbl);
            let new_max = if lbl == max_label { max_label + 1 } else { max_label };
            rec(values, idx + 1, labels, new_max, seen);
            labels.pop();
        }
    }
    let mut labels = Vec::new();
    rec(&values, 0, &mut labels, 0, &mut seen);
    // Loại bỏ partition n=1 (toàn bộ gộp), vì sẽ tương đương exact match đã thử ở cycle khác.
    let total: i64 = values.iter().sum();
    let mut out: Vec<Vec<i64>> = seen
        .into_iter()
        .filter(|p| p.len() > 1 || (p.len() == 1 && p[0] == total))
        .collect();
    out.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| b.cmp(a)));
    // Dùng cả option "tổng gộp" làm fallback nếu N=2.
    if n == 2 {
        out.push(vec![total]);
    }
    out
}

/// Tìm tất cả partition (theo tổng) có thể match với candidate_system_rows.
fn find_composite_matches(
    system_rows: &[SystemTransaction],
    candidate_idxs: &[usize],
    components: &[(&str, i64)],
) -> Vec<Vec<usize>> {
    let mut unique: HashMap<Vec<String>, Vec<usize>> = HashMap::new();

    let partitions = component_partitions(components);
    for partition in partitions {
        let collected = collect_partition_matches(system_rows, candidate_idxs, &partition);
        for matched_idxs in collected {
            let mut row_ids: Vec<String> =
                matched_idxs.iter().map(|&i| system_rows[i].row_id.clone()).collect();
            row_ids.sort();
            unique.entry(row_ids).or_insert(matched_idxs);
        }
    }
    unique.into_values().collect()
}

fn collect_partition_matches(
    system_rows: &[SystemTransaction],
    candidate_idxs: &[usize],
    partition: &[i64],
) -> Vec<Vec<usize>> {
    let mut ordered: Vec<i64> = partition.to_vec();
    ordered.sort_unstable_by(|a, b| b.cmp(a));

    let mut amount_map: HashMap<i64, Vec<usize>> = HashMap::new();
    for &si in candidate_idxs {
        amount_map.entry(system_rows[si].amount).or_default().push(si);
    }

    let mut out: Vec<Vec<usize>> = Vec::new();

    fn backtrack(
        position: usize,
        ordered: &[i64],
        amount_map: &HashMap<i64, Vec<usize>>,
        used: &mut HashSet<usize>,
        current: &mut Vec<usize>,
        out: &mut Vec<Vec<usize>>,
    ) {
        if position >= ordered.len() {
            out.push(current.clone());
            return;
        }
        let target = ordered[position];
        if let Some(rows) = amount_map.get(&target) {
            for &si in rows {
                if used.contains(&si) {
                    continue;
                }
                used.insert(si);
                current.push(si);
                backtrack(position + 1, ordered, amount_map, used, current, out);
                current.pop();
                used.remove(&si);
            }
        }
    }
    let mut used = HashSet::new();
    let mut current = Vec::new();
    backtrack(0, &ordered, &amount_map, &mut used, &mut current, &mut out);
    out
}

fn mark_composite_group(
    engine: &mut Engine,
    system_rows: &mut [SystemTransaction],
    bank_rows: &mut [BankTransaction],
    bank_idx: usize,
    sys_idxs: &[usize],
    components: &[(&str, i64)],
) {
    let group_id = engine.next_group_id("cmp");
    let mut sorted_sys = sys_idxs.to_vec();
    sorted_sys.sort_by_key(|&i| (system_rows[i].voucher_date, system_rows[i].excel_row));
    let confidence = 90;
    let component_text = compose_text(components);
    let bank_amount = bank_rows[bank_idx].amount;
    let reason = format!(
        "Ghép 1 dòng sao kê có {} thành {} dòng hệ thống (tổng {})",
        component_text,
        sorted_sys.len(),
        bank_amount
    );

    // Collect prefixes.
    let mut shared = bank_rows[bank_idx].reference_prefixes.clone();
    for &si in &sorted_sys {
        shared.extend(system_rows[si].reference_prefixes.iter().cloned());
    }

    let bank_id = bank_rows[bank_idx].row_id.clone();
    let bank_excel = bank_rows[bank_idx].excel_row;
    let first_sys_id = system_rows[sorted_sys[0]].row_id.clone();
    let first_sys_excel = system_rows[sorted_sys[0]].excel_row;

    let b = &mut bank_rows[bank_idx];
    b.status = STATUS_MATCHED.to_string();
    b.match_type = MATCH_TYPE_GROUP.to_string();
    b.rule_code = "bank_composite_split".to_string();
    b.group_id = Some(group_id.clone());
    b.group_order = 1;
    b.review_group_id = None;
    b.review_group_order = 0;
    b.confidence = confidence;
    b.match_reason = reason.clone();
    b.matched_system_id = Some(first_sys_id);
    b.matched_system_row = Some(first_sys_excel);
    b.review_system_ids.clear();
    b.review_system_rows.clear();
    b.reference_prefixes = shared.clone();

    for (order, &si) in sorted_sys.iter().enumerate() {
        let s = &mut system_rows[si];
        s.status = STATUS_MATCHED.to_string();
        s.match_type = MATCH_TYPE_GROUP.to_string();
        s.rule_code = "bank_composite_split".to_string();
        s.group_id = Some(group_id.clone());
        s.group_order = (order as i32) + 1;
        s.review_group_id = None;
        s.review_group_order = 0;
        s.confidence = confidence;
        s.match_reason = reason.clone();
        s.matched_bank_id = Some(bank_id.clone());
        s.matched_bank_row = Some(bank_excel);
        s.review_bank_ids.clear();
        s.review_bank_rows.clear();
        s.reference_prefixes = shared.clone();
    }
}

fn compose_text(components: &[(&str, i64)]) -> String {
    fn label(name: &str) -> &str {
        match name {
            "debit" => "chi",
            "fee" => "phí",
            "vat" => "thuế",
            other => other,
        }
    }
    let parts: Vec<String> = components
        .iter()
        .filter(|(_, v)| *v > 0)
        .map(|(name, value)| format!("{} {}", label(name), value))
        .collect();
    parts.join(" + ")
}
