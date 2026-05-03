use ahash::AHashSet;
use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};

// ----------- Direction & Status enums (đồng bộ Python string) ----------

pub const DIRECTION_INCOME: &str = "income";
pub const DIRECTION_EXPENSE: &str = "expense";

pub const STATUS_UNMATCHED: &str = "unmatched";
pub const STATUS_REVIEW: &str = "review";
pub const STATUS_MATCHED: &str = "matched";

pub const MATCH_TYPE_NONE: &str = "none";
pub const MATCH_TYPE_EXACT: &str = "exact";
pub const MATCH_TYPE_GROUP: &str = "group";

// ----------- BankMetadata --------------------------------------------------

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BankMetadata {
    #[serde(default)]
    pub bank_name_vi: String,
    #[serde(default)]
    pub bank_name_en: String,
    #[serde(default)]
    pub tax_code: String,
    #[serde(default)]
    pub account_number: String,
    #[serde(default)]
    pub account_name: String,
    #[serde(default)]
    pub currency: String,
    #[serde(default)]
    pub account_type: String,
    pub from_date: Option<NaiveDate>,
    pub to_date: Option<NaiveDate>,
    pub opening_balance: Option<i64>,
    pub closing_balance: Option<i64>,
    pub total_debits: Option<i64>,
    pub total_credits: Option<i64>,
    pub total_fees: Option<i64>,
    pub total_vat: Option<i64>,
}

// ----------- SystemTransaction --------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemTransaction {
    pub row_id: String,
    pub excel_row: usize,
    pub display_values: Vec<String>,

    // Parsed
    pub voucher_date: Option<NaiveDate>,
    pub voucher_number: String,
    pub summary: String,
    pub counterpart_account: String,
    pub amount_debit: i64,
    pub amount_credit: i64,
    pub direction: String,
    pub amount: i64,
    pub balance: Option<i64>,
    pub data_source: String,

    // Normalized
    pub normalized_text: String,
    #[serde(skip)]
    pub text_tokens: AHashSet<String>,
    #[serde(skip)]
    pub reference_tokens: AHashSet<String>,
    #[serde(skip)]
    pub reference_prefixes: AHashSet<String>,
    pub has_tax: bool,

    // Reconciliation results
    pub matched_tax: bool,
    pub status: String,
    pub match_type: String,
    pub rule_code: String,
    pub group_id: Option<String>,
    pub group_order: i32,
    pub review_group_id: Option<String>,
    pub review_group_order: i32,
    pub confidence: i32,
    pub match_reason: String,
    pub matched_bank_id: Option<String>,
    pub matched_bank_row: Option<usize>,
    pub review_bank_ids: Vec<String>,
    pub review_bank_rows: Vec<usize>,
}

impl SystemTransaction {
    pub fn new_unmatched(row_id: String, excel_row: usize) -> Self {
        Self {
            row_id,
            excel_row,
            display_values: Vec::new(),
            voucher_date: None,
            voucher_number: String::new(),
            summary: String::new(),
            counterpart_account: String::new(),
            amount_debit: 0,
            amount_credit: 0,
            direction: DIRECTION_INCOME.to_string(),
            amount: 0,
            balance: None,
            data_source: String::new(),
            normalized_text: String::new(),
            text_tokens: AHashSet::new(),
            reference_tokens: AHashSet::new(),
            reference_prefixes: AHashSet::new(),
            has_tax: false,
            matched_tax: false,
            status: STATUS_UNMATCHED.to_string(),
            match_type: MATCH_TYPE_NONE.to_string(),
            rule_code: MATCH_TYPE_NONE.to_string(),
            group_id: None,
            group_order: 0,
            review_group_id: None,
            review_group_order: 0,
            confidence: 0,
            match_reason: String::new(),
            matched_bank_id: None,
            matched_bank_row: None,
            review_bank_ids: Vec::new(),
            review_bank_rows: Vec::new(),
        }
    }
}

// ----------- BankTransaction ---------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BankTransaction {
    pub row_id: String,
    pub excel_row: usize,
    pub display_values: Vec<String>,

    pub requesting_datetime: Option<NaiveDateTime>,
    pub transaction_date: Option<NaiveDate>,
    pub reference_number: String,
    pub remitter_bank: String,
    pub remitter_account_number: String,
    pub remitter_account_name: String,
    pub description: String,
    pub debit: i64,
    pub credit: i64,
    pub fee: i64,
    pub vat: i64,
    pub amount: i64,
    pub direction: String,
    pub running_balance: Option<i64>,

    pub normalized_text: String,
    #[serde(skip)]
    pub text_tokens: AHashSet<String>,
    #[serde(skip)]
    pub reference_tokens: AHashSet<String>,
    #[serde(skip)]
    pub reference_prefixes: AHashSet<String>,
    pub has_tax: bool,

    pub matched_tax: bool,
    pub status: String,
    pub match_type: String,
    pub rule_code: String,
    pub group_id: Option<String>,
    pub group_order: i32,
    pub review_group_id: Option<String>,
    pub review_group_order: i32,
    pub confidence: i32,
    pub match_reason: String,
    pub matched_system_id: Option<String>,
    pub matched_system_row: Option<usize>,
    pub review_system_ids: Vec<String>,
    pub review_system_rows: Vec<usize>,
}

impl BankTransaction {
    pub fn new_unmatched(row_id: String, excel_row: usize) -> Self {
        Self {
            row_id,
            excel_row,
            display_values: Vec::new(),
            requesting_datetime: None,
            transaction_date: None,
            reference_number: String::new(),
            remitter_bank: String::new(),
            remitter_account_number: String::new(),
            remitter_account_name: String::new(),
            description: String::new(),
            debit: 0,
            credit: 0,
            fee: 0,
            vat: 0,
            amount: 0,
            direction: DIRECTION_INCOME.to_string(),
            running_balance: None,
            normalized_text: String::new(),
            text_tokens: AHashSet::new(),
            reference_tokens: AHashSet::new(),
            reference_prefixes: AHashSet::new(),
            has_tax: false,
            matched_tax: false,
            status: STATUS_UNMATCHED.to_string(),
            match_type: MATCH_TYPE_NONE.to_string(),
            rule_code: MATCH_TYPE_NONE.to_string(),
            group_id: None,
            group_order: 0,
            review_group_id: None,
            review_group_order: 0,
            confidence: 0,
            match_reason: String::new(),
            matched_system_id: None,
            matched_system_row: None,
            review_system_ids: Vec::new(),
            review_system_rows: Vec::new(),
        }
    }
}

// ----------- Summary + Result --------------------------------------------

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReconciliationSummary {
    pub total_system: usize,
    pub total_bank: usize,
    pub matched_system: usize,
    pub review_system: usize,
    pub unmatched_system: usize,
    pub matched_bank: usize,
    pub review_bank: usize,
    pub unmatched_bank: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReconciliationResult {
    pub scanned_at: DateTime<Utc>,
    pub system_file: String,
    pub bank_file: String,
    pub system_headers: Vec<String>,
    pub bank_headers: Vec<String>,
    pub system_rows: Vec<SystemTransaction>,
    pub bank_rows: Vec<BankTransaction>,
    pub metadata: BankMetadata,
    pub summary: ReconciliationSummary,
}

// ----------- History entry -----------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: i64,
    pub scanned_at: String,
    pub system_file: String,
    pub bank_file: String,
    pub total_system: i64,
    pub total_bank: i64,
    pub matched_system: i64,
    pub review_system: i64,
    pub unmatched_system: i64,
    pub matched_bank: i64,
    pub review_bank: i64,
    pub unmatched_bank: i64,
}
