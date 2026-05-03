//! Optimal pairing — port của `_optimal_pairings` (recursive memoized search với bitmask).

use std::collections::HashMap;

use crate::models::{BankTransaction, SystemTransaction};

use super::score::{pair_priority, pair_tie_score, PairScore};

pub fn optimal_pairings(
    system_group: &[SystemTransaction],
    bank_group: &[BankTransaction],
    candidate_map: &HashMap<(String, String), PairScore>,
) -> Vec<(String, String)> {
    if candidate_map.is_empty() {
        return Vec::new();
    }
    // Transpose nếu system lớn hơn bank để giữ primary nhỏ.
    let transpose = system_group.len() > bank_group.len();
    let primary_ids: Vec<String> = if transpose {
        bank_group.iter().map(|r| r.row_id.clone()).collect()
    } else {
        system_group.iter().map(|r| r.row_id.clone()).collect()
    };
    let secondary_ids: Vec<String> = if transpose {
        system_group.iter().map(|r| r.row_id.clone()).collect()
    } else {
        bank_group.iter().map(|r| r.row_id.clone()).collect()
    };
    let secondary_index: HashMap<String, usize> = secondary_ids
        .iter()
        .enumerate()
        .map(|(i, id)| (id.clone(), i))
        .collect();

    // Options group by primary, sorted desc theo priority.
    let mut options_by_primary: HashMap<String, Vec<(usize, String, String, PairScore)>> =
        HashMap::new();
    for ((sys_id, bank_id), pair) in candidate_map.iter() {
        let primary_id = if transpose { bank_id.clone() } else { sys_id.clone() };
        let secondary_id = if transpose { sys_id.clone() } else { bank_id.clone() };
        if let Some(&pos) = secondary_index.get(&secondary_id) {
            options_by_primary.entry(primary_id).or_default().push((
                pos,
                sys_id.clone(),
                bank_id.clone(),
                pair.clone(),
            ));
        }
    }
    for opts in options_by_primary.values_mut() {
        opts.sort_by(|a, b| pair_priority(&b.3).cmp(&pair_priority(&a.3)));
    }

    // Bitmask DP only for small clusters — state space = K * 2^N grows fast.
    // Threshold 12 → 12 * 4096 = 49K states max → < 50ms.
    // Khi vượt: greedy với priority sort — O(K*N log N), quality cao vì options đã sort priority desc.
    const BITMASK_CAP: usize = 12;
    if secondary_ids.len() > BITMASK_CAP || primary_ids.len() > BITMASK_CAP {
        log::debug!(
            "optimal_pairings: cluster {}x{} vượt cap, dùng greedy",
            primary_ids.len(),
            secondary_ids.len()
        );
        return greedy_pairings(&primary_ids, &options_by_primary);
    }

    let mut memo: HashMap<(usize, u64), (i64, i64, i64, Vec<(String, String)>)> = HashMap::new();
    let result = solve(0, 0u64, &primary_ids, &options_by_primary, &mut memo);
    result.3
}

fn solve(
    position: usize,
    used_mask: u64,
    primary_ids: &[String],
    options_by_primary: &HashMap<String, Vec<(usize, String, String, PairScore)>>,
    memo: &mut HashMap<(usize, u64), (i64, i64, i64, Vec<(String, String)>)>,
) -> (i64, i64, i64, Vec<(String, String)>) {
    if position >= primary_ids.len() {
        return (0, 0, 0, Vec::new());
    }
    if let Some(cached) = memo.get(&(position, used_mask)) {
        return cached.clone();
    }

    // Skip option.
    let mut best = solve(position + 1, used_mask, primary_ids, options_by_primary, memo);

    let primary_id = &primary_ids[position];
    if let Some(opts) = options_by_primary.get(primary_id) {
        for (sec_pos, sys_id, bank_id, pair) in opts {
            let bit = 1u64 << sec_pos;
            if used_mask & bit != 0 {
                continue;
            }
            let tail = solve(position + 1, used_mask | bit, primary_ids, options_by_primary, memo);
            let candidate_score = tail.0 + pair.score as i64;
            let candidate_count = tail.1 + 1;
            let candidate_tie = tail.2 + pair_tie_score(pair);
            let mut candidate_pairs = vec![(sys_id.clone(), bank_id.clone())];
            candidate_pairs.extend_from_slice(&tail.3);
            let candidate = (candidate_score, candidate_count, candidate_tie, candidate_pairs);
            if (candidate.0, candidate.1, candidate.2) > (best.0, best.1, best.2) {
                best = candidate;
            }
        }
    }

    memo.insert((position, used_mask), best.clone());
    best
}

/// Greedy maximum-weight bipartite matching: gom toàn bộ candidate, sort theo priority globally,
/// pick pair theo thứ tự, skip nếu primary hoặc secondary đã được dùng.
///
/// Quality cao hơn first-fit per primary vì cặp có priority cao nhất luôn được chọn trước,
/// dù thuộc primary nào. Với N=21 cluster: ~441 candidates → sort O(N log N) + pick O(N) ⇒ < 1ms.
fn greedy_pairings(
    primary_ids: &[String],
    options_by_primary: &HashMap<String, Vec<(usize, String, String, PairScore)>>,
) -> Vec<(String, String)> {
    // Flatten thành list candidate (priority, primary_id, sys_id, bank_id).
    let mut all: Vec<(
        (i32, i32, i32, i32, i32, i32, i64),
        String,
        String,
        String,
    )> = Vec::new();
    for pid in primary_ids {
        if let Some(opts) = options_by_primary.get(pid) {
            for (_pos, sys_id, bank_id, pair) in opts {
                all.push((
                    pair_priority(pair),
                    pid.clone(),
                    sys_id.clone(),
                    bank_id.clone(),
                ));
            }
        }
    }
    // Sort priority desc.
    all.sort_by(|a, b| b.0.cmp(&a.0));

    let mut used_primary: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut used_sys: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut used_bank: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut out: Vec<(String, String)> = Vec::new();
    for (_prio, primary_id, sys_id, bank_id) in all {
        if used_primary.contains(&primary_id) {
            continue;
        }
        if used_sys.contains(&sys_id) || used_bank.contains(&bank_id) {
            continue;
        }
        used_primary.insert(primary_id);
        used_sys.insert(sys_id.clone());
        used_bank.insert(bank_id.clone());
        out.push((sys_id, bank_id));
    }
    out
}
