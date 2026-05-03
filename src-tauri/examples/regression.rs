//! Regression harness — chạy engine trên 7 bộ data thực để so sánh với Python baseline.
//! Run: cargo run --example regression --release

use std::path::PathBuf;
use tool_saoke_v2_lib::reconcile;

const DATASETS: &[&str] = &[
    "202512", "202601", "202602", "202603", "202603.1", "202603.2", "20260402",
    "test 01", "test 02",
];

fn main() {
    let base = PathBuf::from("../../ToolSaoKe/file");
    println!(
        "{:<10} | {:>9} {:>5} {:>6} {:>5} | {:>10} {:>5} {:>6} {:>5}",
        "Dataset", "Sys", "Match", "Review", "Unm", "Bank", "Match", "Review", "Unm"
    );
    println!("{}", "-".repeat(100));

    for ds in DATASETS {
        let folder = base.join(ds);
        if !folder.exists() {
            continue;
        }
        let xls = std::fs::read_dir(&folder)
            .unwrap()
            .filter_map(|e| e.ok())
            .find(|e| {
                e.path()
                    .extension()
                    .and_then(|x| x.to_str())
                    .map(|x| x == "xls")
                    .unwrap_or(false)
            });
        let xlsx = std::fs::read_dir(&folder)
            .unwrap()
            .filter_map(|e| e.ok())
            .find(|e| {
                e.path()
                    .extension()
                    .and_then(|x| x.to_str())
                    .map(|x| x == "xlsx")
                    .unwrap_or(false)
            });
        let (Some(sys), Some(bank)) = (xls, xlsx) else {
            continue;
        };
        let started = std::time::Instant::now();
        match reconcile::run(
            sys.path().to_str().unwrap(),
            bank.path().to_str().unwrap(),
        ) {
            Ok(r) => {
                let s = &r.summary;
                println!(
                    "{:<10} | {:>9} {:>5} {:>6} {:>5} | {:>10} {:>5} {:>6} {:>5}  ({} ms)",
                    ds,
                    s.total_system,
                    s.matched_system,
                    s.review_system,
                    s.unmatched_system,
                    s.total_bank,
                    s.matched_bank,
                    s.review_bank,
                    s.unmatched_bank,
                    started.elapsed().as_millis()
                );
            }
            Err(e) => println!("{:<10} | ERROR: {}", ds, e),
        }
    }
}
