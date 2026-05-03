//! Resolve final status.
//! - FIX D.1: yêu cầu text_score >= 0.5 khi mutual_closest + date_gap > 3.
//! - FIX D.10: bổ sung floor text_score >= 0.45 cho nhánh score>=GREEN — tránh các cặp
//!   không có mã tham chiếu, mô tả lệch nhau nhưng được ngày + prefix soft-boost đẩy
//!   vượt 82 điểm (gap symmetry vẫn đảm bảo bằng SAFETY_GAP cả 2 phía).
//! - FIX D.11: nhánh mutual_closest cho cụm n-n cũng phải có evidence ngoài ngày
//!   (text_score >= 0.4 HOẶC has_reference). Cụm 1-1 vẫn match qua nhánh unique_group.

use super::score::PairScore;
use super::{FINAL_STAGE, GREEN_THRESHOLD, SAFETY_GAP};
use crate::models::{STATUS_MATCHED, STATUS_REVIEW};

pub fn resolve_status(
    pair: &PairScore,
    stage: &str,
    allow_review: bool,
    system_gap: i32,
    bank_gap: i32,
) -> String {
    if !allow_review {
        return STATUS_MATCHED.to_string();
    }

    // FIX D.1: nếu mutual_closest mà date_gap > 3 thì cần thêm text_score >= 0.5.
    let mutual_safe = if pair.mutual_closest && pair.date_gap > 3 {
        pair.text_score >= 0.5
    } else {
        true
    };

    // D.11 đã được áp tại nguồn trong score.rs::build_stage_candidates: cụm > 2
    // không có text/ref sẽ không bao giờ có mutual_closest=true. Cụm 1-1 và 2-2
    // được giữ tự do để diagonal pairing tự nhiên auto-match.
    // FIX D.13: phonetic match (Trung văn ↔ phiên âm Việt) là evidence đối tác
    // mạnh tương đương reference token.
    // FIX D.14: voucher digit ('记-0501') xuất hiện trong bank → match đối tác.
    let strong_evidence = pair.has_reference
        || (pair.phonetic_match && pair.date_gap <= 7)
        || (pair.voucher_in_bank && pair.date_gap <= 7);

    let confident = strong_evidence
        || (pair.unique_group && pair.date_gap <= 1)
        || (pair.unique_group && pair.date_gap <= 3 && pair.text_score >= 0.45)
        || (mutual_safe
            && pair.mutual_closest
            && pair.date_gap <= 1
            && system_gap >= 6
            && bank_gap >= 6)
        || (pair.score >= GREEN_THRESHOLD
            && system_gap >= SAFETY_GAP
            && bank_gap >= SAFETY_GAP
            && pair.text_score >= 0.45);

    if stage == FINAL_STAGE && confident {
        STATUS_MATCHED.to_string()
    } else {
        STATUS_REVIEW.to_string()
    }
}
