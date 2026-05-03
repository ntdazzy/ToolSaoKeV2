//! Port 12 engine test case từ ToolSaoKe/tests/test_reconciliation_logic.py.
//! Mỗi test build rows trực tiếp (không qua excel loader) rồi gọi run_matching_cycles.

use ahash::AHashSet;
use chrono::NaiveDate;

use tool_saoke_v2_lib::models::{
    BankTransaction, SystemTransaction, DIRECTION_EXPENSE, DIRECTION_INCOME, MATCH_TYPE_EXACT,
    MATCH_TYPE_GROUP, STATUS_MATCHED, STATUS_REVIEW, STATUS_UNMATCHED,
};
use tool_saoke_v2_lib::normalize::{
    extract_reference_prefixes, extract_reference_tokens, normalize_text, tokenize,
};
use tool_saoke_v2_lib::reconcile::{run_matching_cycles, Engine};

// ============================================================================
// Builder helpers (port `make_system` và `make_bank` từ Python).
// ============================================================================

#[derive(Default, Clone)]
struct Sys {
    row_id: String,
    excel_row: usize,
    voucher_date: Option<NaiveDate>,
    voucher_number: String,
    summary: String,
    counterpart_account: String,
    amount: i64,
    direction: String,
    reference_tokens: AHashSet<String>,
    reference_prefixes: AHashSet<String>,
    has_tax: bool,
}

fn sys(builder: Sys) -> SystemTransaction {
    let amount_debit = if builder.direction == DIRECTION_INCOME {
        builder.amount
    } else {
        0
    };
    let amount_credit = if builder.direction == DIRECTION_EXPENSE {
        builder.amount
    } else {
        0
    };
    let combined = format!(
        "{} {} {}",
        builder.voucher_number, builder.summary, builder.counterpart_account
    );
    let mut tx = SystemTransaction::new_unmatched(builder.row_id, builder.excel_row);
    tx.voucher_date = builder.voucher_date;
    tx.voucher_number = builder.voucher_number;
    tx.summary = builder.summary;
    tx.counterpart_account = builder.counterpart_account;
    tx.amount_debit = amount_debit;
    tx.amount_credit = amount_credit;
    tx.amount = builder.amount;
    tx.direction = builder.direction;
    tx.normalized_text = normalize_text(&combined);
    tx.text_tokens = tokenize(&combined);
    tx.reference_tokens = if builder.reference_tokens.is_empty() {
        extract_reference_tokens(&combined)
    } else {
        builder.reference_tokens
    };
    tx.reference_prefixes = if builder.reference_prefixes.is_empty() {
        extract_reference_prefixes(&tx.reference_tokens)
    } else {
        builder.reference_prefixes
    };
    tx.has_tax = builder.has_tax;
    tx
}

#[derive(Default, Clone)]
struct Bank {
    row_id: String,
    excel_row: usize,
    transaction_date: Option<NaiveDate>,
    reference_number: String,
    description: String,
    remitter_account_name: String,
    amount: i64,
    direction: String,
    debit: i64,
    credit: i64,
    fee: i64,
    vat: i64,
    reference_tokens: AHashSet<String>,
    reference_prefixes: AHashSet<String>,
    has_tax: bool,
}

fn bank(builder: Bank) -> BankTransaction {
    let mut b = builder;
    if b.direction == DIRECTION_INCOME {
        if b.credit == 0 {
            b.credit = b.amount;
        }
    } else if b.debit == 0 && b.fee == 0 && b.vat == 0 {
        b.debit = b.amount; // raw negative not needed — store abs
    }
    let combined = format!(
        "{} {} {}",
        b.reference_number, b.description, b.remitter_account_name
    );
    let mut tx = BankTransaction::new_unmatched(b.row_id, b.excel_row);
    tx.transaction_date = b.transaction_date;
    tx.reference_number = b.reference_number;
    tx.description = b.description;
    tx.remitter_account_name = b.remitter_account_name;
    tx.debit = b.debit.abs();
    tx.credit = b.credit.abs();
    tx.fee = b.fee.abs();
    tx.vat = b.vat.abs();
    tx.amount = b.amount;
    tx.direction = b.direction;
    tx.normalized_text = normalize_text(&combined);
    tx.text_tokens = tokenize(&combined);
    tx.reference_tokens = if b.reference_tokens.is_empty() {
        extract_reference_tokens(&combined)
    } else {
        b.reference_tokens
    };
    tx.reference_prefixes = if b.reference_prefixes.is_empty() {
        extract_reference_prefixes(&tx.reference_tokens)
    } else {
        b.reference_prefixes
    };
    tx.has_tax = b.has_tax;
    tx
}

fn d(y: i32, m: u32, day: u32) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(y, m, day)
}

fn refs(items: &[&str]) -> AHashSet<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn run(system: &mut Vec<SystemTransaction>, bank: &mut Vec<BankTransaction>) {
    let mut engine = Engine::new();
    run_matching_cycles(&mut engine, system, bank);
}

// ============================================================================
// 12 engine test cases.
// ============================================================================

#[test]
fn test_reference_match_beats_same_amount_candidate() {
    let mut system_rows = vec![
        sys(Sys {
            row_id: "sys-1".into(),
            excel_row: 1,
            voucher_date: d(2026, 3, 10),
            amount: 450_000_000,
            direction: DIRECTION_EXPENSE.into(),
            voucher_number: "记-0001".into(),
            summary: "SK20260310-0021".into(),
            reference_tokens: refs(&["SK20260310-0021"]),
            reference_prefixes: refs(&["SK"]),
            ..Default::default()
        }),
        sys(Sys {
            row_id: "sys-2".into(),
            excel_row: 2,
            voucher_date: d(2026, 3, 10),
            amount: 450_000_000,
            direction: DIRECTION_EXPENSE.into(),
            voucher_number: "记-0002".into(),
            summary: "No reference".into(),
            ..Default::default()
        }),
    ];
    let mut bank_rows = vec![bank(Bank {
        row_id: "bank-1".into(),
        excel_row: 10,
        transaction_date: d(2026, 3, 10),
        amount: 450_000_000,
        direction: DIRECTION_EXPENSE.into(),
        reference_number: "FT26069704396721".into(),
        reference_tokens: refs(&["SK20260310-0021"]),
        reference_prefixes: refs(&["SK", "FT"]),
        ..Default::default()
    })];

    run(&mut system_rows, &mut bank_rows);

    assert_eq!(system_rows[0].status, STATUS_MATCHED);
    assert_eq!(system_rows[0].matched_bank_id.as_deref(), Some("bank-1"));
    assert_eq!(system_rows[1].status, STATUS_UNMATCHED);
    assert_eq!(bank_rows[0].matched_system_id.as_deref(), Some("sys-1"));
}

#[test]
fn test_ambiguous_same_amount_same_day_becomes_review() {
    let mut system_rows = vec![
        sys(Sys {
            row_id: "sys-1".into(),
            excel_row: 1,
            voucher_date: d(2026, 3, 10),
            amount: 100_000_000,
            direction: DIRECTION_EXPENSE.into(),
            voucher_number: "记-0001".into(),
            ..Default::default()
        }),
        sys(Sys {
            row_id: "sys-2".into(),
            excel_row: 2,
            voucher_date: d(2026, 3, 10),
            amount: 100_000_000,
            direction: DIRECTION_EXPENSE.into(),
            voucher_number: "记-0002".into(),
            ..Default::default()
        }),
    ];
    let mut bank_rows = vec![
        bank(Bank {
            row_id: "bank-1".into(),
            excel_row: 10,
            transaction_date: d(2026, 3, 10),
            amount: 100_000_000,
            direction: DIRECTION_EXPENSE.into(),
            reference_number: "FT1".into(),
            ..Default::default()
        }),
        bank(Bank {
            row_id: "bank-2".into(),
            excel_row: 11,
            transaction_date: d(2026, 3, 10),
            amount: 100_000_000,
            direction: DIRECTION_EXPENSE.into(),
            reference_number: "FT2".into(),
            ..Default::default()
        }),
    ];

    run(&mut system_rows, &mut bank_rows);

    assert!(system_rows.iter().all(|r| r.status == STATUS_REVIEW));
    assert!(bank_rows.iter().all(|r| r.status == STATUS_REVIEW));
}

/// Cụm 2x2 cùng ngày + cùng tiền — phân biệt qua tên đối tác (LINH AN vs PHU HOA).
/// Auto-detect name match (D.15) phải chọn đúng cặp diagonal: LINH AN ↔ Linh An,
/// PHU HOA ↔ Phu Hoa. Trước D.15 sẽ rơi review; giờ auto-match.
#[test]
fn test_ft_same_amount_same_day_with_name_clues_auto_matches() {
    let mut system_rows = vec![
        sys(Sys {
            row_id: "sys-1".into(),
            excel_row: 1,
            voucher_date: d(2026, 3, 10),
            amount: 100_000_000,
            direction: DIRECTION_INCOME.into(),
            voucher_number: "记-0001".into(),
            summary: "LINH AN thu tien hang".into(),
            ..Default::default()
        }),
        sys(Sys {
            row_id: "sys-2".into(),
            excel_row: 2,
            voucher_date: d(2026, 3, 10),
            amount: 100_000_000,
            direction: DIRECTION_INCOME.into(),
            voucher_number: "记-0002".into(),
            summary: "PHU HOA thu tien hang".into(),
            ..Default::default()
        }),
    ];
    let mut bank_rows = vec![
        bank(Bank {
            row_id: "bank-1".into(),
            excel_row: 10,
            transaction_date: d(2026, 3, 10),
            amount: 100_000_000,
            direction: DIRECTION_INCOME.into(),
            reference_number: "FT260000000001".into(),
            description: "Linh An thanh toan".into(),
            reference_prefixes: refs(&["FT"]),
            ..Default::default()
        }),
        bank(Bank {
            row_id: "bank-2".into(),
            excel_row: 11,
            transaction_date: d(2026, 3, 10),
            amount: 100_000_000,
            direction: DIRECTION_INCOME.into(),
            reference_number: "FT260000000002".into(),
            description: "Phu Hoa thanh toan".into(),
            reference_prefixes: refs(&["FT"]),
            ..Default::default()
        }),
    ];

    run(&mut system_rows, &mut bank_rows);

    assert!(system_rows.iter().all(|r| r.status == STATUS_MATCHED));
    assert_eq!(system_rows[0].matched_bank_id.as_deref(), Some("bank-1"));
    assert_eq!(system_rows[1].matched_bank_id.as_deref(), Some("bank-2"));
}

#[test]
fn test_tax_aggregate_matches_only_vat_group() {
    let mut system_rows = vec![
        sys(Sys {
            row_id: "sys-tax".into(),
            excel_row: 72,
            voucher_date: d(2026, 3, 9),
            amount: 880_000,
            direction: DIRECTION_EXPENSE.into(),
            voucher_number: "记-0802".into(),
            summary: "支付手机短信费用".into(),
            ..Default::default()
        }),
        sys(Sys {
            row_id: "sys-other".into(),
            excel_row: 73,
            voucher_date: d(2026, 3, 9),
            amount: 990_000,
            direction: DIRECTION_EXPENSE.into(),
            voucher_number: "记-0803".into(),
            summary: "普通费用".into(),
            ..Default::default()
        }),
    ];
    let mut bank_rows: Vec<BankTransaction> = (1..=8)
        .map(|i| {
            bank(Bank {
                row_id: format!("bank-tax-{i}"),
                excel_row: 380 + i,
                transaction_date: d(2026, 3, 9),
                amount: 110_000,
                direction: DIRECTION_EXPENSE.into(),
                reference_number: format!("HB.{i}"),
                description: "Thu phi Homebanking".into(),
                fee: 100_000,
                vat: 10_000,
                has_tax: true,
                ..Default::default()
            })
        })
        .collect();

    run(&mut system_rows, &mut bank_rows);

    assert_eq!(system_rows[0].status, STATUS_MATCHED);
    assert_eq!(system_rows[0].match_type, MATCH_TYPE_GROUP);
    assert!(system_rows[0].group_id.is_some());
    assert!(system_rows[0].matched_tax);
    assert_eq!(system_rows[1].status, STATUS_UNMATCHED);
    assert!(!system_rows[1].matched_tax);
    assert!(bank_rows.iter().all(|r| r.status == STATUS_MATCHED));
    assert!(bank_rows.iter().all(|r| r.matched_tax));
    assert!(bank_rows.iter().all(|r| r.match_type == MATCH_TYPE_GROUP));
    let group_ids: AHashSet<_> = bank_rows.iter().filter_map(|r| r.group_id.clone()).collect();
    assert_eq!(group_ids.len(), 1);
    assert_eq!(system_rows[0].group_id, bank_rows[0].group_id);
}

#[test]
fn test_tax_aggregate_unique_near_date_is_still_group_matched() {
    let mut system_rows = vec![sys(Sys {
        row_id: "sys-tax".into(),
        excel_row: 72,
        voucher_date: d(2026, 3, 10), // lệch 1 ngày so với bank
        amount: 880_000,
        direction: DIRECTION_EXPENSE.into(),
        voucher_number: "记-0802".into(),
        summary: "支付手机短信费用".into(),
        ..Default::default()
    })];
    let mut bank_rows: Vec<BankTransaction> = (1..=8)
        .map(|i| {
            bank(Bank {
                row_id: format!("bank-tax-{i}"),
                excel_row: 380 + i,
                transaction_date: d(2026, 3, 9),
                amount: 110_000,
                direction: DIRECTION_EXPENSE.into(),
                reference_number: format!("HB.{i}"),
                description: "Thu phi Homebanking".into(),
                fee: 100_000,
                vat: 10_000,
                has_tax: true,
                ..Default::default()
            })
        })
        .collect();

    run(&mut system_rows, &mut bank_rows);

    assert_eq!(system_rows[0].status, STATUS_MATCHED);
    assert_eq!(system_rows[0].match_type, MATCH_TYPE_GROUP);
    assert!(bank_rows.iter().all(|r| r.status == STATUS_MATCHED));
    assert!(bank_rows.iter().all(|r| r.match_type == MATCH_TYPE_GROUP));
}

#[test]
fn test_bank_composite_expense_matches_split_system_rows() {
    let mut system_rows = vec![
        sys(Sys {
            row_id: "sys-principal".into(),
            excel_row: 30,
            voucher_date: d(2026, 4, 2),
            amount: 1_808_554_490,
            direction: DIRECTION_EXPENSE.into(),
            voucher_number: "记-0030".into(),
            summary: "归还银行货款".into(),
            ..Default::default()
        }),
        sys(Sys {
            row_id: "sys-fee".into(),
            excel_row: 32,
            voucher_date: d(2026, 4, 2),
            amount: 3_457_061,
            direction: DIRECTION_EXPENSE.into(),
            voucher_number: "记-0032".into(),
            summary: "支付银行货款利息".into(),
            ..Default::default()
        }),
    ];
    let mut bank_rows = vec![bank(Bank {
        row_id: "bank-composite".into(),
        excel_row: 24,
        transaction_date: d(2026, 4, 2),
        amount: 1_812_011_551,
        direction: DIRECTION_EXPENSE.into(),
        reference_number: "LD2534680807".into(),
        description: "Thu no goc (LD-PR)".into(),
        debit: 1_808_554_490,
        fee: 3_457_061,
        vat: 0,
        ..Default::default()
    })];

    run(&mut system_rows, &mut bank_rows);

    assert_eq!(bank_rows[0].status, STATUS_MATCHED);
    assert_eq!(bank_rows[0].match_type, MATCH_TYPE_GROUP);
    assert_eq!(bank_rows[0].rule_code, "bank_composite_split");
    assert!(bank_rows[0].group_id.is_some());
    assert!(system_rows.iter().all(|r| r.status == STATUS_MATCHED));
    assert!(system_rows.iter().all(|r| r.match_type == MATCH_TYPE_GROUP));
    assert!(system_rows
        .iter()
        .all(|r| r.rule_code == "bank_composite_split"));
    let sys_group_ids: AHashSet<_> = system_rows.iter().filter_map(|r| r.group_id.clone()).collect();
    assert_eq!(sys_group_ids.len(), 1);
    assert_eq!(sys_group_ids.iter().next(), bank_rows[0].group_id.as_ref());
}

#[test]
fn test_exact_total_match_wins_before_composite_split() {
    let mut system_rows = vec![sys(Sys {
        row_id: "sys-total".into(),
        excel_row: 30,
        voucher_date: d(2026, 4, 2),
        amount: 1_812_011_551,
        direction: DIRECTION_EXPENSE.into(),
        voucher_number: "记-0030".into(),
        summary: "归还银行货款及费用".into(),
        ..Default::default()
    })];
    let mut bank_rows = vec![bank(Bank {
        row_id: "bank-composite".into(),
        excel_row: 24,
        transaction_date: d(2026, 4, 2),
        amount: 1_812_011_551,
        direction: DIRECTION_EXPENSE.into(),
        reference_number: "LD2534680807".into(),
        description: "Thu no goc (LD-PR)".into(),
        debit: 1_808_554_490,
        fee: 3_457_061,
        vat: 0,
        ..Default::default()
    })];

    run(&mut system_rows, &mut bank_rows);

    assert_eq!(system_rows[0].status, STATUS_MATCHED);
    assert_eq!(bank_rows[0].status, STATUS_MATCHED);
    assert_eq!(system_rows[0].match_type, MATCH_TYPE_EXACT);
    assert_eq!(bank_rows[0].match_type, MATCH_TYPE_EXACT);
    assert_eq!(system_rows[0].rule_code, "exact");
    assert_eq!(bank_rows[0].rule_code, "exact");
}

#[test]
fn test_unique_same_amount_same_day_is_matched() {
    let mut system_rows = vec![sys(Sys {
        row_id: "sys-1".into(),
        excel_row: 1,
        voucher_date: d(2026, 3, 10),
        amount: 123_000_000,
        direction: DIRECTION_EXPENSE.into(),
        voucher_number: "记-1001".into(),
        ..Default::default()
    })];
    let mut bank_rows = vec![bank(Bank {
        row_id: "bank-1".into(),
        excel_row: 10,
        transaction_date: d(2026, 3, 10),
        amount: 123_000_000,
        direction: DIRECTION_EXPENSE.into(),
        reference_number: "FT-1001".into(),
        ..Default::default()
    })];

    run(&mut system_rows, &mut bank_rows);

    assert_eq!(system_rows[0].status, STATUS_MATCHED);
    assert_eq!(bank_rows[0].status, STATUS_MATCHED);
    assert_eq!(system_rows[0].match_type, MATCH_TYPE_EXACT);
    assert_eq!(bank_rows[0].match_type, MATCH_TYPE_EXACT);
}

#[test]
fn test_direction_mismatch_stays_unmatched() {
    let mut system_rows = vec![sys(Sys {
        row_id: "sys-1".into(),
        excel_row: 1,
        voucher_date: d(2026, 3, 10),
        amount: 123_000_000,
        direction: DIRECTION_INCOME.into(),
        voucher_number: "记-1001".into(),
        ..Default::default()
    })];
    let mut bank_rows = vec![bank(Bank {
        row_id: "bank-1".into(),
        excel_row: 10,
        transaction_date: d(2026, 3, 10),
        amount: 123_000_000,
        direction: DIRECTION_EXPENSE.into(),
        reference_number: "FT-1001".into(),
        ..Default::default()
    })];

    run(&mut system_rows, &mut bank_rows);

    assert_eq!(system_rows[0].status, STATUS_UNMATCHED);
    assert_eq!(bank_rows[0].status, STATUS_UNMATCHED);
}

#[test]
fn test_unique_far_date_stays_review_instead_of_matched() {
    // Đổi voucher_number sang chuỗi không có digit run giống ref bank →
    // không bị D.14 (voucher digit cross-detection) bắt match.
    let mut system_rows = vec![sys(Sys {
        row_id: "sys-1".into(),
        excel_row: 1,
        voucher_date: d(2026, 3, 17), // lệch 7 ngày
        amount: 123_000_000,
        direction: DIRECTION_EXPENSE.into(),
        voucher_number: "记-A99".into(),
        ..Default::default()
    })];
    let mut bank_rows = vec![bank(Bank {
        row_id: "bank-1".into(),
        excel_row: 10,
        transaction_date: d(2026, 3, 10),
        amount: 123_000_000,
        direction: DIRECTION_EXPENSE.into(),
        reference_number: "FT-X77".into(),
        ..Default::default()
    })];

    run(&mut system_rows, &mut bank_rows);

    assert_eq!(system_rows[0].status, STATUS_REVIEW);
    assert_eq!(bank_rows[0].status, STATUS_REVIEW);
}

/// Cụm 2x2 cùng ngày + cùng tiền + cùng tên đối tác (Tan Vien) ở cả 2 phía.
/// Sau D.15: name_match khớp ở cả 4 cặp → optimal pairing chọn 2 cặp diagonal
/// → tất cả MATCHED. Tổng tiền sys = bank nên việc pairing arbitrary vẫn đúng
/// về kế toán.
#[test]
fn test_equal_cardinality_nn_with_same_name_auto_matches() {
    let mut system_rows = vec![
        sys(Sys {
            row_id: "sys-1".into(),
            excel_row: 1,
            voucher_date: d(2026, 3, 10),
            amount: 450_000_000,
            direction: DIRECTION_INCOME.into(),
            voucher_number: "记-1".into(),
            summary: "Tan Vien thu tien hang".into(),
            ..Default::default()
        }),
        sys(Sys {
            row_id: "sys-2".into(),
            excel_row: 2,
            voucher_date: d(2026, 3, 10),
            amount: 450_000_000,
            direction: DIRECTION_INCOME.into(),
            voucher_number: "记-2".into(),
            summary: "Tan Vien thu tien hang".into(),
            ..Default::default()
        }),
    ];
    let mut bank_rows = vec![
        bank(Bank {
            row_id: "bank-1".into(),
            excel_row: 10,
            transaction_date: d(2026, 3, 10),
            amount: 450_000_000,
            direction: DIRECTION_INCOME.into(),
            reference_number: "FT1".into(),
            description: "Tan Vien thanh toan".into(),
            ..Default::default()
        }),
        bank(Bank {
            row_id: "bank-2".into(),
            excel_row: 11,
            transaction_date: d(2026, 3, 10),
            amount: 450_000_000,
            direction: DIRECTION_INCOME.into(),
            reference_number: "FT2".into(),
            description: "Tan Vien thanh toan".into(),
            ..Default::default()
        }),
    ];

    run(&mut system_rows, &mut bank_rows);

    assert!(system_rows.iter().all(|r| r.status == STATUS_MATCHED));
    assert!(bank_rows.iter().all(|r| r.status == STATUS_MATCHED));
}

/// FIX D.11 (relaxed): cụm 2x2 với date asymmetry rõ (diagonal pairing) phải auto-match
/// kể cả khi text + reference đều yếu. Đây là pattern thực tế trong sao kê (vd. nộp tiền
/// + chuyển khoản giữa 2 ngày liền nhau cho 2 đối tác). Pattern này lấy từ test 01.
#[test]
fn test_2x2_diagonal_date_asymmetry_auto_matches() {
    let mut system_rows = vec![
        sys(Sys {
            row_id: "sys-day9".into(),
            excel_row: 1,
            voucher_date: d(2026, 4, 9),
            amount: 200_000_000,
            direction: DIRECTION_INCOME.into(),
            voucher_number: "记-A".into(),
            summary: "存现金到宏星TCB".into(), // Trung văn — không overlap với bank
            ..Default::default()
        }),
        sys(Sys {
            row_id: "sys-day10".into(),
            excel_row: 2,
            voucher_date: d(2026, 4, 10),
            amount: 200_000_000,
            direction: DIRECTION_INCOME.into(),
            voucher_number: "记-B".into(),
            summary: "恒安木业退货款到宏星账户".into(),
            ..Default::default()
        }),
    ];
    let mut bank_rows = vec![
        bank(Bank {
            row_id: "bank-day9".into(),
            excel_row: 10,
            transaction_date: d(2026, 4, 9),
            amount: 200_000_000,
            direction: DIRECTION_INCOME.into(),
            reference_number: "TT26099681304075".into(),
            description: "FANG ZHILONG NOP TIEN VAO TAI KHOAN HONG".into(),
            reference_prefixes: refs(&["TT"]),
            ..Default::default()
        }),
        bank(Bank {
            row_id: "bank-day10".into(),
            excel_row: 11,
            transaction_date: d(2026, 4, 10),
            amount: 200_000_000,
            direction: DIRECTION_INCOME.into(),
            reference_number: "FT26100A02007488".into(),
            description: "(B/O CTY TNHH DO GO GIA DUNG HANG AN) HA".into(),
            reference_prefixes: refs(&["FT"]),
            ..Default::default()
        }),
    ];

    run(&mut system_rows, &mut bank_rows);

    // sys-day9 phải khớp bank-day9; sys-day10 phải khớp bank-day10 (diagonal).
    assert_eq!(system_rows[0].status, STATUS_MATCHED);
    assert_eq!(system_rows[1].status, STATUS_MATCHED);
    assert_eq!(system_rows[0].matched_bank_id.as_deref(), Some("bank-day9"));
    assert_eq!(system_rows[1].matched_bank_id.as_deref(), Some("bank-day10"));
}

/// Cụm n-n diagonal (mỗi sys-day↔bank-day cùng ngày, count=1 hai chiều) phải
/// auto-match — date asymmetry là evidence đủ mạnh trong dataset Trung-Việt
/// nơi text similarity vốn dĩ thấp do khác ngôn ngữ.
#[test]
fn test_3x3_diagonal_with_date_asymmetry_auto_matches() {
    let mut system_rows = vec![
        sys(Sys {
            row_id: "sys-1".into(),
            excel_row: 1,
            voucher_date: d(2026, 5, 10),
            amount: 50_000_000,
            direction: DIRECTION_EXPENSE.into(),
            voucher_number: "记-1".into(),
            summary: "AAA".into(),
            ..Default::default()
        }),
        sys(Sys {
            row_id: "sys-2".into(),
            excel_row: 2,
            voucher_date: d(2026, 5, 11),
            amount: 50_000_000,
            direction: DIRECTION_EXPENSE.into(),
            voucher_number: "记-2".into(),
            summary: "AAA".into(),
            ..Default::default()
        }),
        sys(Sys {
            row_id: "sys-3".into(),
            excel_row: 3,
            voucher_date: d(2026, 5, 12),
            amount: 50_000_000,
            direction: DIRECTION_EXPENSE.into(),
            voucher_number: "记-3".into(),
            summary: "AAA".into(),
            ..Default::default()
        }),
    ];
    let mut bank_rows = vec![
        bank(Bank {
            row_id: "bank-1".into(),
            excel_row: 10,
            transaction_date: d(2026, 5, 10),
            amount: 50_000_000,
            direction: DIRECTION_EXPENSE.into(),
            reference_number: "X1".into(),
            description: "ZZZ".into(),
            ..Default::default()
        }),
        bank(Bank {
            row_id: "bank-2".into(),
            excel_row: 11,
            transaction_date: d(2026, 5, 11),
            amount: 50_000_000,
            direction: DIRECTION_EXPENSE.into(),
            reference_number: "X2".into(),
            description: "ZZZ".into(),
            ..Default::default()
        }),
        bank(Bank {
            row_id: "bank-3".into(),
            excel_row: 12,
            transaction_date: d(2026, 5, 12),
            amount: 50_000_000,
            direction: DIRECTION_EXPENSE.into(),
            reference_number: "X3".into(),
            description: "ZZZ".into(),
            ..Default::default()
        }),
    ];

    run(&mut system_rows, &mut bank_rows);

    // Tất cả 3 cặp diagonal phải MATCHED (sys-1↔bank-1, sys-2↔bank-2, sys-3↔bank-3).
    assert!(system_rows.iter().all(|r| r.status == STATUS_MATCHED));
    assert!(bank_rows.iter().all(|r| r.status == STATUS_MATCHED));
    assert_eq!(system_rows[0].matched_bank_id.as_deref(), Some("bank-1"));
    assert_eq!(system_rows[1].matched_bank_id.as_deref(), Some("bank-2"));
    assert_eq!(system_rows[2].matched_bank_id.as_deref(), Some("bank-3"));
}

/// FIX D.12: giao dịch nội bộ (cash deposit / forex / inter-account transfer) —
/// hệ thống ghi expense, sao kê ghi income (hoặc ngược lại). Phải match nếu
/// summary chứa keyword nội bộ (存现金, 结汇, 转, 退货款...).
#[test]
fn test_inverse_direction_cash_deposit_matches() {
    let mut system_rows = vec![sys(Sys {
        row_id: "sys-cash".into(),
        excel_row: 5,
        voucher_date: d(2026, 4, 9),
        amount: 200_000_000,
        // Sổ tiền mặt: tiền mặt giảm → expense
        direction: DIRECTION_EXPENSE.into(),
        voucher_number: "记-0344".into(),
        summary: "存现金到宏星TCB".into(), // keyword "存现金"
        ..Default::default()
    })];
    let mut bank_rows = vec![bank(Bank {
        row_id: "bank-deposit".into(),
        excel_row: 31,
        transaction_date: d(2026, 4, 9),
        amount: 200_000_000,
        // TK ngân hàng: tăng tiền → income
        direction: DIRECTION_INCOME.into(),
        reference_number: "TT26099681304075".into(),
        description: "FANG ZHILONG NOP TIEN VAO TAI KHOAN HONG TINH".into(),
        ..Default::default()
    })];

    run(&mut system_rows, &mut bank_rows);

    assert_eq!(system_rows[0].status, STATUS_MATCHED);
    assert_eq!(system_rows[0].rule_code, "inverse_direction");
    assert_eq!(bank_rows[0].status, STATUS_MATCHED);
    assert_eq!(bank_rows[0].rule_code, "inverse_direction");
    assert_eq!(
        system_rows[0].matched_bank_id.as_deref(),
        Some("bank-deposit")
    );
}

/// Inverse direction CHỈ kích hoạt khi có keyword nội bộ. Nếu không có keyword
/// (1-1 ngẫu nhiên cùng ngày + tiền + ngược chiều), phải UNMATCHED — preserve
/// nguyên tắc strict direction match cho giao dịch độc lập.
#[test]
fn test_inverse_direction_skipped_without_keyword() {
    let mut system_rows = vec![sys(Sys {
        row_id: "sys-1".into(),
        excel_row: 1,
        voucher_date: d(2026, 3, 10),
        amount: 50_000_000,
        direction: DIRECTION_INCOME.into(),
        voucher_number: "记-1".into(),
        summary: "thu tien hang ABC".into(), // không keyword nội bộ
        ..Default::default()
    })];
    let mut bank_rows = vec![bank(Bank {
        row_id: "bank-1".into(),
        excel_row: 10,
        transaction_date: d(2026, 3, 10),
        amount: 50_000_000,
        direction: DIRECTION_EXPENSE.into(),
        reference_number: "FT-X".into(),
        description: "thanh toan tien".into(),
        ..Default::default()
    })];

    run(&mut system_rows, &mut bank_rows);

    assert_eq!(system_rows[0].status, STATUS_UNMATCHED);
    assert_eq!(bank_rows[0].status, STATUS_UNMATCHED);
}

/// FIX D.13: phonetic match boost cho cặp Trung văn ↔ phiên âm Việt.
///
/// 2 system rows + 2 bank rows cùng amount, cùng ngày — phonetic là yếu tố quyết
/// định pairing. Nếu D.13 hoạt động, sys-A (恒安) phải khớp bank-1 (HANG AN),
/// sys-B (宏星) phải khớp bank-2 (HONG TINH), không bị hoán đổi.
#[test]
fn test_phonetic_match_breaks_tie_correctly() {
    let mut system_rows = vec![
        sys(Sys {
            row_id: "sys-hangan".into(),
            excel_row: 1,
            voucher_date: d(2026, 4, 10),
            amount: 100_000_000,
            direction: DIRECTION_INCOME.into(),
            voucher_number: "记-A".into(),
            summary: "恒安木业退货款".into(),
            ..Default::default()
        }),
        sys(Sys {
            row_id: "sys-hongtinh".into(),
            excel_row: 2,
            voucher_date: d(2026, 4, 10),
            amount: 100_000_000,
            direction: DIRECTION_INCOME.into(),
            voucher_number: "记-B".into(),
            summary: "宏星TCB收款".into(),
            ..Default::default()
        }),
    ];
    let mut bank_rows = vec![
        bank(Bank {
            row_id: "bank-hangan".into(),
            excel_row: 10,
            transaction_date: d(2026, 4, 10),
            amount: 100_000_000,
            direction: DIRECTION_INCOME.into(),
            reference_number: "FT-1".into(),
            description: "(B/O CTY HANG AN) HANG AN HOAN TIEN COC".into(),
            ..Default::default()
        }),
        bank(Bank {
            row_id: "bank-hongtinh".into(),
            excel_row: 11,
            transaction_date: d(2026, 4, 10),
            amount: 100_000_000,
            direction: DIRECTION_INCOME.into(),
            reference_number: "FT-2".into(),
            description: "CTY HONG TINH TT TIEN HANG".into(),
            ..Default::default()
        }),
    ];

    run(&mut system_rows, &mut bank_rows);

    assert_eq!(system_rows[0].status, STATUS_MATCHED);
    assert_eq!(
        system_rows[0].matched_bank_id.as_deref(),
        Some("bank-hangan"),
        "恒安 phải khớp HANG AN"
    );
    assert_eq!(
        system_rows[1].matched_bank_id.as_deref(),
        Some("bank-hongtinh"),
        "宏星 phải khớp HONG TINH"
    );
}

/// FIX D.15: auto-detect tên đối tác (Latin tokens chia sẻ ≥ 2) ngoài static dict.
/// "HUA YANG" không có trong dict, nhưng cả sys lẫn bank đều có 2 token "hua" và
/// "yang" → name_match = true → auto-match.
#[test]
fn test_auto_name_match_no_dict_entry() {
    let mut system_rows = vec![sys(Sys {
        row_id: "sys-1".into(),
        excel_row: 1,
        voucher_date: d(2026, 4, 10),
        amount: 50_000_000,
        direction: DIRECTION_INCOME.into(),
        voucher_number: "记-A".into(),
        summary: "华洋 HUA YANG收款单:SK20260410-0001".into(),
        ..Default::default()
    })];
    let mut bank_rows = vec![bank(Bank {
        row_id: "bank-1".into(),
        excel_row: 10,
        transaction_date: d(2026, 4, 10),
        amount: 50_000_000,
        direction: DIRECTION_INCOME.into(),
        reference_number: "FT-9999".into(),
        description: "CTY HUA YANG TT HD 2842".into(),
        ..Default::default()
    })];

    run(&mut system_rows, &mut bank_rows);

    assert_eq!(system_rows[0].status, STATUS_MATCHED);
    assert!(
        system_rows[0]
            .match_reason
            .to_lowercase()
            .contains("tên")
            || system_rows[0].match_reason.contains("token chung")
            || system_rows[0].match_reason.contains("HUA YANG")
            || system_rows[0].match_reason.contains("华洋"),
        "match_reason phải có evidence tên đối tác. Got: {}",
        system_rows[0].match_reason
    );
}

/// FIX D.14: số bút toán hệ thống ("0501") xuất hiện trong bank.description
/// → boost score, đủ để match khi text + reference yếu.
#[test]
fn test_voucher_digit_boost_helps_match() {
    let mut system_rows = vec![sys(Sys {
        row_id: "sys-1".into(),
        excel_row: 1,
        voucher_date: d(2026, 4, 10),
        amount: 50_000_000,
        direction: DIRECTION_EXPENSE.into(),
        voucher_number: "记-0501".into(),
        summary: "支付tiền".into(),
        ..Default::default()
    })];
    let mut bank_rows = vec![bank(Bank {
        row_id: "bank-1".into(),
        excel_row: 10,
        transaction_date: d(2026, 4, 10),
        amount: 50_000_000,
        direction: DIRECTION_EXPENSE.into(),
        reference_number: "FT-X".into(),
        description: "thanh toan theo phieu 0501".into(), // chứa "0501"
        ..Default::default()
    })];

    run(&mut system_rows, &mut bank_rows);

    assert_eq!(system_rows[0].status, STATUS_MATCHED);
    assert!(
        system_rows[0]
            .match_reason
            .contains("Số bút toán '0501' xuất hiện"),
        "phải có lý do match từ voucher digit detection"
    );
}

#[test]
fn test_real_data_20260402_composite_ld_row_is_group_matched() {
    let base = "../../ToolSaoKe/file/20260402";
    let sys_path = format!("{base}/01.xls");
    let bank_path = format!("{base}/TRANSACTION_HISTORY__1775114841386.xlsx");
    if !std::path::Path::new(&sys_path).exists() {
        eprintln!("Skip: data file not found at {sys_path}");
        return;
    }
    let result =
        tool_saoke_v2_lib::reconcile::run(&sys_path, &bank_path).expect("scan failed");

    let bank_row = result
        .bank_rows
        .iter()
        .find(|r| r.reference_number == "LD2534680807" && r.excel_row == 24)
        .expect("composite LD row not found");
    let system_rows: Vec<_> = result
        .system_rows
        .iter()
        .filter(|r| r.excel_row == 30 || r.excel_row == 32)
        .collect();

    assert_eq!(bank_row.status, STATUS_MATCHED);
    assert_eq!(bank_row.match_type, MATCH_TYPE_GROUP);
    assert_eq!(bank_row.rule_code, "bank_composite_split");
    assert_eq!(system_rows.len(), 2);
    assert!(system_rows.iter().all(|r| r.status == STATUS_MATCHED));
    assert!(system_rows
        .iter()
        .all(|r| r.rule_code == "bank_composite_split"));
    let sys_groups: AHashSet<_> = system_rows
        .iter()
        .filter_map(|r| r.group_id.clone())
        .collect();
    assert_eq!(sys_groups.len(), 1);
    assert_eq!(sys_groups.iter().next(), bank_row.group_id.as_ref());
}
