import { useMemo, useState } from "react";
import type { BankTransaction, ReconciliationResult, SystemTransaction } from "@/types/models";
import { formatVnd, formatDate } from "@/lib/format";
import { cn } from "@/lib/cn";

interface Props {
  result: ReconciliationResult;
  selected: SystemTransaction | BankTransaction;
  onClose: () => void;
}

const isSystem = (r: SystemTransaction | BankTransaction): r is SystemTransaction =>
  "voucher_date" in r;

export function PairDialog({ result, selected, onClose }: Props) {
  // Gom tất cả system + bank rows thuộc cùng nhóm/cặp với selected.
  const { systemRows, bankRows, kind, groupId } = useMemo(
    () => collectRelatedRows(result, selected),
    [result, selected]
  );

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center p-6 bg-black/40 backdrop-blur-sm animate-fade-in"
      onClick={onClose}
    >
      <div
        className="bg-bg-card rounded-2xl shadow-lg border border-border w-full max-w-6xl max-h-[88vh] overflow-hidden flex flex-col animate-scale-in"
        onClick={(e) => e.stopPropagation()}
      >
        {/* Header */}
        <div className="flex items-center justify-between px-5 py-3 border-b border-border bg-bg-subtle">
          <div className="flex items-center gap-2">
            <h3 className="font-semibold text-base">Chi tiết đối soát</h3>
            <KindBadge kind={kind} groupId={groupId} />
            <span className="text-xs text-fg-muted">·</span>
            <span className="text-xs text-fg-muted">
              {systemRows.length} dòng hệ thống ↔ {bankRows.length} dòng sao kê
            </span>
            <span className="text-xs text-fg-muted">·</span>
            <span className="text-xs">
              Độ tin cậy:{" "}
              <span className="font-semibold tabular-nums">
                {selected.confidence}/100
              </span>
            </span>
          </div>
          <button
            onClick={onClose}
            className="px-3 py-1.5 rounded-lg text-xs font-medium border border-border hover:bg-bg-hover"
          >
            Đóng (Esc)
          </button>
        </div>

        {/* Body — 2 cột song song. Dùng flex thay grid để mỗi panel có
             min-h-0 (cho phép overflow-auto bên trong hoạt động). Trên màn nhỏ
             (< lg) thì stack dọc, có thể scroll outer. */}
        <div className="flex-1 min-h-0 flex flex-col lg:flex-row gap-3 p-4 overflow-auto lg:overflow-hidden">
          <SidePanel
            title="Hệ thống"
            count={systemRows.length}
            rows={systemRows}
            maxRows={Math.max(systemRows.length, bankRows.length)}
            highlightedId={isSystem(selected) ? selected.row_id : null}
            renderRow={(r) => <SystemRowCard row={r as SystemTransaction} />}
          />
          <SidePanel
            title="Sao kê"
            count={bankRows.length}
            rows={bankRows}
            maxRows={Math.max(systemRows.length, bankRows.length)}
            highlightedId={!isSystem(selected) ? selected.row_id : null}
            renderRow={(r) => <BankRowCard row={r as BankTransaction} />}
          />
        </div>

        {/* Footer: Lý do match + tổng tiền */}
        <div className="border-t border-border bg-bg-subtle/50 p-4 space-y-2">
          <TotalsSummary system={systemRows} bank={bankRows} />
          {selected.match_reason && <ReasonBlock reason={selected.match_reason} />}
        </div>
      </div>
    </div>
  );
}

/* ---------- Logic gom rows ---------- */

type RowKind = "exact" | "group" | "review" | "single";

function collectRelatedRows(
  result: ReconciliationResult,
  selected: SystemTransaction | BankTransaction
): {
  systemRows: SystemTransaction[];
  bankRows: BankTransaction[];
  kind: RowKind;
  groupId: string | null;
} {
  const sysList = result.system_rows;
  const bankList = result.bank_rows;

  // Helper kiểm tra membership group/review_group.
  const sysInGroup = (gid: string) =>
    sysList.filter((r) => r.group_id === gid || r.review_group_id === gid);
  const bankInGroup = (gid: string) =>
    bankList.filter((r) => r.group_id === gid || r.review_group_id === gid);

  // Ưu tiên 1: nếu selected có group_id (matched group) → lấy toàn bộ thành viên.
  const groupId = selected.group_id ?? null;
  if (groupId) {
    return {
      systemRows: sysInGroup(groupId),
      bankRows: bankInGroup(groupId),
      kind: "group",
      groupId,
    };
  }

  // Ưu tiên 2: review_group → cụm cần kiểm tra.
  const reviewId = selected.review_group_id ?? null;
  if (reviewId) {
    return {
      systemRows: sysInGroup(reviewId),
      bankRows: bankInGroup(reviewId),
      kind: "review",
      groupId: reviewId,
    };
  }

  // Ưu tiên 3: 1-1 exact (matched_xxx_id).
  const sysRows: SystemTransaction[] = [];
  const bankRows: BankTransaction[] = [];

  if (isSystem(selected)) {
    sysRows.push(selected);
    if (selected.matched_bank_id) {
      const m = bankList.find((r) => r.row_id === selected.matched_bank_id);
      if (m) bankRows.push(m);
    }
    for (const id of selected.review_bank_ids ?? []) {
      const m = bankList.find((r) => r.row_id === id);
      if (m && !bankRows.includes(m)) bankRows.push(m);
    }
  } else {
    bankRows.push(selected);
    if (selected.matched_system_id) {
      const m = sysList.find((r) => r.row_id === selected.matched_system_id);
      if (m) sysRows.push(m);
    }
    for (const id of selected.review_system_ids ?? []) {
      const m = sysList.find((r) => r.row_id === id);
      if (m && !sysRows.includes(m)) sysRows.push(m);
    }
  }

  const kind: RowKind =
    selected.match_type === "exact"
      ? "exact"
      : sysRows.length + bankRows.length > 1
      ? "review"
      : "single";

  return { systemRows: sysRows, bankRows, kind, groupId: null };
}

/* ---------- Side panel ---------- */

function SidePanel({
  title,
  count,
  rows,
  highlightedId,
  renderRow,
  /** Số dòng tối đa giữa 2 panel — dùng pad placeholder cho panel ngắn hơn */
  maxRows,
}: {
  title: string;
  count: number;
  rows: (SystemTransaction | BankTransaction)[];
  highlightedId: string | null;
  renderRow: (r: SystemTransaction | BankTransaction) => React.ReactNode;
  maxRows: number;
}) {
  // Pad placeholder để 2 bên cùng số card → equal-height visual.
  const padCount = Math.max(0, maxRows - rows.length);
  return (
    <div className="rounded-xl border border-border bg-bg-subtle/30 flex flex-col min-w-0 lg:flex-1 lg:min-h-0 lg:overflow-hidden">
      <div className="px-3 py-2 bg-bg-subtle border-b border-border flex items-center justify-between shrink-0">
        <div className="text-xs font-bold uppercase tracking-wider">{title}</div>
        <div className="text-[10px] text-fg-muted">{count} dòng</div>
      </div>
      {/* Trên lg: panel có overflow-auto riêng, trên màn nhỏ render thẳng để outer cuộn */}
      <div className="p-2 space-y-2 lg:flex-1 lg:min-h-0 lg:overflow-auto">
        {rows.length === 0 && padCount === 0 ? (
          <div className="text-xs text-fg-muted text-center py-6">
            Không có dòng đối ứng
          </div>
        ) : (
          <>
            {rows.map((r) => (
              <div
                key={r.row_id}
                className={cn(
                  "transition-all",
                  r.row_id === highlightedId && "ring-2 ring-accent rounded-xl"
                )}
              >
                {renderRow(r)}
              </div>
            ))}
            {/* Placeholder cards để cân bằng số dòng giữa 2 panel */}
            {Array.from({ length: padCount }).map((_, i) => (
              <PlaceholderCard key={`pad-${i}`} />
            ))}
          </>
        )}
      </div>
    </div>
  );
}

/** Card rỗng để pad — match chiều cao card thật (~180-200px). */
function PlaceholderCard() {
  return (
    <div className="rounded-xl bg-bg-card/40 border border-dashed border-border/60 p-3 text-xs text-fg-muted text-center min-h-[180px] flex items-center justify-center">
      <div className="opacity-60">— Không có giao dịch đối ứng —</div>
    </div>
  );
}

/* ---------- Row cards ---------- */

function SystemRowCard({ row }: { row: SystemTransaction }) {
  return (
    <div className="rounded-xl bg-bg-card border border-border p-3 text-xs">
      <div className="flex items-center gap-2 mb-2">
        <span className="text-[10px] uppercase tracking-wider text-fg-muted">
          Dòng #{row.excel_row}
        </span>
        <DirChip dir={row.direction} />
        <span className="ml-auto text-[10px] text-fg-muted">
          {row.data_source}
        </span>
      </div>
      <div className="grid grid-cols-2 gap-x-3 gap-y-1.5">
        <Field label="Ngày kế toán" value={formatDate(row.voucher_date)} />
        <Field label="Số bút toán" value={row.voucher_number} />
        <Field label="Diễn giải" value={row.summary} span />
        <Field label="TK đối ứng" value={row.counterpart_account} span />
        <Field
          label="Nợ / Có"
          value={`${row.amount_debit ? formatVnd(row.amount_debit) : "—"} / ${
            row.amount_credit ? formatVnd(row.amount_credit) : "—"
          }`}
        />
        <Field
          label="Số dư"
          value={row.balance != null ? formatVnd(row.balance) : "—"}
        />
        <AmountField amount={row.amount} direction={row.direction} />
      </div>
    </div>
  );
}

function BankRowCard({ row }: { row: BankTransaction }) {
  return (
    <div className="rounded-xl bg-bg-card border border-border p-3 text-xs">
      <div className="flex items-center gap-2 mb-2">
        <span className="text-[10px] uppercase tracking-wider text-fg-muted">
          Dòng #{row.excel_row}
        </span>
        <DirChip dir={row.direction} />
        <span className="ml-auto font-mono text-[10px] text-fg-muted truncate max-w-[160px]">
          {row.reference_number}
        </span>
      </div>
      <div className="grid grid-cols-2 gap-x-3 gap-y-1.5">
        <Field label="Ngày GD" value={formatDate(row.transaction_date)} />
        <Field label="Ngân hàng đối tác" value={row.remitter_bank} />
        <Field label="Diễn giải" value={row.description} span />
        <Field label="Tên TK" value={row.remitter_account_name} />
        <Field label="Số TK" value={row.remitter_account_number} />
        <Field
          label="Nợ / Có"
          value={`${row.debit ? formatVnd(row.debit) : "—"} / ${
            row.credit ? formatVnd(row.credit) : "—"
          }`}
        />
        <Field
          label="Phí + VAT"
          value={
            row.fee || row.vat
              ? `${formatVnd(row.fee)} + ${formatVnd(row.vat)}`
              : "—"
          }
        />
        <AmountField amount={row.amount} direction={row.direction} />
      </div>
    </div>
  );
}

function Field({
  label,
  value,
  span,
}: {
  label: string;
  value: string | null | undefined;
  span?: boolean;
}) {
  return (
    <div className={span ? "col-span-2" : ""}>
      <div className="text-[10px] uppercase tracking-wider text-fg-muted">
        {label}
      </div>
      <div className="font-medium break-words" title={value || "—"}>
        {value || "—"}
      </div>
    </div>
  );
}

function AmountField({ amount, direction }: { amount: number; direction: string }) {
  return (
    <div className="col-span-2 mt-1 pt-2 border-t border-border/60">
      <div className="text-[10px] uppercase tracking-wider text-fg-muted">
        Tổng
      </div>
      <div
        className={cn(
          "tabular-nums font-bold text-base",
          direction === "income" ? "text-chip-matched-fg" : "text-chip-unmatched-fg"
        )}
      >
        {direction === "income" ? "+" : "−"}
        {formatVnd(amount)}
      </div>
    </div>
  );
}

function DirChip({ dir }: { dir: string }) {
  const isIncome = dir === "income";
  return (
    <span
      className={cn(
        "px-1.5 py-0.5 rounded text-[9px] font-bold border",
        isIncome
          ? "bg-chip-matched/40 text-chip-matched-fg border-chip-matched-fg/40"
          : "bg-chip-unmatched/40 text-chip-unmatched-fg border-chip-unmatched-fg/40"
      )}
    >
      {isIncome ? "↓ Thu" : "↑ Chi"}
    </span>
  );
}

function KindBadge({ kind, groupId }: { kind: RowKind; groupId: string | null }) {
  const label =
    kind === "exact"
      ? "Khớp 1 ↔ 1"
      : kind === "group"
      ? `Khớp theo nhóm${groupId ? ` ${groupId}` : ""}`
      : kind === "review"
      ? `Cần kiểm tra${groupId ? ` ${groupId}` : ""}`
      : "Đơn lẻ";
  const cls =
    kind === "exact" || kind === "group"
      ? "bg-chip-matched text-chip-matched-fg"
      : kind === "review"
      ? "bg-chip-review text-chip-review-fg"
      : "bg-bg-subtle text-fg-secondary";
  return (
    <span
      className={cn(
        "px-2 py-0.5 rounded-md text-[10px] font-bold uppercase tracking-wider",
        cls
      )}
    >
      {label}
    </span>
  );
}

/* ---------- Tổng kết ---------- */

function TotalsSummary({
  system,
  bank,
}: {
  system: SystemTransaction[];
  bank: BankTransaction[];
}) {
  const sysSum = system.reduce((acc, r) => acc + r.amount, 0);
  const bankSum = bank.reduce((acc, r) => acc + r.amount, 0);
  const diff = sysSum - bankSum;
  return (
    <div className="grid grid-cols-3 gap-3">
      <SumCell label="Tổng hệ thống" value={sysSum} />
      <SumCell label="Tổng sao kê" value={bankSum} />
      <SumCell
        label="Chênh lệch"
        value={diff}
        emphasize={diff !== 0}
        signColor
      />
    </div>
  );
}

function SumCell({
  label,
  value,
  emphasize,
  signColor,
}: {
  label: string;
  value: number;
  emphasize?: boolean;
  signColor?: boolean;
}) {
  return (
    <div
      className={cn(
        "rounded-lg border p-2",
        emphasize && value !== 0
          ? "bg-chip-review/20 border-chip-review-fg/40"
          : "bg-bg-card border-border"
      )}
    >
      <div className="text-[10px] uppercase tracking-wider text-fg-muted">
        {label}
      </div>
      <div
        className={cn(
          "tabular-nums font-bold text-sm",
          signColor && value > 0 && "text-chip-matched-fg",
          signColor && value < 0 && "text-chip-unmatched-fg"
        )}
      >
        {signColor && value > 0 ? "+" : ""}
        {formatVnd(value) || "0"}
      </div>
    </div>
  );
}

/* ---------- Lý do match collapsible ---------- */

function ReasonBlock({ reason }: { reason: string }) {
  const [open, setOpen] = useState(false);
  const lines = reason.split("\n").filter((s) => s.trim().length > 0);
  const summary = lines[0] ?? reason;
  return (
    <div className="rounded-lg bg-bg-card border border-border overflow-hidden">
      <button
        onClick={() => setOpen((v) => !v)}
        className="w-full flex items-center gap-2 px-3 py-2 text-left hover:bg-bg-hover transition-colors"
      >
        <span
          className={cn(
            "text-xs text-fg-muted shrink-0 transition-transform inline-block w-3",
            open && "rotate-90"
          )}
        >
          ▶
        </span>
        <div className="flex-1 min-w-0">
          <div className="text-[10px] uppercase tracking-wider text-fg-muted">
            Lý do dò khớp {lines.length > 1 && `(${lines.length} điểm)`}
          </div>
          <div className="text-xs font-medium truncate">{summary}</div>
        </div>
        <span className="text-[10px] text-fg-muted shrink-0">
          {open ? "Thu gọn" : "Xem đầy đủ"}
        </span>
      </button>
      {open && (
        <ul className="px-3 pb-3 pt-1 space-y-1 text-xs border-t border-border/60">
          {lines.map((line, i) => (
            <li key={i} className="flex gap-2">
              <span className="text-fg-muted shrink-0">·</span>
              <span className="whitespace-pre-wrap">{line}</span>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
