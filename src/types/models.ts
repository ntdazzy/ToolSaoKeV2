// Mirror các struct serde của Rust backend.

export type Status = "unmatched" | "review" | "matched";
export type MatchType = "none" | "exact" | "group";
export type Direction = "income" | "expense";

export interface BankMetadata {
  bank_name_vi: string;
  bank_name_en: string;
  tax_code: string;
  account_number: string;
  account_name: string;
  currency: string;
  account_type: string;
  from_date: string | null;
  to_date: string | null;
  opening_balance: number | null;
  closing_balance: number | null;
  total_debits: number | null;
  total_credits: number | null;
  total_fees: number | null;
  total_vat: number | null;
}

export interface SystemTransaction {
  row_id: string;
  excel_row: number;
  display_values: string[];
  voucher_date: string | null;
  voucher_number: string;
  summary: string;
  counterpart_account: string;
  amount_debit: number;
  amount_credit: number;
  direction: Direction;
  amount: number;
  balance: number | null;
  data_source: string;
  normalized_text: string;
  has_tax: boolean;
  matched_tax: boolean;
  status: Status;
  match_type: MatchType;
  rule_code: string;
  group_id: string | null;
  group_order: number;
  review_group_id: string | null;
  review_group_order: number;
  confidence: number;
  match_reason: string;
  matched_bank_id: string | null;
  matched_bank_row: number | null;
  review_bank_ids: string[];
  review_bank_rows: number[];
}

export interface BankTransaction {
  row_id: string;
  excel_row: number;
  display_values: string[];
  requesting_datetime: string | null;
  transaction_date: string | null;
  reference_number: string;
  remitter_bank: string;
  remitter_account_number: string;
  remitter_account_name: string;
  description: string;
  debit: number;
  credit: number;
  fee: number;
  vat: number;
  amount: number;
  direction: Direction;
  running_balance: number | null;
  normalized_text: string;
  has_tax: boolean;
  matched_tax: boolean;
  status: Status;
  match_type: MatchType;
  rule_code: string;
  group_id: string | null;
  group_order: number;
  review_group_id: string | null;
  review_group_order: number;
  confidence: number;
  match_reason: string;
  matched_system_id: string | null;
  matched_system_row: number | null;
  review_system_ids: string[];
  review_system_rows: number[];
}

export interface ReconciliationSummary {
  total_system: number;
  total_bank: number;
  matched_system: number;
  review_system: number;
  unmatched_system: number;
  matched_bank: number;
  review_bank: number;
  unmatched_bank: number;
}

export interface ReconciliationResult {
  scanned_at: string;
  system_file: string;
  bank_file: string;
  system_headers: string[];
  bank_headers: string[];
  system_rows: SystemTransaction[];
  bank_rows: BankTransaction[];
  metadata: BankMetadata;
  summary: ReconciliationSummary;
}

export interface HistoryEntry {
  id: number;
  scanned_at: string;
  system_file: string;
  bank_file: string;
  total_system: number;
  total_bank: number;
  matched_system: number;
  review_system: number;
  unmatched_system: number;
  matched_bank: number;
  review_bank: number;
  unmatched_bank: number;
}

export type Theme = "light" | "dark";

export type FileKind = "system" | "bank" | "unknown";

export type StatusFilter =
  | "all"
  | "matched"
  | "matched_exact"
  | "matched_group"
  | "review"
  | "unmatched";

export type FlowFilter = "all" | "income" | "expense" | "tax";

export type ReferenceFilter = "all" | "FT" | "TT" | "ST" | "SK" | "LD" | "HB";

export type MatchKindFilter =
  | "all"
  | "exact"
  | "tax_group"
  | "composite_group"
  | "review_nn_group";

export type ActiveGrid = "system" | "bank";
