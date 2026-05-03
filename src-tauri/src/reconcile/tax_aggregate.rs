//! Cycle 4: Tax aggregate — gom phí/VAT trên sao kê thành 1 chi hệ thống.

use chrono::NaiveDate;
use std::collections::HashMap;

use crate::models::{
    BankTransaction, SystemTransaction, DIRECTION_EXPENSE, MATCH_TYPE_GROUP, STATUS_MATCHED,
    STATUS_UNMATCHED,
};
use crate::normalize::normalize_text;
use regex::Regex;

use super::Engine;

pub fn match_tax_aggregates(
    engine: &mut Engine,
    system_rows: &mut Vec<SystemTransaction>,
    bank_rows: &mut Vec<BankTransaction>,
) -> usize {
    let unmatched_sys_idxs: Vec<usize> = system_rows
        .iter()
        .enumerate()
        .filter(|(_, r)| r.status == STATUS_UNMATCHED && r.direction == DIRECTION_EXPENSE)
        .map(|(i, _)| i)
        .collect();
    let unmatched_bank_idxs: Vec<usize> = bank_rows
        .iter()
        .enumerate()
        .filter(|(_, r)| {
            r.status == STATUS_UNMATCHED
                && r.direction == DIRECTION_EXPENSE
                && r.vat.abs() > 0
        })
        .map(|(i, _)| i)
        .collect();
    if unmatched_sys_idxs.is_empty() || unmatched_bank_idxs.is_empty() {
        return 0;
    }

    // Group bank by (effective_date, normalized_tag).
    let digit_re = Regex::new(r"\b\d+\b").unwrap();
    let mut bank_groups: HashMap<(Option<NaiveDate>, String), Vec<usize>> = HashMap::new();
    for &idx in &unmatched_bank_idxs {
        let bank = &bank_rows[idx];
        let date = bank
            .transaction_date
            .or_else(|| bank.requesting_datetime.map(|d| d.date()));
        let combined = format!("{} {}", bank.description, bank.remitter_account_name);
        let normalized = normalize_text(&combined);
        let stripped = digit_re.replace_all(&normalized, " ").to_string();
        let collapsed: String = stripped.split_whitespace().collect::<Vec<_>>().join(" ");
        let key = if collapsed.is_empty() {
            "tax-group".to_string()
        } else {
            collapsed
        };
        bank_groups.entry((date, key)).or_default().push(idx);
    }

    let mut matched_system_ids: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut matched_count = 0usize;

    let group_keys: Vec<((Option<NaiveDate>, String), Vec<usize>)> =
        bank_groups.into_iter().collect();
    for ((group_date, _tag), bank_idxs) in group_keys {
        let total_amount: i64 = bank_idxs.iter().map(|&i| bank_rows[i].amount).sum();
        if total_amount <= 0 {
            continue;
        }

        // Exact date.
        let exact: Vec<usize> = unmatched_sys_idxs
            .iter()
            .copied()
            .filter(|&i| {
                let r = &system_rows[i];
                !matched_system_ids.contains(&r.row_id)
                    && r.status == STATUS_UNMATCHED
                    && r.amount == total_amount
                    && r.voucher_date.is_some()
                    && group_date.is_some()
                    && r.voucher_date == group_date
            })
            .collect();

        let chosen = if exact.len() == 1 {
            Some(exact[0])
        } else {
            // Near (lệch ≤ 1 ngày).
            let near: Vec<usize> = unmatched_sys_idxs
                .iter()
                .copied()
                .filter(|&i| {
                    let r = &system_rows[i];
                    if matched_system_ids.contains(&r.row_id) || r.status != STATUS_UNMATCHED {
                        return false;
                    }
                    if r.amount != total_amount {
                        return false;
                    }
                    match (r.voucher_date, group_date) {
                        (Some(rd), Some(gd)) => (rd - gd).num_days().unsigned_abs() <= 1,
                        _ => false,
                    }
                })
                .collect();
            if near.len() == 1 {
                Some(near[0])
            } else {
                None
            }
        };

        if let Some(sys_idx) = chosen {
            matched_system_ids.insert(system_rows[sys_idx].row_id.clone());
            mark_tax_group(engine, system_rows, bank_rows, sys_idx, &bank_idxs);
            matched_count += 1;
        }
    }
    matched_count
}

fn mark_tax_group(
    engine: &mut Engine,
    system_rows: &mut [SystemTransaction],
    bank_rows: &mut [BankTransaction],
    sys_idx: usize,
    bank_idxs: &[usize],
) {
    let group_id = engine.next_group_id("vat");
    let total_amount: i64 = bank_idxs.iter().map(|&i| bank_rows[i].amount).sum();
    let mut sorted_bank_idxs: Vec<usize> = bank_idxs.to_vec();
    sorted_bank_idxs.sort_by_key(|&i| bank_rows[i].excel_row);
    let first_bank = &bank_rows[sorted_bank_idxs[0]];
    let group_date = first_bank
        .transaction_date
        .or_else(|| first_bank.requesting_datetime.map(|d| d.date()));
    let reason = format!(
        "Ghép gom {} dòng sao kê có VAT thành 1 dòng chi hệ thống (ngày {:?}, tổng {})",
        bank_idxs.len(),
        group_date,
        total_amount
    );
    let confidence = 92;

    let bank_first_id = bank_rows[sorted_bank_idxs[0]].row_id.clone();
    let bank_first_excel = bank_rows[sorted_bank_idxs[0]].excel_row;

    // Collect prefixes trước khi mutate.
    let mut shared_prefixes = system_rows[sys_idx].reference_prefixes.clone();
    for &i in &sorted_bank_idxs {
        shared_prefixes.extend(bank_rows[i].reference_prefixes.iter().cloned());
    }

    let sys = &mut system_rows[sys_idx];
    sys.status = STATUS_MATCHED.to_string();
    sys.match_type = MATCH_TYPE_GROUP.to_string();
    sys.rule_code = "tax_vat_group".to_string();
    sys.group_id = Some(group_id.clone());
    sys.group_order = 0;
    sys.review_group_id = None;
    sys.review_group_order = 0;
    sys.confidence = confidence;
    sys.match_reason = reason.clone();
    sys.has_tax = true;
    sys.matched_tax = true;
    sys.matched_bank_id = Some(bank_first_id.clone());
    sys.matched_bank_row = Some(bank_first_excel);
    sys.review_bank_ids.clear();
    sys.review_bank_rows.clear();
    sys.reference_prefixes = shared_prefixes.clone();
    let sys_row_id = sys.row_id.clone();
    let sys_excel_row = sys.excel_row;

    for (order, &i) in sorted_bank_idxs.iter().enumerate() {
        let b = &mut bank_rows[i];
        b.status = STATUS_MATCHED.to_string();
        b.match_type = MATCH_TYPE_GROUP.to_string();
        b.rule_code = "tax_vat_group".to_string();
        b.group_id = Some(group_id.clone());
        b.group_order = (order as i32) + 1;
        b.review_group_id = None;
        b.review_group_order = 0;
        b.confidence = confidence;
        b.match_reason = reason.clone();
        b.matched_tax = true;
        b.matched_system_id = Some(sys_row_id.clone());
        b.matched_system_row = Some(sys_excel_row);
        b.review_system_ids.clear();
        b.review_system_rows.clear();
        b.reference_prefixes = shared_prefixes.clone();
    }
}
