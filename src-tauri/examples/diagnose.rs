//! Diagnose — đếm các cặp matched có dấu hiệu yếu để đánh giá tác động 3 fix.
//!
//! Run: cargo run --example diagnose --release
//!
//! Định nghĩa "weak":
//!   - Không có reference token chung
//!   - text_score < 0.45
//!   - cụm không unique HOẶC date_gap > 1
//! Đó là vùng mà 3 fix mới sẽ cản — nếu count > 0, fix sẽ chuyển 1 phần sang review.

use std::path::PathBuf;
use tool_saoke_v2_lib::normalize::text_similarity;
use tool_saoke_v2_lib::reconcile;

const DATASETS: &[&str] = &[
    "202512", "202601", "202602", "202603", "202603.1", "202603.2", "20260402",
];

fn main() {
    let base = PathBuf::from("../../ToolSaoKe/file");
    println!(
        "{:<10} | {:>6} {:>10} {:>10} {:>10} {:>10} {:>10}",
        "Dataset", "Match", "WeakText", "WeakNoRef", "WeakBoth", "GapCapped", "GreenLow"
    );
    println!("{}", "-".repeat(85));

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
        let result = reconcile::run(
            sys.path().to_str().unwrap(),
            bank.path().to_str().unwrap(),
        )
        .expect("scan failed");

        // Đối với mỗi system row đã matched, tìm bank row tương ứng và check.
        let mut weak_text = 0usize; // text < 0.45
        let mut weak_no_ref = 0usize; // text < 0.45 + không reference
        let mut weak_both = 0usize; // text < 0.45 + không ref + date <= 1 (vùng dependency cao của ngày)
        let mut gap_capped_potential = 0usize; // date_gap >= 2 + text<0.5 + no ref + non-unique
        let mut green_low_text = 0usize; // matched type=exact, score>=82 nhưng text<0.45 — hit Fix D.10

        for sys_row in &result.system_rows {
            if sys_row.status != "matched" {
                continue;
            }
            let bank_id = match &sys_row.matched_bank_id {
                Some(b) => b,
                None => continue,
            };
            let bank_row = match result.bank_rows.iter().find(|r| &r.row_id == bank_id) {
                Some(b) => b,
                None => continue,
            };

            let combined_sys = format!(
                "{} {}",
                sys_row.summary, sys_row.counterpart_account
            );
            let combined_bank = format!(
                "{} {} {}",
                bank_row.description, bank_row.remitter_account_name, bank_row.reference_number
            );
            let text_score = text_similarity(&combined_sys, &combined_bank);
            // Không thể access reference_tokens (skip serde) — dùng confidence/match_reason
            // làm proxy: nếu match_reason chứa "Trùng mã tham chiếu" tức là has_reference.
            let has_ref = sys_row.match_reason.contains("Trùng mã tham chiếu");
            let date_gap = if let (Some(vd), Some(td)) =
                (sys_row.voucher_date, bank_row.transaction_date)
            {
                (vd - td).num_days().unsigned_abs() as i32
            } else {
                99
            };
            // Không có cách trực tiếp lấy unique_group — proxy: nếu match_reason chứa
            // "duy nhất" tức là pair.unique_group=true.
            let unique_group = sys_row.match_reason.contains("duy nhất");
            let confidence = sys_row.confidence;

            if text_score < 0.45 {
                weak_text += 1;
                if !has_ref {
                    weak_no_ref += 1;
                    if date_gap <= 1 {
                        weak_both += 1;
                    }
                }
            }
            // Fix D.8 capping zone: date>=2, text<0.5, no ref, non-unique
            if !has_ref && text_score < 0.5 && !unique_group && date_gap >= 2 && date_gap <= 7 {
                gap_capped_potential += 1;
            }
            // Fix D.10: matched, score>=82, text<0.45 (would be downgraded under new rules)
            if confidence >= 82 && text_score < 0.45 && !has_ref {
                green_low_text += 1;
            }
        }

        let matched = result.summary.matched_system;
        println!(
            "{:<10} | {:>6} {:>10} {:>10} {:>10} {:>10} {:>10}",
            ds,
            matched,
            weak_text,
            weak_no_ref,
            weak_both,
            gap_capped_potential,
            green_low_text
        );
    }
    println!();
    println!("Cột:");
    println!("  WeakText   = matched có text_similarity < 0.45");
    println!("  WeakNoRef  = WeakText + không có mã tham chiếu chung");
    println!("  WeakBoth   = WeakNoRef + ngày lệch ≤ 1 (dựa vào ngày là chính)");
    println!("  GapCapped  = matched mà fix D.8 sẽ giới hạn điểm ngày (text<0.5, no ref, ngày 2-7)");
    println!("  GreenLow   = matched score≥82 nhưng text<0.45 không ref → fix D.10 sẽ chuyển review");
}
