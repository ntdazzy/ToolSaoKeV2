// Client-side filter predicates — port từ TransactionsFilterProxyModel.

import type {
  BankTransaction,
  FlowFilter,
  MatchKindFilter,
  ReferenceFilter,
  StatusFilter,
  SystemTransaction,
} from "@/types/models";

export interface FilterCriteria {
  status: StatusFilter;
  flow: FlowFilter;
  reference: ReferenceFilter;
  matchKind: MatchKindFilter;
  search: string;
  dateFrom: string | null;
  dateTo: string | null;
}

type AnyRow = SystemTransaction | BankTransaction;

function rowDate(row: AnyRow): string | null {
  if ("voucher_date" in row) return (row as SystemTransaction).voucher_date;
  const b = row as BankTransaction;
  return b.transaction_date ?? (b.requesting_datetime ? b.requesting_datetime.slice(0, 10) : null);
}

function refTokens(row: AnyRow): string[] {
  // reference_tokens là `#[serde(skip)]` — không sang FE.
  // Suy ra từ normalized_text: tìm prefix trong reference_number / display_values.
  const text = ("description" in row
    ? row.description + " " + row.reference_number
    : row.summary + " " + row.voucher_number
  ).toUpperCase();
  const out: string[] = [];
  for (const prefix of ["FT", "TT", "ST", "SK", "LD", "HB"]) {
    if (text.includes(prefix)) out.push(prefix);
  }
  return out;
}

export function matchesFilter(row: AnyRow, c: FilterCriteria): boolean {
  // Status.
  switch (c.status) {
    case "all":
      break;
    case "matched":
      if (row.status !== "matched") return false;
      break;
    case "matched_exact":
      if (row.status !== "matched" || row.match_type !== "exact") return false;
      break;
    case "matched_group":
      if (row.status !== "matched" || row.match_type !== "group") return false;
      break;
    case "review":
      if (row.status !== "review") return false;
      break;
    case "unmatched":
      if (row.status !== "unmatched") return false;
      break;
  }

  // Flow.
  switch (c.flow) {
    case "all":
      break;
    case "income":
      if (row.direction !== "income") return false;
      break;
    case "expense":
      if (row.direction !== "expense") return false;
      break;
    case "tax":
      if (!row.has_tax && !row.matched_tax) return false;
      break;
  }

  // Reference prefix.
  if (c.reference !== "all") {
    const tokens = refTokens(row);
    if (!tokens.includes(c.reference)) return false;
  }

  // Match kind.
  if (c.matchKind !== "all") {
    const code = row.rule_code;
    const matchKindFor = (() => {
      switch (c.matchKind) {
        case "exact":
          return row.match_type === "exact" && row.status === "matched";
        case "tax_group":
          return code === "tax_vat_group";
        case "composite_group":
          return code === "bank_composite_split";
        case "review_nn_group":
          return code === "review_nn_group" || code === "review_weak_key";
      }
      return true;
    })();
    if (!matchKindFor) return false;
  }

  // Date range.
  const date = rowDate(row);
  if (c.dateFrom && date && date < c.dateFrom) return false;
  if (c.dateTo && date && date > c.dateTo) return false;

  // Search.
  if (c.search.trim()) {
    const needle = c.search.toLowerCase();
    const haystack = [...row.display_values, row.match_reason].join(" ").toLowerCase();
    if (!haystack.includes(needle)) return false;
  }
  return true;
}
