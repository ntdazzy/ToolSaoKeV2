//! Profile cluster size distribution của 202601.

use std::collections::HashMap;
use tool_saoke_v2_lib::excel::{load_bank_transactions, load_system_transactions};

fn main() {
    let base = "../../ToolSaoKe/file/202601";
    let xls = std::fs::read_dir(base)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| e.path().extension().and_then(|x| x.to_str()) == Some("xls"))
        .unwrap();
    let xlsx = std::fs::read_dir(base)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| e.path().extension().and_then(|x| x.to_str()) == Some("xlsx"))
        .unwrap();

    let (_, srows) = load_system_transactions(xls.path().to_str().unwrap()).unwrap();
    let (_, brows, _) = load_bank_transactions(xlsx.path().to_str().unwrap()).unwrap();

    let mut sys_groups: HashMap<(String, i64), usize> = HashMap::new();
    let mut bank_groups: HashMap<(String, i64), usize> = HashMap::new();
    for r in &srows {
        if r.amount > 0 {
            *sys_groups.entry((r.direction.clone(), r.amount)).or_default() += 1;
        }
    }
    for r in &brows {
        if r.amount > 0 {
            *bank_groups.entry((r.direction.clone(), r.amount)).or_default() += 1;
        }
    }

    println!("Cluster size distribution (only intersecting keys, N×M >= 4):");
    let mut pairs: Vec<((String, i64), (usize, usize))> = sys_groups
        .iter()
        .filter_map(|(k, sn)| bank_groups.get(k).map(|bn| (k.clone(), (*sn, *bn))))
        .filter(|(_, (s, b))| *s * *b >= 4)
        .collect();
    pairs.sort_by_key(|(_, (s, b))| std::cmp::Reverse(s * b));
    for ((dir, amount), (s, b)) in pairs.iter().take(20) {
        println!("  {} amount={} sys={} bank={} → state-space={}",
            dir, amount, s, b, s * b);
    }
}
