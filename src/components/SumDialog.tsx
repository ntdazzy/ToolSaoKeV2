import { useMemo } from "react";
import { useFilterStore } from "@/store/filter";
import { useScanStore } from "@/store/scan";
import { formatMoney } from "@/lib/format";
import { cn } from "@/lib/cn";
import type { BankTransaction, SystemTransaction } from "@/types/models";

interface Props {
  onClose: () => void;
}

type AnyRow = SystemTransaction | BankTransaction;

/**
 * Popup tính toán cho các dòng đang được tick.
 * - Cộng / trừ theo direction (Thu = +, Chi = -)
 * - Tổng tuyệt đối
 * - Trung bình
 * - Có thể switch giữa "amount" và "debit/credit/fee/vat"
 */
export function SumDialog({ onClose }: Props) {
  const checkedRows = useFilterStore((s) => s.checkedRows);
  const activeGrid = useFilterStore((s) => s.activeGrid);
  const result = useScanStore((s) => s.result);
  const clearChecked = useFilterStore((s) => s.clearChecked);

  const selectedRows = useMemo(() => {
    if (!result) return [] as AnyRow[];
    const out: AnyRow[] = [];
    const pool: AnyRow[] =
      activeGrid === "system" ? result.system_rows : result.bank_rows;
    for (const r of pool) {
      const key = `${activeGrid}:${r.row_id}`;
      if (checkedRows.has(key)) out.push(r);
    }
    return out;
  }, [checkedRows, activeGrid, result]);

  const stats = useMemo(() => calcStats(selectedRows, activeGrid), [selectedRows, activeGrid]);

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center p-6 bg-black/40 backdrop-blur-sm animate-fade-in"
      onClick={onClose}
    >
      <div
        className="bg-bg-card rounded-2xl shadow-lg border border-border w-full max-w-2xl max-h-[80vh] overflow-hidden flex flex-col animate-scale-in"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center justify-between px-5 py-3 border-b border-border">
          <div>
            <h3 className="font-semibold text-base">Tính tổng giao dịch đã chọn</h3>
            <p className="text-xs text-fg-muted">
              {selectedRows.length} dòng được chọn · phía {activeGrid === "system" ? "Hệ thống" : "Sao kê"}
            </p>
          </div>
          <button
            onClick={onClose}
            className="px-3 py-1.5 rounded-lg text-xs font-medium border border-border hover:bg-bg-hover"
          >
            Đóng
          </button>
        </div>

        <div className="flex-1 overflow-auto p-5 space-y-3">
          {selectedRows.length === 0 ? (
            <div className="text-sm text-fg-muted py-8 text-center">
              Chưa có dòng nào được tick. Hãy bật chế độ "Chọn để tính tổng" và tick các dòng cần cộng.
            </div>
          ) : (
            <>
              <SumCard
                label="Tổng tuyệt đối (cộng tất cả số tiền)"
                value={stats.absSum}
                emphasis
              />
              <div className="grid grid-cols-2 gap-3">
                <SumCard label="Tổng Thu (income)" value={stats.income} positive />
                <SumCard label="Tổng Chi (expense)" value={stats.expense} negative />
              </div>
              <SumCard
                label="Net = Thu − Chi"
                value={stats.net}
                positive={stats.net > 0}
                negative={stats.net < 0}
              />
              <div className="grid grid-cols-2 gap-3">
                <SumCard label="Số dòng" value={selectedRows.length} mode="count" />
                <SumCard
                  label="Trung bình / dòng"
                  value={selectedRows.length > 0 ? Math.round(stats.absSum / selectedRows.length) : 0}
                />
              </div>

              {activeGrid === "bank" && (
                <div className="mt-4 pt-3 border-t border-border">
                  <div className="text-xs font-semibold uppercase tracking-wider text-fg-muted mb-2">
                    Chi tiết cột (Sao kê)
                  </div>
                  <div className="grid grid-cols-2 gap-3">
                    <SumCard label="Tổng Nợ (debit)" value={stats.debit} />
                    <SumCard label="Tổng Có (credit)" value={stats.credit} />
                    <SumCard label="Tổng Phí" value={stats.fee} />
                    <SumCard label="Tổng VAT" value={stats.vat} />
                  </div>
                </div>
              )}

              {activeGrid === "system" && (
                <div className="mt-4 pt-3 border-t border-border">
                  <div className="text-xs font-semibold uppercase tracking-wider text-fg-muted mb-2">
                    Chi tiết cột (Hệ thống)
                  </div>
                  <div className="grid grid-cols-2 gap-3">
                    <SumCard label="Tổng Nợ" value={stats.debit} />
                    <SumCard label="Tổng Có" value={stats.credit} />
                  </div>
                </div>
              )}

              <details className="mt-4 pt-3 border-t border-border">
                <summary className="text-xs font-semibold uppercase tracking-wider text-fg-muted cursor-pointer">
                  Danh sách dòng đã chọn ({selectedRows.length})
                </summary>
                <div className="mt-2 space-y-1 text-xs max-h-60 overflow-auto">
                  {selectedRows.map((r) => (
                    <div
                      key={r.row_id}
                      className="flex items-center justify-between gap-2 px-2 py-1 rounded bg-bg-subtle"
                    >
                      <span className="font-mono text-fg-muted">#{r.excel_row}</span>
                      <span className="flex-1 truncate">
                        {"summary" in r ? r.summary : r.description}
                      </span>
                      <span
                        className={cn(
                          "tabular-nums font-semibold",
                          r.direction === "income" ? "text-chip-matched-fg" : "text-chip-unmatched-fg"
                        )}
                      >
                        {r.direction === "income" ? "+" : "−"}
                        {formatMoney(r.amount)}
                      </span>
                    </div>
                  ))}
                </div>
              </details>
            </>
          )}
        </div>

        <div className="flex items-center justify-end gap-2 px-5 py-3 border-t border-border">
          {selectedRows.length > 0 && (
            <button
              onClick={() => {
                clearChecked();
                onClose();
              }}
              className="px-3 py-1.5 rounded-lg text-xs font-medium border border-border hover:bg-bg-hover"
            >
              Bỏ chọn tất cả
            </button>
          )}
          <button
            onClick={onClose}
            className="px-3 py-1.5 rounded-lg text-xs font-medium bg-accent text-accent-fg hover:opacity-90"
          >
            Xong
          </button>
        </div>
      </div>
    </div>
  );
}

function SumCard({
  label,
  value,
  positive,
  negative,
  emphasis,
  mode = "money",
}: {
  label: string;
  value: number;
  positive?: boolean;
  negative?: boolean;
  emphasis?: boolean;
  mode?: "money" | "count";
}) {
  const display =
    mode === "count" ? value.toLocaleString("en-US") : formatMoney(value) || "0";
  return (
    <div
      className={cn(
        "rounded-xl border p-3",
        emphasis ? "bg-accent/5 border-accent/40" : "bg-bg-subtle border-border"
      )}
    >
      <div className="text-[10px] uppercase tracking-wider text-fg-muted mb-1">{label}</div>
      <div
        className={cn(
          "tabular-nums font-bold",
          emphasis ? "text-lg" : "text-base",
          positive && "text-chip-matched-fg",
          negative && "text-chip-unmatched-fg"
        )}
      >
        {display}
      </div>
    </div>
  );
}

interface Stats {
  absSum: number;
  income: number;
  expense: number;
  net: number;
  debit: number;
  credit: number;
  fee: number;
  vat: number;
}

function calcStats(rows: AnyRow[], side: "system" | "bank"): Stats {
  let income = 0;
  let expense = 0;
  let debit = 0;
  let credit = 0;
  let fee = 0;
  let vat = 0;

  for (const r of rows) {
    if (r.direction === "income") income += r.amount;
    else expense += r.amount;

    if (side === "system") {
      const s = r as SystemTransaction;
      debit += s.amount_debit ?? 0;
      credit += s.amount_credit ?? 0;
    } else {
      const b = r as BankTransaction;
      debit += b.debit ?? 0;
      credit += b.credit ?? 0;
      fee += b.fee ?? 0;
      vat += b.vat ?? 0;
    }
  }

  return {
    absSum: income + expense,
    income,
    expense,
    net: income - expense,
    debit,
    credit,
    fee,
    vat,
  };
}
