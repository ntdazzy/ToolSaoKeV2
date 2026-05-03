//! Inspect — chạy engine trên 1 dataset rồi in chi tiết các dòng review/unmatched
//! để phân tích mẫu dò sai/dò trượt.
//!
//! Run: cargo run --example inspect_unmatched --release -- "test 01"

use std::path::PathBuf;
use tool_saoke_v2_lib::reconcile;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let folder = if args.len() > 1 {
        args[1].clone()
    } else {
        "test 01".to_string()
    };
    let base = PathBuf::from("../../ToolSaoKe/file").join(&folder);
    if !base.exists() {
        eprintln!("Folder not found: {}", base.display());
        std::process::exit(1);
    }

    let xls = std::fs::read_dir(&base)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| {
            e.path()
                .extension()
                .and_then(|x| x.to_str())
                .map(|x| x == "xls")
                .unwrap_or(false)
        })
        .expect("no xls");
    let xlsx = std::fs::read_dir(&base)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| {
            e.path()
                .extension()
                .and_then(|x| x.to_str())
                .map(|x| x == "xlsx")
                .unwrap_or(false)
        })
        .expect("no xlsx");

    let result = reconcile::run(
        xls.path().to_str().unwrap(),
        xlsx.path().to_str().unwrap(),
    )
    .expect("scan failed");

    println!("=== {} ===", folder);
    println!(
        "system: total={} matched={} review={} unmatched={}",
        result.summary.total_system,
        result.summary.matched_system,
        result.summary.review_system,
        result.summary.unmatched_system,
    );
    println!(
        "bank:   total={} matched={} review={} unmatched={}",
        result.summary.total_bank,
        result.summary.matched_bank,
        result.summary.review_bank,
        result.summary.unmatched_bank,
    );
    println!();

    println!("--- SYSTEM REVIEW ({}) ---", result.summary.review_system);
    for r in result.system_rows.iter().filter(|r| r.status == "review") {
        println!(
            "[#{}] {} | {} | {} | {} {} | dir={} | reason={}",
            r.excel_row,
            r.voucher_date.map(|d| d.to_string()).unwrap_or_else(|| "—".into()),
            r.voucher_number,
            r.amount,
            truncate(&r.summary, 30),
            truncate(&r.counterpart_account, 20),
            r.direction,
            truncate(&r.match_reason, 80)
        );
    }
    println!();
    println!("--- SYSTEM UNMATCHED ({}) ---", result.summary.unmatched_system);
    for r in result.system_rows.iter().filter(|r| r.status == "unmatched") {
        println!(
            "[#{}] {} | {} | {} | {} {} | dir={}",
            r.excel_row,
            r.voucher_date.map(|d| d.to_string()).unwrap_or_else(|| "—".into()),
            r.voucher_number,
            r.amount,
            truncate(&r.summary, 30),
            truncate(&r.counterpart_account, 20),
            r.direction,
        );
    }
    println!();
    println!("--- BANK REVIEW ({}) ---", result.summary.review_bank);
    for r in result.bank_rows.iter().filter(|r| r.status == "review") {
        println!(
            "[#{}] {} | ref={} | {} | {} | {} | dir={} | reason={}",
            r.excel_row,
            r.transaction_date.map(|d| d.to_string()).unwrap_or_else(|| "—".into()),
            truncate(&r.reference_number, 20),
            r.amount,
            truncate(&r.remitter_account_name, 25),
            truncate(&r.description, 40),
            r.direction,
            truncate(&r.match_reason, 80)
        );
    }
    println!();
    println!("--- BANK UNMATCHED ({}) ---", result.summary.unmatched_bank);
    for r in result.bank_rows.iter().filter(|r| r.status == "unmatched") {
        println!(
            "[#{}] {} | ref={} | {} | {} | {} | dir={}",
            r.excel_row,
            r.transaction_date.map(|d| d.to_string()).unwrap_or_else(|| "—".into()),
            truncate(&r.reference_number, 20),
            r.amount,
            truncate(&r.remitter_account_name, 25),
            truncate(&r.description, 40),
            r.direction,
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
