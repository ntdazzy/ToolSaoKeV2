import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { useScanStore } from "@/store/scan";
import type { BankTransaction, SystemTransaction } from "@/types/models";
import { formatDate, formatMoney } from "@/lib/format";
import { cn } from "@/lib/cn";

interface Props {
  /** Row được hover (system or bank). */
  row: SystemTransaction | BankTransaction;
  /** Anchor element (row DOM) để position popover. */
  anchor: HTMLElement;
  onClose: () => void;
}

const isSystem = (
  r: SystemTransaction | BankTransaction
): r is SystemTransaction => "voucher_date" in r;

/**
 * Hover preview: hiện popup nhỏ với counterpart row của bên kia.
 * Trả về null nếu không có counterpart (row chưa matched / unmatched).
 */
export function HoverPreview({ row, anchor, onClose }: Props) {
  const result = useScanStore((s) => s.result);
  const popupRef = useRef<HTMLDivElement>(null);
  const [pos, setPos] = useState<{ top: number; left: number; placement: "right" | "left" } | null>(null);

  // Lookup counterpart
  const counterpart = (() => {
    if (!result) return null;
    if (isSystem(row)) {
      if (row.matched_bank_id) {
        return result.bank_rows.find((b) => b.row_id === row.matched_bank_id) ?? null;
      }
      // Group / review group: lấy first member of bank side
      const gid = row.group_id ?? row.review_group_id;
      if (gid) {
        return result.bank_rows.find(
          (b) => b.group_id === gid || b.review_group_id === gid
        ) ?? null;
      }
      return null;
    }
    if (row.matched_system_id) {
      return result.system_rows.find((s) => s.row_id === row.matched_system_id) ?? null;
    }
    const gid = row.group_id ?? row.review_group_id;
    if (gid) {
      return result.system_rows.find(
        (s) => s.group_id === gid || s.review_group_id === gid
      ) ?? null;
    }
    return null;
  })();

  useLayoutEffect(() => {
    if (!counterpart) return;
    const rect = anchor.getBoundingClientRect();
    const POPUP_WIDTH = 360;
    const POPUP_HEIGHT_GUESS = 180;
    const margin = 12;
    // Placement preference: right of row, falling back to left if no space
    let left = rect.right + 8;
    let placement: "right" | "left" = "right";
    if (left + POPUP_WIDTH > window.innerWidth - margin) {
      placement = "left";
      left = rect.left - POPUP_WIDTH - 8;
    }
    if (left < margin) left = margin;
    let top = rect.top + rect.height / 2 - POPUP_HEIGHT_GUESS / 2;
    if (top + POPUP_HEIGHT_GUESS > window.innerHeight - margin) {
      top = window.innerHeight - POPUP_HEIGHT_GUESS - margin;
    }
    if (top < margin) top = margin;
    setPos({ top, left, placement });
  }, [anchor, counterpart]);

  // Close khi anchor không còn (row recycled), hoặc Escape
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, [onClose]);

  if (!counterpart || !pos) return null;

  return createPortal(
    <div
      ref={popupRef}
      className={cn(
        "rounded-lg border border-border bg-bg-card shadow-xl p-3 text-xs animate-fade-in",
        "pointer-events-none" // Cho phép hover xuyên qua, không "ăn" mouse events
      )}
      style={{
        position: "fixed",
        top: pos.top,
        left: pos.left,
        width: 360,
        zIndex: 999,
      }}
    >
      <div className="text-[10px] uppercase tracking-wider text-fg-muted font-bold mb-1">
        {isSystem(counterpart) ? "↔ Hệ thống" : "↔ Sao kê"} · dòng #{counterpart.excel_row}
      </div>
      {isSystem(counterpart) ? (
        <SystemPreview row={counterpart} />
      ) : (
        <BankPreview row={counterpart} />
      )}
    </div>,
    document.body
  );
}

function SystemPreview({ row }: { row: SystemTransaction }) {
  return (
    <div className="space-y-1">
      <KV label="Ngày" value={formatDate(row.voucher_date)} />
      <KV label="Số bút toán" value={row.voucher_number} />
      <KV label="Diễn giải" value={row.summary} />
      <KV label="TK đối ứng" value={row.counterpart_account} />
      <KV
        label="Tiền"
        value={formatMoney(row.amount)}
        valueClass={
          row.direction === "income"
            ? "text-chip-matched-fg"
            : "text-chip-unmatched-fg"
        }
      />
    </div>
  );
}

function BankPreview({ row }: { row: BankTransaction }) {
  return (
    <div className="space-y-1">
      <KV label="Ngày GD" value={formatDate(row.transaction_date)} />
      <KV label="Mã GD" value={row.reference_number} />
      <KV label="Ngân hàng" value={row.remitter_bank} />
      <KV label="Tên TK" value={row.remitter_account_name} />
      <KV label="Diễn giải" value={row.description} />
      <KV
        label="Tiền"
        value={formatMoney(row.amount)}
        valueClass={
          row.direction === "income"
            ? "text-chip-matched-fg"
            : "text-chip-unmatched-fg"
        }
      />
    </div>
  );
}

function KV({
  label,
  value,
  valueClass,
}: {
  label: string;
  value: string | null | undefined;
  valueClass?: string;
}) {
  return (
    <div className="grid grid-cols-[80px_1fr] gap-2 items-baseline">
      <div className="text-[10px] uppercase tracking-wider text-fg-muted shrink-0">
        {label}
      </div>
      <div className={cn("font-medium break-words", valueClass)}>
        {value || "—"}
      </div>
    </div>
  );
}
