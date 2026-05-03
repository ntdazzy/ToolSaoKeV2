use tool_saoke_v2_lib::reconcile;

// Smoke test với data thực — đảm bảo pipeline không panic.
#[test]
fn smoke_real_data_202603() {
    let base = "../../ToolSaoKe/file/202603";
    let system_path = format!("{base}/Hệ Thống.xls");
    let bank_path = format!("{base}/TRANSACTION_HISTORY__1774658366122.xlsx");
    if !std::path::Path::new(&system_path).exists() {
        eprintln!("Skip: data file không tồn tại {system_path}");
        return;
    }
    let result = reconcile::run(&system_path, &bank_path).expect("scan failed");
    eprintln!(
        "system: total={} matched={} review={} unmatched={}",
        result.summary.total_system,
        result.summary.matched_system,
        result.summary.review_system,
        result.summary.unmatched_system,
    );
    eprintln!(
        "bank:   total={} matched={} review={} unmatched={}",
        result.summary.total_bank,
        result.summary.matched_bank,
        result.summary.review_bank,
        result.summary.unmatched_bank,
    );
    assert!(result.summary.total_system > 0);
    assert!(result.summary.total_bank > 0);
    // Tổng phải khớp.
    assert_eq!(
        result.summary.matched_system
            + result.summary.review_system
            + result.summary.unmatched_system,
        result.summary.total_system
    );
}
