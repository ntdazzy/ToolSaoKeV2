import { useEffect, useState } from "react";
import { useFilterStore } from "@/store/filter";
import { cn } from "@/lib/cn";
import { REFERENCE_TYPE_LABELS } from "@/lib/columns";
import { Select } from "@/components/Select";
import type {
  FlowFilter,
  MatchKindFilter,
  ReferenceFilter,
} from "@/types/models";

const FLOW_OPTS: { key: FlowFilter; label: string }[] = [
  { key: "all", label: "Tất cả chiều" },
  { key: "income", label: "Tiền vào (Thu)" },
  { key: "expense", label: "Tiền ra (Chi)" },
  { key: "tax", label: "Có VAT/Thuế" },
];

const REF_OPTS: { key: ReferenceFilter; label: string }[] = [
  { key: "all", label: "Mọi mã TC" },
  ...(["FT", "TT", "ST", "SK", "LD", "HB"] as const).map((k) => ({
    key: k as ReferenceFilter,
    label: `${k} – ${REFERENCE_TYPE_LABELS[k] ?? k}`,
  })),
];

const MATCHKIND_OPTS: { key: MatchKindFilter; label: string }[] = [
  { key: "all", label: "Mọi kiểu đối chiếu" },
  { key: "exact", label: "Đối chiếu 1 ↔ 1 (chính xác)" },
  { key: "tax_group", label: "Gom phí + VAT (1 hệ thống ↔ nhiều sao kê)" },
  { key: "composite_group", label: "Tách 1 sao kê thành nhiều bút toán" },
  { key: "review_nn_group", label: "Cụm cần kiểm tra (nhiều ↔ nhiều)" },
];

interface ToolbarProps {
  selectionMode: boolean;
  toggleSelectionMode: () => void;
  checkedCount: number;
  onOpenSum: () => void;
  onCopySelected: () => void;
  onExportSelected: () => void;
  onClearSelection: () => void;
}

export function FilterToolbar({
  selectionMode,
  toggleSelectionMode,
  checkedCount,
  onOpenSum,
  onCopySelected,
  onExportSelected,
  onClearSelection,
}: ToolbarProps) {
  const f = useFilterStore();
  const groupingMode = useFilterStore((s) => s.groupingMode);
  const setGroupingMode = useFilterStore((s) => s.setGroupingMode);

  return (
    <div className="rounded-xl bg-bg-card border border-border shadow-sm overflow-hidden">
      {/* Hàng 1 — Search nổi bật + Reset */}
      <div className="flex items-center gap-2 px-3 py-2 border-b border-border/60 bg-bg-subtle/40">
        <div className="text-fg-muted text-sm shrink-0">🔍</div>
        <div className="flex-1 relative">
          <input
            type="search"
            value={f.search}
            onChange={(e) => f.setSearch(e.target.value)}
            placeholder="Tìm trong mọi cột (số bút toán, diễn giải, mã TC, tên TK, …)  —  Ctrl+F để focus nhanh"
            data-search-input
            className="w-full px-3 py-1.5 pr-8 rounded-lg border border-border bg-bg-main text-sm focus:border-accent outline-none transition-colors"
          />
          {f.search && (
            <button
              onClick={() => f.setSearch("")}
              className="absolute right-2 top-1/2 -translate-y-1/2 w-5 h-5 rounded-full hover:bg-bg-hover flex items-center justify-center text-fg-muted text-xs"
              title="Xoá nội dung tìm kiếm"
              aria-label="Clear search"
            >
              ✕
            </button>
          )}
        </div>
        <button
          onClick={f.reset}
          className="px-3 py-1.5 rounded-lg text-xs font-semibold border border-border bg-bg-card hover:bg-bg-hover transition-colors shrink-0"
          title="Xoá tất cả bộ lọc + sort (Ctrl+R)"
        >
          Reset
        </button>
      </div>

      {/* Hàng 2 — các select dropdowns custom + cụm Chọn-để-tính-tổng (phải) */}
      <div className="flex flex-wrap items-center gap-x-3 gap-y-2 px-3 py-2.5 border-b border-border/40">
        <Select
          value={f.flow}
          onChange={f.setFlow}
          options={FLOW_OPTS}
          label="Chiều"
          minWidth={150}
        />
        <Select
          value={f.reference}
          onChange={f.setReference}
          options={REF_OPTS}
          label="Mã TC"
          minWidth={220}
        />
        <Select
          value={f.matchKind}
          onChange={f.setMatchKind}
          options={MATCHKIND_OPTS}
          label="Kiểu khớp"
          minWidth={240}
        />

        {/* Cụm Chọn để tính tổng — đẩy về phải, tách biệt rõ */}
        <div className="ml-auto flex items-center gap-2">
          <div className="h-5 w-px bg-border" />
          <SelectionCluster
            selectionMode={selectionMode}
            toggleSelectionMode={toggleSelectionMode}
            checkedCount={checkedCount}
            onOpenSum={onOpenSum}
            onCopySelected={onCopySelected}
            onExportSelected={onExportSelected}
            onClearSelection={onClearSelection}
          />
        </div>
      </div>

      {/* Hàng 3 — Hiển thị + dates trên 1 hàng riêng cho gọn */}
      <div className="flex flex-wrap items-center gap-x-4 gap-y-2 px-3 py-2.5">
        <label className="flex items-center gap-1.5 text-xs">
          <span className="text-fg-muted font-medium">Hiển thị:</span>
          <SegmentedToggle
            value={groupingMode}
            onChange={setGroupingMode}
            options={[
              { key: "grouped", label: "Theo nhóm" },
              { key: "flat", label: "Đơn lẻ" },
            ]}
          />
        </label>

        <div className="h-5 w-px bg-border" />

        <span className="text-xs text-fg-muted font-medium">Khoảng ngày:</span>
        <DateInput label="Từ" value={f.dateFrom} onChange={f.setDateFrom} />
        <DateInput label="Đến" value={f.dateTo} onChange={f.setDateTo} />
        <DateRangePresets
          dateFrom={f.dateFrom}
          dateTo={f.dateTo}
          onApply={(from, to) => {
            f.setDateFrom(from);
            f.setDateTo(to);
          }}
        />
      </div>
    </div>
  );
}

/**
 * Cụm "Chọn để tính tổng" + dropdown bulk actions khi đã chọn.
 * - Copy text mô tả
 * - Xuất Excel chỉ các dòng đã chọn
 * - Bỏ chọn tất cả
 */
function SelectionCluster({
  selectionMode,
  toggleSelectionMode,
  checkedCount,
  onOpenSum,
  onCopySelected,
  onExportSelected,
  onClearSelection,
}: {
  selectionMode: boolean;
  toggleSelectionMode: () => void;
  checkedCount: number;
  onOpenSum: () => void;
  onCopySelected: () => void;
  onExportSelected: () => void;
  onClearSelection: () => void;
}) {
  const [menuOpen, setMenuOpen] = useState(false);

  // Click outside để close menu
  useEffect(() => {
    if (!menuOpen) return;
    const handler = (e: MouseEvent) => {
      const target = e.target as Element;
      if (!target.closest("[data-bulk-menu]")) setMenuOpen(false);
    };
    document.addEventListener("mousedown", handler);
    return () => document.removeEventListener("mousedown", handler);
  }, [menuOpen]);

  return (
    <div className="rounded-lg border border-border overflow-hidden flex relative" data-bulk-menu>
      <button
        onClick={toggleSelectionMode}
        className={cn(
          "px-3 py-1.5 text-xs font-semibold flex items-center gap-1.5 transition-colors",
          selectionMode
            ? "bg-accent/15 text-accent"
            : "bg-bg-card text-fg-secondary hover:bg-bg-hover"
        )}
        title="Bật cột chọn để tick các dòng và tính tổng"
      >
        <span
          className={cn(
            "w-3.5 h-3.5 rounded-sm border flex items-center justify-center text-[10px] leading-none",
            selectionMode
              ? "bg-accent text-white border-accent"
              : "border-fg-muted"
          )}
        >
          {selectionMode ? "✓" : ""}
        </span>
        <span>Chọn để tính tổng</span>
      </button>
      {selectionMode && (
        <>
          <button
            onClick={onOpenSum}
            disabled={checkedCount === 0}
            className={cn(
              "px-3 py-1.5 text-xs font-semibold flex items-center gap-1.5 transition-colors border-l border-border",
              checkedCount > 0
                ? "bg-accent text-accent-fg hover:opacity-90"
                : "bg-bg-card text-fg-muted cursor-not-allowed opacity-60"
            )}
            title="Tính tổng các dòng đã tick"
          >
            <span>Tính tổng</span>
            {checkedCount > 0 && (
              <span className="bg-black/20 px-1.5 py-0.5 rounded text-[10px] tabular-nums">
                {checkedCount}
              </span>
            )}
          </button>
          <button
            onClick={() => setMenuOpen((v) => !v)}
            disabled={checkedCount === 0}
            className={cn(
              "px-2 py-1.5 text-xs flex items-center transition-colors border-l border-border",
              checkedCount > 0
                ? "bg-bg-card hover:bg-bg-hover text-fg-secondary"
                : "bg-bg-card text-fg-muted cursor-not-allowed opacity-60"
            )}
            title="Hành động hàng loạt"
          >
            <span className="text-[10px]">▼</span>
          </button>
          {menuOpen && checkedCount > 0 && (
            <div className="absolute top-full right-0 mt-1 z-50 rounded-lg border border-border bg-bg-card shadow-lg min-w-[220px] overflow-hidden animate-fade-in">
              <BulkMenuItem
                icon="📋"
                label="Copy mô tả các dòng đã chọn"
                onClick={() => {
                  onCopySelected();
                  setMenuOpen(false);
                }}
              />
              <BulkMenuItem
                icon="📤"
                label="Xuất Excel chỉ dòng đã chọn"
                onClick={() => {
                  onExportSelected();
                  setMenuOpen(false);
                }}
              />
              <div className="border-t border-border my-1" />
              <BulkMenuItem
                icon="✕"
                label="Bỏ chọn tất cả"
                onClick={() => {
                  onClearSelection();
                  setMenuOpen(false);
                }}
              />
            </div>
          )}
        </>
      )}
    </div>
  );
}

function BulkMenuItem({
  icon,
  label,
  onClick,
}: {
  icon: string;
  label: string;
  onClick: () => void;
}) {
  return (
    <button
      onClick={onClick}
      className="w-full px-3 py-2 text-xs text-left flex items-center gap-2 hover:bg-bg-hover transition-colors"
    >
      <span aria-hidden className="text-sm w-5 text-center">
        {icon}
      </span>
      <span>{label}</span>
    </button>
  );
}

function DateRangePresets({
  dateFrom,
  dateTo,
  onApply,
}: {
  dateFrom: string | null;
  dateTo: string | null;
  onApply: (from: string | null, to: string | null) => void;
}) {
  const today = new Date();
  const fmt = (d: Date) => d.toISOString().slice(0, 10);

  const presets: { label: string; from: () => Date; to: () => Date }[] = [
    { label: "Hôm nay", from: () => new Date(today), to: () => new Date(today) },
    {
      label: "Tuần này",
      from: () => {
        const d = new Date(today);
        const day = d.getDay() || 7;
        d.setDate(d.getDate() - day + 1);
        return d;
      },
      to: () => new Date(today),
    },
    {
      label: "Tháng này",
      from: () => new Date(today.getFullYear(), today.getMonth(), 1),
      to: () => new Date(today),
    },
    {
      label: "Tháng trước",
      from: () => new Date(today.getFullYear(), today.getMonth() - 1, 1),
      to: () => new Date(today.getFullYear(), today.getMonth(), 0),
    },
    {
      label: "30 ngày qua",
      from: () => {
        const d = new Date(today);
        d.setDate(d.getDate() - 29);
        return d;
      },
      to: () => new Date(today),
    },
  ];

  return (
    <div className="flex items-center gap-1 ml-1">
      {presets.map((p) => {
        const f = fmt(p.from());
        const t = fmt(p.to());
        const isActive = dateFrom === f && dateTo === t;
        return (
          <button
            key={p.label}
            onClick={() => onApply(f, t)}
            className={cn(
              "px-2 py-1 rounded-md text-[11px] font-medium transition-colors border",
              isActive
                ? "bg-accent text-accent-fg border-accent"
                : "text-fg-secondary border-transparent hover:bg-bg-hover hover:text-fg-primary hover:border-border"
            )}
            title={`Đặt khoảng ngày: ${p.label}`}
          >
            {p.label}
          </button>
        );
      })}
      {(dateFrom || dateTo) && (
        <button
          onClick={() => onApply(null, null)}
          className="px-2 py-1 rounded-md text-[11px] text-fg-muted hover:text-fg-primary"
          title="Xoá khoảng ngày"
        >
          ✕
        </button>
      )}
    </div>
  );
}

function DateInput({
  label,
  value,
  onChange,
}: {
  label: string;
  value: string | null;
  onChange: (v: string | null) => void;
}) {
  return (
    <label className="flex items-center gap-1.5 text-xs">
      <span className="text-fg-muted font-medium">{label}:</span>
      <input
        type="date"
        value={value ?? ""}
        onChange={(e) => onChange(e.target.value || null)}
        className="px-2 py-1.5 rounded-lg border border-border bg-bg-main text-sm focus:border-accent outline-none"
      />
    </label>
  );
}

function SegmentedToggle<T extends string>({
  value,
  onChange,
  options,
}: {
  value: T;
  onChange: (v: T) => void;
  options: { key: T; label: string; title?: string }[];
}) {
  return (
    <div className="rounded-lg border border-border overflow-hidden flex">
      {options.map((o) => {
        const active = o.key === value;
        return (
          <button
            key={o.key}
            onClick={() => onChange(o.key)}
            title={o.title}
            className={cn(
              "px-2.5 py-1 text-xs font-medium transition-colors",
              active
                ? "bg-accent text-accent-fg"
                : "bg-bg-card text-fg-secondary hover:bg-bg-hover"
            )}
          >
            {o.label}
          </button>
        );
      })}
    </div>
  );
}
