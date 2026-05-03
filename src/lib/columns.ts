import type { BankTransaction, SystemTransaction } from "@/types/models";
import { formatDate, formatMoney } from "@/lib/format";

export type AnyRow = SystemTransaction | BankTransaction;
export type Side = "system" | "bank";

export type ColumnKind = "row_num" | "money" | "date" | "text" | "direction" | "status";

export interface ColumnSpec {
  /** Định danh ổn định để lưu sort/state. */
  id: string;
  label: string;
  /** Bề rộng mặc định (px). */
  width: number;
  kind: ColumnKind;
  align?: "left" | "right" | "center";
  /** Cho phép sort theo cột này. */
  sortable?: boolean;
  /** Trả về chuỗi để render. */
  getDisplay: (row: AnyRow) => string;
  /** Trả về giá trị để sort (number cho money/date-as-iso, string cho text). */
  getSortValue: (row: AnyRow) => number | string;
}

const isSystem = (row: AnyRow): row is SystemTransaction => "voucher_date" in row;

/** Lấy display_values theo idx, fallback "". */
function dv(row: AnyRow, idx: number): string {
  return row.display_values[idx] ?? "";
}

/** Sort key cho text: lowercase + trim. */
function txtKey(s: string): string {
  return s.trim().toLowerCase();
}

/** Sort key cho date ISO/YYYY-MM-DD. Trả về số (timestamp) để sort tăng/giảm. */
function dateKey(s: string | null | undefined): number {
  if (!s) return -Infinity;
  const trimmed = s.length > 10 ? s.slice(0, 10) : s;
  const t = Date.parse(trimmed);
  return Number.isNaN(t) ? -Infinity : t;
}

/* ---------- SYSTEM COLUMNS ---------- */

export const SYSTEM_COLUMNS: ColumnSpec[] = [
  {
    id: "row_num",
    label: "#",
    width: 76,
    kind: "row_num",
    align: "center",
    sortable: true,
    getDisplay: (r) => String(r.excel_row),
    getSortValue: (r) => r.excel_row,
  },
  {
    id: "voucher_date",
    label: "Ngày kế toán",
    width: 130,
    kind: "date",
    sortable: true,
    getDisplay: (r) => formatDate(isSystem(r) ? r.voucher_date : null),
    getSortValue: (r) => dateKey(isSystem(r) ? r.voucher_date : null),
  },
  {
    id: "voucher_number",
    label: "Số bút toán",
    width: 150,
    kind: "text",
    sortable: true,
    getDisplay: (r) => (isSystem(r) ? r.voucher_number : ""),
    getSortValue: (r) => txtKey(isSystem(r) ? r.voucher_number : ""),
  },
  {
    id: "summary",
    label: "Diễn giải",
    width: 250,
    kind: "text",
    sortable: true,
    getDisplay: (r) => (isSystem(r) ? r.summary : dv(r, 2)),
    getSortValue: (r) => txtKey(isSystem(r) ? r.summary : dv(r, 2)),
  },
  {
    id: "counterpart_account",
    label: "TK đối ứng",
    width: 200,
    kind: "text",
    sortable: true,
    getDisplay: (r) => (isSystem(r) ? r.counterpart_account : dv(r, 3)),
    getSortValue: (r) => txtKey(isSystem(r) ? r.counterpart_account : ""),
  },
  {
    id: "amount_debit",
    label: "Nợ",
    width: 150,
    kind: "money",
    align: "right",
    sortable: true,
    getDisplay: (r) => (isSystem(r) ? formatMoney(r.amount_debit) : ""),
    getSortValue: (r) => (isSystem(r) ? r.amount_debit : 0),
  },
  {
    id: "amount_credit",
    label: "Có",
    width: 150,
    kind: "money",
    align: "right",
    sortable: true,
    getDisplay: (r) => (isSystem(r) ? formatMoney(r.amount_credit) : ""),
    getSortValue: (r) => (isSystem(r) ? r.amount_credit : 0),
  },
  {
    id: "direction",
    label: "Chiều",
    width: 90,
    kind: "direction",
    align: "center",
    sortable: true,
    getDisplay: (r) => directionLabel(r),
    getSortValue: (r) => directionLabel(r),
  },
  {
    id: "balance",
    label: "Số dư",
    width: 170,
    kind: "money",
    align: "right",
    sortable: true,
    getDisplay: (r) => (isSystem(r) ? formatMoney(r.balance) : ""),
    getSortValue: (r) => (isSystem(r) ? r.balance ?? 0 : 0),
  },
  {
    id: "data_source",
    label: "Người tạo / Nguồn",
    width: 150,
    kind: "text",
    sortable: true,
    getDisplay: (r) => (isSystem(r) ? r.data_source : dv(r, 9)),
    getSortValue: (r) => txtKey(isSystem(r) ? r.data_source : ""),
  },
  {
    id: "status",
    label: "Trạng thái",
    width: 130,
    kind: "status",
    align: "center",
    sortable: true,
    getDisplay: (r) => statusLabel(r),
    getSortValue: (r) => statusOrder(r.status),
  },
];

/* ---------- BANK COLUMNS ---------- */

export const BANK_COLUMNS: ColumnSpec[] = [
  {
    id: "row_num",
    label: "#",
    width: 76,
    kind: "row_num",
    align: "center",
    sortable: true,
    getDisplay: (r) => String(r.excel_row),
    getSortValue: (r) => r.excel_row,
  },
  {
    id: "requesting_datetime",
    label: "Ngày yêu cầu",
    width: 165,
    kind: "date",
    sortable: true,
    getDisplay: (r) => (!isSystem(r) ? formatDateTime(r.requesting_datetime) : ""),
    getSortValue: (r) => (!isSystem(r) ? dateKey(r.requesting_datetime) : 0),
  },
  {
    id: "transaction_date",
    label: "Ngày giao dịch",
    width: 140,
    kind: "date",
    sortable: true,
    getDisplay: (r) => (!isSystem(r) ? formatDate(r.transaction_date) : ""),
    getSortValue: (r) => (!isSystem(r) ? dateKey(r.transaction_date) : 0),
  },
  {
    id: "reference_number",
    label: "Số bút toán / Ref",
    width: 175,
    kind: "text",
    sortable: true,
    getDisplay: (r) => (!isSystem(r) ? r.reference_number : ""),
    getSortValue: (r) => txtKey(!isSystem(r) ? r.reference_number : ""),
  },
  {
    id: "remitter_bank",
    label: "Ngân hàng",
    width: 200,
    kind: "text",
    sortable: true,
    getDisplay: (r) => (!isSystem(r) ? r.remitter_bank : ""),
    getSortValue: (r) => txtKey(!isSystem(r) ? r.remitter_bank : ""),
  },
  {
    id: "remitter_account_number",
    label: "Số tài khoản",
    width: 175,
    kind: "text",
    sortable: true,
    getDisplay: (r) => (!isSystem(r) ? r.remitter_account_number : ""),
    getSortValue: (r) => txtKey(!isSystem(r) ? r.remitter_account_number : ""),
  },
  {
    id: "remitter_account_name",
    label: "Tên tài khoản",
    width: 230,
    kind: "text",
    sortable: true,
    getDisplay: (r) => (!isSystem(r) ? r.remitter_account_name : ""),
    getSortValue: (r) => txtKey(!isSystem(r) ? r.remitter_account_name : ""),
  },
  {
    id: "description",
    label: "Diễn giải",
    width: 260,
    kind: "text",
    sortable: true,
    getDisplay: (r) => (!isSystem(r) ? r.description : ""),
    getSortValue: (r) => txtKey(!isSystem(r) ? r.description : ""),
  },
  {
    id: "direction",
    label: "Chiều",
    width: 80,
    kind: "direction",
    align: "center",
    sortable: true,
    getDisplay: (r) => directionLabel(r),
    getSortValue: (r) => directionLabel(r),
  },
  {
    id: "debit",
    label: "Nợ / Debit",
    width: 150,
    kind: "money",
    align: "right",
    sortable: true,
    getDisplay: (r) => (!isSystem(r) ? formatMoney(r.debit) : ""),
    getSortValue: (r) => (!isSystem(r) ? r.debit : 0),
  },
  {
    id: "credit",
    label: "Có / Credit",
    width: 150,
    kind: "money",
    align: "right",
    sortable: true,
    getDisplay: (r) => (!isSystem(r) ? formatMoney(r.credit) : ""),
    getSortValue: (r) => (!isSystem(r) ? r.credit : 0),
  },
  {
    id: "fee",
    label: "Phí",
    width: 130,
    kind: "money",
    align: "right",
    sortable: true,
    getDisplay: (r) => (!isSystem(r) ? formatMoney(r.fee) : ""),
    getSortValue: (r) => (!isSystem(r) ? r.fee : 0),
  },
  {
    id: "vat",
    label: "VAT / Thuế",
    width: 130,
    kind: "money",
    align: "right",
    sortable: true,
    getDisplay: (r) => (!isSystem(r) ? formatMoney(r.vat) : ""),
    getSortValue: (r) => (!isSystem(r) ? r.vat : 0),
  },
  {
    id: "running_balance",
    label: "Số dư",
    width: 170,
    kind: "money",
    align: "right",
    sortable: true,
    getDisplay: (r) => (!isSystem(r) ? formatMoney(r.running_balance) : ""),
    getSortValue: (r) => (!isSystem(r) ? r.running_balance ?? 0 : 0),
  },
  {
    id: "status",
    label: "Trạng thái",
    width: 130,
    kind: "status",
    align: "center",
    sortable: true,
    getDisplay: (r) => statusLabel(r),
    getSortValue: (r) => statusOrder(r.status),
  },
];

export function getColumns(side: Side): ColumnSpec[] {
  return side === "system" ? SYSTEM_COLUMNS : BANK_COLUMNS;
}

/** Tổng width của tất cả cột data (chưa kèm checkbox/status). */
export function totalColumnsWidth(cols: ColumnSpec[]): number {
  return cols.reduce((acc, c) => acc + c.width, 0);
}

/* ---------- Auto-fit column widths ---------- */
//
// Mục đích: khi bật, cột co lại bám sát content thực tế (sample 200 rows).
//   - Cột text dài bị cap ở max → hiện "…" cho phần thừa.
//   - Cột số / ngày co tới chiều dài lớn nhất + padding nhỏ.
// Lợi ích: hiển thị nhiều cột hơn cùng lúc trên màn hình.

/** Min/max width clamp + char-pixel cho từng kind cột. */
const WIDTH_LIMITS: Record<ColumnKind, { min: number; max: number; charPx: number; padding: number }> = {
  // padding = px-2 cell (16) + 8 buffer
  row_num:   { min: 50,  max: 80,  charPx: 8,   padding: 24 },
  date:      { min: 95,  max: 150, charPx: 7.2, padding: 24 },
  money:     { min: 90,  max: 160, charPx: 8,   padding: 24 },
  text:      { min: 90,  max: 220, charPx: 6.6, padding: 24 },
  direction: { min: 70,  max: 90,  charPx: 7,   padding: 16 },
  status:    { min: 110, max: 140, charPx: 7,   padding: 16 },
};

/**
 * Tính width tối ưu cho từng cột dựa trên content thực tế.
 * Sample tối đa 200 rows để tránh chậm với dataset lớn.
 *
 * Khi bật autofit: cột co lại bám sát content + max-cap → thấy nhiều cột.
 * Khi tắt: dùng width spec mặc định (rộng rãi).
 */
export function computeAutoWidths(
  rows: AnyRow[],
  cols: ColumnSpec[]
): Record<string, number> {
  const out: Record<string, number> = {};
  for (const c of cols) out[c.id] = c.width;

  if (rows.length === 0) return out;

  // Sample
  const SAMPLE_SIZE = 200;
  const step = Math.max(1, Math.floor(rows.length / SAMPLE_SIZE));
  const sample: AnyRow[] = [];
  for (let i = 0; i < rows.length; i += step) {
    sample.push(rows[i]);
    if (sample.length >= SAMPLE_SIZE) break;
  }

  for (const col of cols) {
    const limits = WIDTH_LIMITS[col.kind];
    // Header label có sort arrow ↑↓↕ chiếm thêm ~14px
    const sortArrowPx = col.sortable ? 14 : 0;
    let maxLen = col.label.length;
    for (const r of sample) {
      const v = col.getDisplay(r);
      const len = v.length;
      if (len > maxLen) maxLen = len;
    }
    const computed = Math.ceil(maxLen * limits.charPx + limits.padding + sortArrowPx);
    out[col.id] = Math.max(limits.min, Math.min(limits.max, computed));
  }
  return out;
}

/** Apply width override lên column spec — trả về spec mới với width đã update. */
export function applyAutoWidths(
  cols: ColumnSpec[],
  widths: Record<string, number>
): ColumnSpec[] {
  return cols.map((c) => ({
    ...c,
    width: widths[c.id] ?? c.width,
  }));
}

/** Hiển thị "Thu" / "Chi" thân thiện. */
function directionLabel(r: AnyRow): string {
  return r.direction === "income" ? "Thu" : "Chi";
}

/** Label hiển thị cho status. */
function statusLabel(r: AnyRow): string {
  if (r.status === "matched") {
    return r.match_type === "group" ? "Khớp nhóm" : "Khớp";
  }
  if (r.status === "review") return "Cần kiểm tra";
  return "Chưa khớp";
}

/** Order số học cho sort: matched < review < unmatched. */
function statusOrder(status: string): number {
  switch (status) {
    case "matched":
      return 0;
    case "review":
      return 1;
    case "unmatched":
      return 2;
    default:
      return 3;
  }
}

function formatDateTime(s: string | null | undefined): string {
  if (!s) return "—";
  // RFC3339 hoặc YYYY-MM-DD HH:mm:ss
  const m = s.match(/^(\d{4}-\d{2}-\d{2})[T ]?(\d{2}:\d{2})/);
  if (m) {
    const [, ymd, hm] = m;
    const [y, mo, d] = ymd.split("-");
    return `${d}/${mo}/${y} ${hm}`;
  }
  return formatDate(s);
}

/* ---------- Sort ---------- */

export function sortRows(
  rows: AnyRow[],
  cols: ColumnSpec[],
  sortColumn: string | null,
  sortDir: "asc" | "desc" | null
): AnyRow[] {
  if (!sortColumn || !sortDir) return rows;
  const col = cols.find((c) => c.id === sortColumn);
  if (!col) return rows;
  const sign = sortDir === "asc" ? 1 : -1;
  const sorted = [...rows].sort((a, b) => {
    const av = col.getSortValue(a);
    const bv = col.getSortValue(b);
    if (typeof av === "number" && typeof bv === "number") {
      return (av - bv) * sign;
    }
    const as = String(av);
    const bs = String(bv);
    if (as < bs) return -1 * sign;
    if (as > bs) return 1 * sign;
    return 0;
  });
  return sorted;
}

/* ---------- Mã TC labels ---------- */

export const REFERENCE_TYPE_LABELS: Record<string, string> = {
  FT: "Chuyển khoản qua Telex/SWIFT",
  TT: "Lệnh chi (chuyển tiền điện)",
  ST: "Sao kê / kết chuyển nội bộ",
  SK: "Sổ kê tay",
  LD: "Khoản vay / giải ngân",
  HB: "Home Banking / Ngân hàng điện tử",
};

export function formatReferenceLabel(prefix: string): string {
  const desc = REFERENCE_TYPE_LABELS[prefix];
  return desc ? `${prefix} – ${desc}` : prefix;
}

/* ---------- Group label đẹp hơn ---------- */

/**
 * Convert group_id raw → label thân thiện.
 *  VAT-0001 → "Nhóm phí + VAT #1"
 *  CMP-0001 → "Tách bút toán composite #1"
 *  R-0001   → "Cụm cần kiểm tra #1"
 */
export function prettyGroupLabel(groupId: string): { name: string; serial: string } {
  const m = groupId.match(/^([A-Z]+)-?(\d+)$/);
  if (!m) return { name: "Nhóm", serial: groupId };
  const [, prefix, num] = m;
  const serial = `#${parseInt(num, 10)}`;
  switch (prefix) {
    case "VAT":
      return { name: "Phí + VAT", serial };
    case "CMP":
      return { name: "Tách composite", serial };
    case "R":
      return { name: "Cần kiểm tra", serial };
    default:
      return { name: prefix, serial };
  }
}
