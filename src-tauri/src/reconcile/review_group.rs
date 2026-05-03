//! Cycle 7: Mark remaining → review + assign n-n review group.
//! FIX D.2: weak-key bipartite — nếu cluster n-n có same cardinality, vẫn gán review_group dù text yếu.

use chrono::NaiveDate;
use std::collections::{BTreeSet, HashMap, HashSet};

use crate::models::{
    BankTransaction, SystemTransaction, MATCH_TYPE_NONE, STATUS_REVIEW, STATUS_UNMATCHED,
};

use super::score::{score_pair, PairScore};
use super::Engine;

pub fn mark_remaining_review_candidates(
    engine: &mut Engine,
    system_rows: &mut Vec<SystemTransaction>,
    bank_rows: &mut Vec<BankTransaction>,
) -> usize {
    // Group by (direction, amount).
    let mut sys_groups: HashMap<(String, i64), Vec<usize>> = HashMap::new();
    let mut bank_groups: HashMap<(String, i64), Vec<usize>> = HashMap::new();
    for (i, r) in system_rows.iter().enumerate() {
        if r.status == STATUS_UNMATCHED && r.amount > 0 {
            sys_groups.entry((r.direction.clone(), r.amount)).or_default().push(i);
        }
    }
    for (i, r) in bank_rows.iter().enumerate() {
        if r.status == STATUS_UNMATCHED && r.amount > 0 {
            bank_groups.entry((r.direction.clone(), r.amount)).or_default().push(i);
        }
    }

    let intersect_keys: BTreeSet<(String, i64)> = sys_groups
        .keys()
        .filter(|k| bank_groups.contains_key(*k))
        .cloned()
        .collect();

    let mut changed = 0usize;

    for key in intersect_keys {
        let sys_idxs = sys_groups.get(&key).cloned().unwrap_or_default();
        let bank_idxs = bank_groups.get(&key).cloned().unwrap_or_default();
        if sys_idxs.is_empty() || bank_idxs.is_empty() {
            continue;
        }

        let sys_snapshot: Vec<SystemTransaction> = sys_idxs.iter().map(|&i| system_rows[i].clone()).collect();
        let bank_snapshot: Vec<BankTransaction> = bank_idxs.iter().map(|&i| bank_rows[i].clone()).collect();

        // Score all pairs.
        let mut pair_scores: HashMap<(String, String), PairScore> = HashMap::new();
        for s in &sys_snapshot {
            for b in &bank_snapshot {
                pair_scores.insert(
                    (s.row_id.clone(), b.row_id.clone()),
                    score_pair(s, b, sys_snapshot.len(), bank_snapshot.len()),
                );
            }
        }

        // Filter review candidates.
        let mut sys_candidates: HashMap<String, Vec<(String, PairScore)>> = HashMap::new();
        let mut bank_candidates: HashMap<String, Vec<(String, PairScore)>> = HashMap::new();
        for ((sid, bid), pair) in &pair_scores {
            if !review_candidate_allowed(pair) {
                continue;
            }
            sys_candidates.entry(sid.clone()).or_default().push((bid.clone(), pair.clone()));
            bank_candidates.entry(bid.clone()).or_default().push((sid.clone(), pair.clone()));
        }

        // Apply review status to systems.
        let bank_id_to_idx: HashMap<String, usize> = bank_idxs
            .iter()
            .map(|&i| (bank_rows[i].row_id.clone(), i))
            .collect();
        let sys_id_to_idx: HashMap<String, usize> = sys_idxs
            .iter()
            .map(|&i| (system_rows[i].row_id.clone(), i))
            .collect();

        for (sys_id, candidates) in &sys_candidates {
            if let Some(&si) = sys_id_to_idx.get(sys_id) {
                let row = &mut system_rows[si];
                if row.status != STATUS_UNMATCHED || candidates.is_empty() {
                    continue;
                }
                let mut ordered = candidates.clone();
                ordered.sort_by(|a, b| b.1.score.cmp(&a.1.score));
                let counterpart_ids: Vec<String> =
                    ordered.iter().map(|(bid, _)| bid.clone()).collect();
                let counterpart_excel: Vec<usize> = counterpart_ids
                    .iter()
                    .filter_map(|bid| bank_id_to_idx.get(bid).map(|&bi| bank_rows[bi].excel_row))
                    .collect();
                let top_score = ordered[0].1.score;
                row.status = STATUS_REVIEW.to_string();
                row.match_type = MATCH_TYPE_NONE.to_string();
                row.rule_code = "review_candidate".to_string();
                row.confidence = top_score.clamp(55, 79);
                row.matched_bank_id = None;
                row.matched_bank_row = None;
                row.review_bank_ids = counterpart_ids;
                row.review_bank_rows = counterpart_excel;
                let mut reason_lines = vec![format!(
                    "Có {} ứng viên sao kê cùng chiều và cùng số tiền.",
                    ordered.len()
                )];
                reason_lines.extend(ordered[0].1.reasons.iter().take(3).cloned());
                row.match_reason = reason_lines.join("\n");
                changed += 1;
            }
        }

        for (bank_id, candidates) in &bank_candidates {
            if let Some(&bi) = bank_id_to_idx.get(bank_id) {
                let row = &mut bank_rows[bi];
                if row.status != STATUS_UNMATCHED || candidates.is_empty() {
                    continue;
                }
                let mut ordered = candidates.clone();
                ordered.sort_by(|a, b| b.1.score.cmp(&a.1.score));
                let counterpart_ids: Vec<String> =
                    ordered.iter().map(|(sid, _)| sid.clone()).collect();
                let counterpart_excel: Vec<usize> = counterpart_ids
                    .iter()
                    .filter_map(|sid| sys_id_to_idx.get(sid).map(|&si| system_rows[si].excel_row))
                    .collect();
                let top_score = ordered[0].1.score;
                row.status = STATUS_REVIEW.to_string();
                row.match_type = MATCH_TYPE_NONE.to_string();
                row.rule_code = "review_candidate".to_string();
                row.confidence = top_score.clamp(55, 79);
                row.matched_system_id = None;
                row.matched_system_row = None;
                row.review_system_ids = counterpart_ids;
                row.review_system_rows = counterpart_excel;
                let mut reason_lines = vec![format!(
                    "Có {} ứng viên hệ thống cùng chiều và cùng số tiền.",
                    ordered.len()
                )];
                reason_lines.extend(ordered[0].1.reasons.iter().take(3).cloned());
                row.match_reason = reason_lines.join("\n");
                changed += 1;
            }
        }

        // Assign n-n review groups.
        assign_review_groups(
            engine,
            system_rows,
            bank_rows,
            &sys_idxs,
            &bank_idxs,
            &sys_candidates,
            &bank_candidates,
        );
    }

    // FIX D.2: weak-key fallback — gán review_group cho cluster cùng cardinality dù text yếu.
    apply_weak_key_review_groups(engine, system_rows, bank_rows);

    changed
}

fn review_candidate_allowed(pair: &PairScore) -> bool {
    if pair.has_reference {
        return true;
    }
    if pair.date_gap == 0 {
        return true;
    }
    if pair.date_gap <= 1 && pair.text_score >= 0.3 {
        return true;
    }
    if pair.date_gap <= 3 && pair.text_score >= 0.45 {
        return true;
    }
    if pair.mutual_closest && pair.date_gap <= 1 {
        return true;
    }
    false
}

fn assign_review_groups(
    engine: &mut Engine,
    system_rows: &mut [SystemTransaction],
    bank_rows: &mut [BankTransaction],
    sys_idxs: &[usize],
    bank_idxs: &[usize],
    sys_candidates: &HashMap<String, Vec<(String, PairScore)>>,
    bank_candidates: &HashMap<String, Vec<(String, PairScore)>>,
) {
    // BFS connected components qua review-only edges.
    let mut sys_edges: HashMap<String, HashSet<String>> = HashMap::new();
    let mut bank_edges: HashMap<String, HashSet<String>> = HashMap::new();

    let bank_status_by_id: HashMap<String, String> = bank_idxs
        .iter()
        .map(|&i| (bank_rows[i].row_id.clone(), bank_rows[i].status.clone()))
        .collect();
    let sys_status_by_id: HashMap<String, String> = sys_idxs
        .iter()
        .map(|&i| (system_rows[i].row_id.clone(), system_rows[i].status.clone()))
        .collect();

    for &si in sys_idxs {
        let sid = system_rows[si].row_id.clone();
        if system_rows[si].status != STATUS_REVIEW {
            continue;
        }
        if let Some(cands) = sys_candidates.get(&sid) {
            let bset: HashSet<String> = cands
                .iter()
                .map(|(bid, _)| bid.clone())
                .filter(|bid| bank_status_by_id.get(bid).map(|s| s.as_str()) == Some(STATUS_REVIEW))
                .collect();
            if !bset.is_empty() {
                sys_edges.insert(sid, bset);
            }
        }
    }
    for &bi in bank_idxs {
        let bid = bank_rows[bi].row_id.clone();
        if bank_rows[bi].status != STATUS_REVIEW {
            continue;
        }
        if let Some(cands) = bank_candidates.get(&bid) {
            let sset: HashSet<String> = cands
                .iter()
                .map(|(sid, _)| sid.clone())
                .filter(|sid| sys_status_by_id.get(sid).map(|s| s.as_str()) == Some(STATUS_REVIEW))
                .collect();
            if !sset.is_empty() {
                bank_edges.insert(bid, sset);
            }
        }
    }
    if sys_edges.is_empty() || bank_edges.is_empty() {
        return;
    }

    let mut visited_sys: HashSet<String> = HashSet::new();
    let mut visited_bank: HashSet<String> = HashSet::new();
    let mut sorted_seeds: Vec<String> = sys_edges.keys().cloned().collect();
    sorted_seeds.sort();

    let sys_id_to_idx: HashMap<String, usize> = sys_idxs
        .iter()
        .map(|&i| (system_rows[i].row_id.clone(), i))
        .collect();
    let bank_id_to_idx: HashMap<String, usize> = bank_idxs
        .iter()
        .map(|&i| (bank_rows[i].row_id.clone(), i))
        .collect();

    for seed in sorted_seeds {
        if visited_sys.contains(&seed) {
            continue;
        }
        let mut comp_sys: HashSet<String> = HashSet::new();
        let mut comp_bank: HashSet<String> = HashSet::new();
        let mut queue: Vec<(String, String)> = vec![("sys".into(), seed.clone())];

        while let Some((side, id)) = queue.pop() {
            if side == "sys" {
                if visited_sys.contains(&id) {
                    continue;
                }
                visited_sys.insert(id.clone());
                comp_sys.insert(id.clone());
                if let Some(neighbors) = sys_edges.get(&id) {
                    for bid in neighbors {
                        if !comp_bank.contains(bid) {
                            queue.push(("bank".into(), bid.clone()));
                        }
                    }
                }
            } else {
                if visited_bank.contains(&id) {
                    continue;
                }
                visited_bank.insert(id.clone());
                comp_bank.insert(id.clone());
                if let Some(neighbors) = bank_edges.get(&id) {
                    for sid in neighbors {
                        if !comp_sys.contains(sid) {
                            queue.push(("sys".into(), sid.clone()));
                        }
                    }
                }
            }
        }

        if comp_sys.len() <= 1 || comp_bank.len() <= 1 {
            continue;
        }
        if comp_sys.len() != comp_bank.len() {
            continue;
        }

        let comp_sys_idxs: Vec<usize> = comp_sys
            .iter()
            .filter_map(|sid| sys_id_to_idx.get(sid).copied())
            .collect();
        let comp_bank_idxs: Vec<usize> = comp_bank
            .iter()
            .filter_map(|bid| bank_id_to_idx.get(bid).copied())
            .collect();
        if comp_sys_idxs.len() != comp_sys.len() || comp_bank_idxs.len() != comp_bank.len() {
            continue;
        }

        mark_review_group(engine, system_rows, bank_rows, &comp_sys_idxs, &comp_bank_idxs);
    }
}

/// FIX D.2: cluster n-n có same cardinality, mỗi dòng có ít nhất 1 candidate gần nhất → review group.
fn apply_weak_key_review_groups(
    engine: &mut Engine,
    system_rows: &mut Vec<SystemTransaction>,
    bank_rows: &mut Vec<BankTransaction>,
) {
    let mut sys_groups: HashMap<(String, i64), Vec<usize>> = HashMap::new();
    let mut bank_groups: HashMap<(String, i64), Vec<usize>> = HashMap::new();
    for (i, r) in system_rows.iter().enumerate() {
        if r.status == STATUS_UNMATCHED && r.amount > 0 {
            sys_groups.entry((r.direction.clone(), r.amount)).or_default().push(i);
        }
    }
    for (i, r) in bank_rows.iter().enumerate() {
        if r.status == STATUS_UNMATCHED && r.amount > 0 {
            bank_groups.entry((r.direction.clone(), r.amount)).or_default().push(i);
        }
    }

    let keys: Vec<_> = sys_groups
        .keys()
        .filter(|k| bank_groups.contains_key(*k))
        .cloned()
        .collect();
    for key in keys {
        let sys_idxs = sys_groups.get(&key).cloned().unwrap_or_default();
        let bank_idxs = bank_groups.get(&key).cloned().unwrap_or_default();
        // Yêu cầu cluster n-n cùng cardinality và >= 2.
        if sys_idxs.len() < 2 || sys_idxs.len() != bank_idxs.len() {
            continue;
        }
        // Yêu cầu có ít nhất 1 cặp với date_gap <= 7.
        let mut any_close = false;
        'outer: for &si in &sys_idxs {
            for &bi in &bank_idxs {
                let (gap, _) = super::score::date_gap_info(&system_rows[si], &bank_rows[bi]);
                if gap <= 7 {
                    any_close = true;
                    break 'outer;
                }
            }
        }
        if !any_close {
            continue;
        }
        // Mark review trước khi gom group.
        for &si in &sys_idxs {
            let r = &mut system_rows[si];
            if r.status == STATUS_UNMATCHED {
                r.status = STATUS_REVIEW.to_string();
                r.rule_code = "review_weak_key".to_string();
                r.confidence = 55;
                r.match_reason = format!(
                    "Cụm n-n cùng số tiền (chiều={} tiền={}) có {} cặp chờ kế toán xác nhận.",
                    key.0,
                    key.1,
                    sys_idxs.len()
                );
            }
        }
        for &bi in &bank_idxs {
            let r = &mut bank_rows[bi];
            if r.status == STATUS_UNMATCHED {
                r.status = STATUS_REVIEW.to_string();
                r.rule_code = "review_weak_key".to_string();
                r.confidence = 55;
                r.match_reason = format!(
                    "Cụm n-n cùng số tiền (chiều={} tiền={}) có {} cặp chờ kế toán xác nhận.",
                    key.0,
                    key.1,
                    bank_idxs.len()
                );
            }
        }
        mark_review_group(engine, system_rows, bank_rows, &sys_idxs, &bank_idxs);
    }
}

fn mark_review_group(
    engine: &mut Engine,
    system_rows: &mut [SystemTransaction],
    bank_rows: &mut [BankTransaction],
    sys_idxs: &[usize],
    bank_idxs: &[usize],
) {
    let group_id = engine.next_group_id("r");
    let mut sorted_sys = sys_idxs.to_vec();
    sorted_sys.sort_by_key(|&i| {
        (
            system_rows[i].voucher_date.unwrap_or(NaiveDate::from_ymd_opt(1970, 1, 1).unwrap()),
            system_rows[i].excel_row,
        )
    });
    let mut sorted_bank = bank_idxs.to_vec();
    sorted_bank.sort_by_key(|&i| {
        (
            bank_rows[i]
                .transaction_date
                .or_else(|| bank_rows[i].requesting_datetime.map(|d| d.date()))
                .unwrap_or(NaiveDate::from_ymd_opt(1970, 1, 1).unwrap()),
            bank_rows[i].excel_row,
        )
    });
    let sys_ids: Vec<String> = sorted_sys.iter().map(|&i| system_rows[i].row_id.clone()).collect();
    let bank_ids: Vec<String> = sorted_bank.iter().map(|&i| bank_rows[i].row_id.clone()).collect();
    let sys_excel: Vec<usize> = sorted_sys.iter().map(|&i| system_rows[i].excel_row).collect();
    let bank_excel: Vec<usize> = sorted_bank.iter().map(|&i| bank_rows[i].excel_row).collect();
    let line = format!(
        "Thuộc nhóm cần kiểm tra {} ({}-{})",
        group_id,
        sorted_sys.len(),
        sorted_bank.len()
    );

    for (order, &si) in sorted_sys.iter().enumerate() {
        let r = &mut system_rows[si];
        r.rule_code = "review_nn_group".to_string();
        r.review_group_id = Some(group_id.clone());
        r.review_group_order = (order as i32) + 1;
        r.review_bank_ids = bank_ids.clone();
        r.review_bank_rows = bank_excel.clone();
        r.match_reason = prepend(r.match_reason.clone(), &line);
    }
    for (order, &bi) in sorted_bank.iter().enumerate() {
        let r = &mut bank_rows[bi];
        r.rule_code = "review_nn_group".to_string();
        r.review_group_id = Some(group_id.clone());
        r.review_group_order = (order as i32) + 1;
        r.review_system_ids = sys_ids.clone();
        r.review_system_rows = sys_excel.clone();
        r.match_reason = prepend(r.match_reason.clone(), &line);
    }
}

fn prepend(existing: String, line: &str) -> String {
    let parts: Vec<&str> = existing
        .split('\n')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if parts.iter().any(|p| *p == line) {
        return existing;
    }
    let mut out = vec![line.to_string()];
    for p in parts {
        out.push(p.to_string());
    }
    out.join("\n")
}
