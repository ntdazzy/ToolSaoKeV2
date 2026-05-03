//! Dump first N rows từ excel_loader để debug.
//! Run: cargo run --example dump

use tool_saoke_v2_lib::excel::{load_bank_transactions, load_system_transactions};

fn main() {
    let base = "../../ToolSaoKe/file/202603";
    let sys_path = format!("{base}/Hệ Thống.xls");
    let bank_path = format!("{base}/TRANSACTION_HISTORY__1774658366122.xlsx");

    println!("=== SYSTEM HEADERS ===");
    let (sh, srows) = load_system_transactions(&sys_path).unwrap();
    println!("{:?}", sh);
    println!("\n=== SYSTEM rows[0..3] ===");
    for r in srows.iter().take(3) {
        println!(
            "row{} dir={} amount={} debit={} credit={} voucher_date={:?} voucher#={} ref_tokens={:?} summary={:?} normalized={:?}",
            r.excel_row,
            r.direction,
            r.amount,
            r.amount_debit,
            r.amount_credit,
            r.voucher_date,
            r.voucher_number,
            r.reference_tokens,
            &r.summary[..r.summary.len().min(80)],
            &r.normalized_text[..r.normalized_text.len().min(80)],
        );
    }

    println!("\n=== BANK HEADERS ===");
    let (bh, brows, _md) = load_bank_transactions(&bank_path).unwrap();
    println!("{:?}", bh);
    println!("\n=== BANK rows[0..3] ===");
    for r in brows.iter().take(3) {
        println!(
            "row{} dir={} amount={} debit={} credit={} fee={} vat={} txn_date={:?} ref#={:?} ref_tokens={:?} desc={:?} normalized={:?}",
            r.excel_row,
            r.direction,
            r.amount,
            r.debit,
            r.credit,
            r.fee,
            r.vat,
            r.transaction_date,
            r.reference_number,
            r.reference_tokens,
            &r.description[..r.description.len().min(80)],
            &r.normalized_text[..r.normalized_text.len().min(80)],
        );
    }

    // Look for matches by amount.
    println!("\n=== TEST: same amount cross-side ===");
    let mut from_sys: std::collections::HashMap<i64, Vec<usize>> = Default::default();
    for (i, r) in srows.iter().enumerate() {
        from_sys.entry(r.amount).or_default().push(i);
    }
    let mut overlaps = 0;
    for r in &brows {
        if from_sys.contains_key(&r.amount) {
            overlaps += 1;
        }
    }
    println!(
        "{} bank rows có amount trùng với system; sys_unique_amount={}",
        overlaps,
        from_sys.len()
    );

    // Direction breakdown
    let sys_inc = srows.iter().filter(|r| r.direction == "income").count();
    let sys_exp = srows.iter().filter(|r| r.direction == "expense").count();
    let bank_inc = brows.iter().filter(|r| r.direction == "income").count();
    let bank_exp = brows.iter().filter(|r| r.direction == "expense").count();
    println!(
        "Direction breakdown: sys income={} expense={} | bank income={} expense={}",
        sys_inc, sys_exp, bank_inc, bank_exp
    );
}
