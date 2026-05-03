import { useDeferredValue, useMemo, useRef, useState } from "react";
import { useVirtualizer } from "@tanstack/react-virtual";
import { useFilterStore } from "@/store/filter";
import { useSettingsStore } from "@/store/settings";
import { matchesFilter } from "@/lib/filter";
import { cn } from "@/lib/cn";
import { TopProgressBar } from "@/components/TopProgressBar";
import { ColumnFilterPopover } from "@/components/ColumnFilterPopover";
import { HoverPreview } from "@/components/HoverPreview";
import { formatMoney } from "@/lib/format";
import {
  type AnyRow,
  type ColumnSpec,
  type Side,
  applyAutoWidths,
  computeAutoWidths,
  getColumns,
  prettyGroupLabel,
  sortRows,
  totalColumnsWidth,
} from "@/lib/columns";

interface Props {
  rows: AnyRow[];
  onOpenPair?: (row: AnyRow) => void;
  side: Side;
}

type DisplayItem =
  | { kind: "single"; row: AnyRow }
  | {
      kind: "group_header";
      groupKey: string;
      groupId: string;
      groupKindLabel: string;
      headerRow: AnyRow;
      children: AnyRow[];
      expanded: boolean;
    }
  | { kind: "group_child"; row: AnyRow; groupKey: string }
  | { kind: "section"; label: string };

const SELECT_COL_WIDTH = 40;
// Heights được nhân theo density mode (compact/comfortable) trong component.
const HEADER_HEIGHT_COMFORTABLE = 40;
const HEADER_HEIGHT_COMPACT = 32;
const ROW_HEIGHT_COMFORTABLE = 34;
const ROW_HEIGHT_COMPACT = 26;
const GROUP_HEADER_HEIGHT_COMFORTABLE = 42;
const GROUP_HEADER_HEIGHT_COMPACT = 34;
const SECTION_HEIGHT_COMFORTABLE = 28;
const SECTION_HEIGHT_COMPACT = 22;

export function TransactionGrid({ rows, onOpenPair, side }: Props) {
  const filter = useFilterStore();
  const expandedGroups = useFilterStore((s) => s.expandedGroups);
  const toggleGroup = useFilterStore((s) => s.toggleGroup);
  const expandAllGroups = useFilterStore((s) => s.expandAllGroups);
  const collapseAllGroups = useFilterStore((s) => s.collapseAllGroups);
  const groupingMode = useFilterStore((s) => s.groupingMode);
  const sortState = useFilterStore((s) =>
    side === "system" ? s.sortSystem : s.sortBank
  );
  const cycleSort = useFilterStore((s) => s.cycleSort);
  const selectionMode = useFilterStore((s) => s.selectionMode);
  const checkedRows = useFilterStore((s) => s.checkedRows);
  const toggleChecked = useFilterStore((s) => s.toggleChecked);
  const setCheckedBulk = useFilterStore((s) => s.setCheckedBulk);
  const columnFiltersSystem = useFilterStore((s) => s.columnFiltersSystem);
  const columnFiltersBank = useFilterStore((s) => s.columnFiltersBank);
  const columnFilters =
    side === "system" ? columnFiltersSystem : columnFiltersBank;
  // Quick filter popover state
  const [filterPopover, setFilterPopover] = useState<{
    col: ColumnSpec;
    anchor: HTMLElement;
  } | null>(null);

  const parentRef = useRef<HTMLDivElement>(null);

  const hiddenSystemCols = useSettingsStore((s) => s.hiddenSystemCols);
  const hiddenBankCols = useSettingsStore((s) => s.hiddenBankCols);
  const autoFit = useSettingsStore((s) => s.autoFitColumns);
  const density = useSettingsStore((s) => s.density);
  const pinFirst = useSettingsStore((s) => s.pinFirstColumn);
  const hoverPreviewEnabled = useSettingsStore((s) => s.hoverPreview);
  const [hoverState, setHoverState] = useState<{
    row: AnyRow;
    anchor: HTMLElement;
  } | null>(null);
  const hoverTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const hidden = side === "system" ? hiddenSystemCols : hiddenBankCols;

  // Apply density tiers cho heights
  const HEADER_HEIGHT = density === "compact" ? HEADER_HEIGHT_COMPACT : HEADER_HEIGHT_COMFORTABLE;
  const ROW_HEIGHT = density === "compact" ? ROW_HEIGHT_COMPACT : ROW_HEIGHT_COMFORTABLE;
  const GROUP_HEADER_HEIGHT =
    density === "compact" ? GROUP_HEADER_HEIGHT_COMPACT : GROUP_HEADER_HEIGHT_COMFORTABLE;
  const SECTION_HEIGHT =
    density === "compact" ? SECTION_HEIGHT_COMPACT : SECTION_HEIGHT_COMFORTABLE;

  const baseColumns = useMemo(
    () => getColumns(side).filter((c) => !hidden.has(c.id)),
    [side, hidden]
  );
  // Auto-fit: tính width tối ưu dựa trên content visible rows.
  const columns = useMemo(() => {
    if (!autoFit) return baseColumns;
    const widths = computeAutoWidths(rows, baseColumns);
    return applyAutoWidths(baseColumns, widths);
  }, [autoFit, baseColumns, rows]);
  const dataWidth = useMemo(() => totalColumnsWidth(columns), [columns]);
  const totalWidth = (selectionMode ? SELECT_COL_WIDTH : 0) + dataWidth;

  const deferredSearch = useDeferredValue(filter.search);
  const deferredStatus = useDeferredValue(filter.status);
  const deferredFlow = useDeferredValue(filter.flow);
  const deferredReference = useDeferredValue(filter.reference);
  const deferredMatchKind = useDeferredValue(filter.matchKind);
  const deferredDateFrom = useDeferredValue(filter.dateFrom);
  const deferredDateTo = useDeferredValue(filter.dateTo);

  const isFiltering =
    deferredSearch !== filter.search ||
    deferredStatus !== filter.status ||
    deferredFlow !== filter.flow ||
    deferredReference !== filter.reference ||
    deferredMatchKind !== filter.matchKind ||
    deferredDateFrom !== filter.dateFrom ||
    deferredDateTo !== filter.dateTo;

  const filtered = useMemo(() => {
    let pool = rows.filter((r) =>
      matchesFilter(r, {
        status: deferredStatus,
        flow: deferredFlow,
        reference: deferredReference,
        matchKind: deferredMatchKind,
        search: deferredSearch,
        dateFrom: deferredDateFrom,
        dateTo: deferredDateTo,
      })
    );
    // Apply quick filters từ header column popover (per side)
    const filterEntries = Object.entries(columnFilters);
    if (filterEntries.length > 0) {
      const allCols = getColumns(side);
      pool = pool.filter((r) => {
        for (const [colId, allowed] of filterEntries) {
          const col = allCols.find((c) => c.id === colId);
          if (!col) continue;
          const v = col.getDisplay(r) || "(trống)";
          if (!allowed.has(v)) return false;
        }
        return true;
      });
    }
    return pool;
  }, [
    rows,
    deferredStatus,
    deferredFlow,
    deferredReference,
    deferredMatchKind,
    deferredSearch,
    deferredDateFrom,
    deferredDateTo,
    columnFilters,
    side,
  ]);

  const sorted = useMemo(
    () => sortRows(filtered, columns, sortState.column, sortState.dir),
    [filtered, columns, sortState.column, sortState.dir]
  );

  const { displayItems, allGroupKeys } = useMemo(
    () => buildDisplayItems(sorted, side, expandedGroups, groupingMode, sortState),
    [sorted, side, expandedGroups, groupingMode, sortState]
  );

  const rowVirtualizer = useVirtualizer({
    count: displayItems.length,
    getScrollElement: () => parentRef.current,
    estimateSize: (index) => {
      const item = displayItems[index];
      if (item.kind === "section") return SECTION_HEIGHT;
      if (item.kind === "group_header") return GROUP_HEADER_HEIGHT;
      return ROW_HEIGHT;
    },
    overscan: 12,
  });

  const visibleRowCount = filtered.length;
  const groupCount = displayItems.filter((i) => i.kind === "group_header").length;
  const expandedCount = displayItems.filter(
    (i) => i.kind === "group_header" && i.expanded
  ).length;

  const visibleSingleRowIds = useMemo(() => {
    const out: string[] = [];
    for (const it of displayItems) {
      if (it.kind === "single") out.push(it.row.row_id);
      else if (it.kind === "group_child") out.push(it.row.row_id);
    }
    return out;
  }, [displayItems]);

  const allChecked =
    visibleSingleRowIds.length > 0 &&
    visibleSingleRowIds.every((id) => checkedRows.has(`${side}:${id}`));

  // Hover handlers — debounce 300ms để tránh popup nháy khi lướt nhanh
  const handleRowHoverEnter = (row: AnyRow, anchor: HTMLElement) => {
    if (hoverTimerRef.current) clearTimeout(hoverTimerRef.current);
    hoverTimerRef.current = setTimeout(() => {
      setHoverState({ row, anchor });
    }, 300);
  };
  const handleRowHoverLeave = () => {
    if (hoverTimerRef.current) clearTimeout(hoverTimerRef.current);
    setHoverState(null);
  };

  // Tổng kê real-time của các dòng đang hiện (sau filter).
  const totals = useMemo(() => {
    let income = 0;
    let expense = 0;
    for (const r of filtered) {
      if (r.direction === "income") income += r.amount;
      else expense += r.amount;
    }
    return { income, expense, net: income - expense };
  }, [filtered]);

  return (
    <div className="relative flex flex-col h-full bg-bg-card rounded-xl border border-border overflow-hidden shadow-sm">
      {isFiltering && <TopProgressBar />}

      <div className="flex items-center justify-between px-3 py-1.5 border-b border-border bg-bg-subtle text-xs gap-3">
        <div className="font-semibold uppercase tracking-wider text-fg-muted">
          {side === "system" ? "Hệ thống" : "Sao kê"}
        </div>
        <div className="flex items-center gap-2 ml-auto">
          {sortState.column && sortState.dir && (
            <button
              onClick={() => useFilterStore.getState().resetSort(side)}
              className="group flex items-center gap-1 px-2 py-0.5 rounded text-[11px] bg-chip-review/30 border border-chip-review-fg/40 text-chip-review-fg hover:bg-chip-review/50 transition-colors"
              title="Click để bỏ sắp xếp"
            >
              <span aria-hidden>⇅</span>
              <span>
                {columns.find((c) => c.id === sortState.column)?.label}{" "}
                {sortState.dir === "asc" ? "↑" : "↓"}
              </span>
              <span className="opacity-60 group-hover:opacity-100">✕</span>
            </button>
          )}
          {groupCount > 0 && groupingMode === "grouped" && (
            <div className="rounded border border-border overflow-hidden flex text-[11px]">
              <button
                onClick={() => expandAllGroups(allGroupKeys)}
                disabled={expandedCount === groupCount}
                className={cn(
                  "px-2 py-0.5 transition-colors",
                  expandedCount === groupCount
                    ? "bg-bg-subtle text-fg-muted cursor-not-allowed opacity-50"
                    : "bg-bg-card hover:bg-bg-hover"
                )}
                title="Mở rộng tất cả nhóm"
              >
                ▼ Mở rộng tất cả
              </button>
              <button
                onClick={collapseAllGroups}
                disabled={expandedCount === 0}
                className={cn(
                  "px-2 py-0.5 border-l border-border transition-colors",
                  expandedCount === 0
                    ? "bg-bg-subtle text-fg-muted cursor-not-allowed opacity-50"
                    : "bg-bg-card hover:bg-bg-hover"
                )}
                title="Thu gọn tất cả nhóm"
              >
                ▶ Thu gọn tất cả
              </button>
            </div>
          )}
          <div
            className={cn(
              "text-fg-muted tabular-nums transition-opacity",
              isFiltering && "opacity-50"
            )}
          >
            {visibleRowCount.toLocaleString("vi-VN")} / {rows.length.toLocaleString("vi-VN")} dòng
          </div>
        </div>
      </div>

      <div ref={parentRef} className="flex-1 overflow-auto relative">
        {displayItems.length === 0 && !isFiltering && (
          <EmptyState onReset={() => useFilterStore.getState().reset()} />
        )}
        <div style={{ minWidth: totalWidth, position: "relative" }}>
          <div
            className="sticky top-0 z-20 flex bg-bg-header border-b-2 border-accent/50 text-[11px] font-semibold uppercase tracking-wider text-bg-header-fg shadow-sm"
            style={{ height: HEADER_HEIGHT, width: totalWidth }}
          >
            {selectionMode && (
              <div
                className={cn(
                  "shrink-0 flex items-center justify-center border-r border-bg-header-divider bg-bg-header",
                  pinFirst && "sticky left-0 z-20"
                )}
                style={{ width: SELECT_COL_WIDTH }}
              >
                <input
                  type="checkbox"
                  checked={allChecked}
                  onChange={(e) =>
                    setCheckedBulk(side, visibleSingleRowIds, e.target.checked)
                  }
                  className="accent-accent cursor-pointer"
                  title="Chọn / bỏ chọn tất cả dòng đang hiển thị"
                />
              </div>
            )}
            {columns.map((col, colIdx) => {
              const isPinned = pinFirst && colIdx === 0;
              const hasColumnFilter = !!columnFilters[col.id]?.size;
              return (
                <HeaderCell
                  key={col.id}
                  col={col}
                  sortState={sortState}
                  onClick={() => col.sortable && cycleSort(side, col.id)}
                  pinned={isPinned}
                  pinnedLeft={isPinned ? (selectionMode ? SELECT_COL_WIDTH : 0) : undefined}
                  filterActive={hasColumnFilter}
                  onFilterClick={(anchor) => setFilterPopover({ col, anchor })}
                />
              );
            })}
          </div>

          <div
            style={{
              height: displayItems.length === 0 ? 0 : `${rowVirtualizer.getTotalSize()}px`,
              width: totalWidth,
              position: "relative",
            }}
          >
            {rowVirtualizer.getVirtualItems().map((vi) => {
              const item = displayItems[vi.index];
              return (
                <div
                  key={vi.key}
                  style={{
                    position: "absolute",
                    top: 0,
                    left: 0,
                    width: totalWidth,
                    height: `${vi.size}px`,
                    transform: `translateY(${vi.start}px)`,
                  }}
                >
                  {item.kind === "section" ? (
                    <SectionDivider label={item.label} />
                  ) : item.kind === "group_header" ? (
                    <GroupHeaderRow
                      item={item}
                      totalWidth={totalWidth}
                      onToggle={() => toggleGroup(item.groupKey)}
                    />
                  ) : item.kind === "group_child" ? (
                    <GridRow
                      row={item.row}
                      columns={columns}
                      onOpenPair={onOpenPair}
                      isChild
                      selectionMode={selectionMode}
                      checked={checkedRows.has(`${side}:${item.row.row_id}`)}
                      onToggleCheck={() => toggleChecked(side, item.row.row_id)}
                      searchHighlight={deferredSearch}
                      pinFirst={pinFirst}
                      onHoverEnter={hoverPreviewEnabled ? handleRowHoverEnter : undefined}
                      onHoverLeave={hoverPreviewEnabled ? handleRowHoverLeave : undefined}
                    />
                  ) : (
                    <GridRow
                      row={item.row}
                      columns={columns}
                      onOpenPair={onOpenPair}
                      selectionMode={selectionMode}
                      checked={checkedRows.has(`${side}:${item.row.row_id}`)}
                      onToggleCheck={() => toggleChecked(side, item.row.row_id)}
                      searchHighlight={deferredSearch}
                      pinFirst={pinFirst}
                      onHoverEnter={hoverPreviewEnabled ? handleRowHoverEnter : undefined}
                      onHoverLeave={hoverPreviewEnabled ? handleRowHoverLeave : undefined}
                    />
                  )}
                </div>
              );
            })}
          </div>
        </div>
      </div>

      {/* Footer thống kê real-time của filter hiện tại */}
      <StatsFooter
        income={totals.income}
        expense={totals.expense}
        net={totals.net}
        visibleCount={visibleRowCount}
        totalCount={rows.length}
      />

      {/* Quick filter popover (render qua portal trong component) */}
      {filterPopover && (
        <ColumnFilterPopover
          col={filterPopover.col}
          side={side}
          rows={rows}
          anchor={filterPopover.anchor}
          onClose={() => setFilterPopover(null)}
        />
      )}

      {/* Hover preview — chỉ hiện cho row matched/review có counterpart */}
      {hoverState && (
        <HoverPreview
          row={hoverState.row}
          anchor={hoverState.anchor}
          onClose={() => setHoverState(null)}
        />
      )}
    </div>
  );
}

function StatsFooter({
  income,
  expense,
  net,
  visibleCount,
  totalCount,
}: {
  income: number;
  expense: number;
  net: number;
  visibleCount: number;
  totalCount: number;
}) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-3 px-3 py-2 border-t-2 border-border bg-gradient-to-r from-bg-subtle via-bg-card to-bg-subtle">
      <div className="flex flex-wrap items-center gap-2">
        <StatPill
          label="Tổng Thu"
          icon="↓"
          value={income}
          color="text-chip-matched-fg"
          bg="bg-chip-matched/40 border-chip-matched-fg/30"
        />
        <StatPill
          label="Tổng Chi"
          icon="↑"
          value={expense}
          color="text-chip-unmatched-fg"
          bg="bg-chip-unmatched/40 border-chip-unmatched-fg/30"
        />
        <StatPill
          label="Net"
          icon={net > 0 ? "▲" : net < 0 ? "▼" : "—"}
          value={net}
          showSign
          color={
            net > 0
              ? "text-chip-matched-fg"
              : net < 0
              ? "text-chip-unmatched-fg"
              : "text-fg-secondary"
          }
          bg={
            net > 0
              ? "bg-chip-matched/30 border-chip-matched-fg/40"
              : net < 0
              ? "bg-chip-unmatched/30 border-chip-unmatched-fg/40"
              : "bg-bg-subtle border-border"
          }
          emphasize
        />
      </div>
      <div className="text-[11px] text-fg-muted tabular-nums">
        Hiển thị{" "}
        <span className="font-bold text-fg-secondary">
          {visibleCount.toLocaleString("vi-VN")}
        </span>{" "}
        / {totalCount.toLocaleString("vi-VN")} dòng
      </div>
    </div>
  );
}

function StatPill({
  label,
  icon,
  value,
  color,
  bg,
  showSign,
  emphasize,
}: {
  label: string;
  icon: string;
  value: number;
  color: string;
  bg: string;
  showSign?: boolean;
  emphasize?: boolean;
}) {
  const display =
    value === 0 ? "0" : `${showSign && value > 0 ? "+" : ""}${formatMoney(value)}`;
  return (
    <div
      className={cn(
        "px-3 py-1 rounded-lg border flex items-center gap-2",
        bg,
        emphasize && "ring-1 ring-current/10 shadow-sm"
      )}
    >
      <span className={cn("text-[10px] font-bold", color)}>{icon}</span>
      <span className="text-[10px] uppercase tracking-wider text-fg-muted font-semibold">
        {label}
      </span>
      <span className={cn("tabular-nums font-bold text-sm", color)}>
        {display}
      </span>
    </div>
  );
}

function EmptyState({ onReset }: { onReset: () => void }) {
  return (
    <div className="absolute inset-0 flex flex-col items-center justify-center text-center p-6 z-0 pointer-events-none">
      <div className="text-5xl mb-3 opacity-40">🔍</div>
      <div className="text-fg-secondary font-medium mb-1">Không có dòng nào khớp bộ lọc</div>
      <div className="text-fg-muted text-xs mb-4">
        Hãy thử nới lỏng điều kiện hoặc xoá bộ lọc để xem lại tất cả giao dịch.
      </div>
      <button
        onClick={onReset}
        className="px-4 py-1.5 rounded-lg text-xs font-semibold bg-accent text-accent-fg hover:opacity-90 pointer-events-auto"
      >
        Xoá toàn bộ bộ lọc
      </button>
    </div>
  );
}

/* ---------- Header cell ---------- */

function HeaderCell({
  col,
  sortState,
  onClick,
  pinned,
  pinnedLeft,
  filterActive,
  onFilterClick,
}: {
  col: ColumnSpec;
  sortState: { column: string | null; dir: "asc" | "desc" | null };
  onClick: () => void;
  pinned?: boolean;
  pinnedLeft?: number;
  filterActive?: boolean;
  onFilterClick?: (anchor: HTMLElement) => void;
}) {
  const active = sortState.column === col.id && sortState.dir;
  const arrow = active ? (sortState.dir === "asc" ? "↑" : "↓") : "↕";
  const filterBtnRef = useRef<HTMLButtonElement>(null);

  const justify =
    col.align === "right"
      ? "justify-end"
      : col.align === "center"
      ? "justify-center"
      : "justify-start";

  // Cột row_num / status / direction không có filter (nhỏ + không nhiều giá trị)
  const filterable =
    onFilterClick && col.kind !== "row_num" && col.kind !== "status";

  return (
    <div
      className={cn(
        "shrink-0 flex items-stretch overflow-hidden",
        "border-r border-bg-header-divider last:border-r-0",
        active && "bg-accent/15",
        filterActive && "bg-accent/10",
        pinned && "sticky z-20 bg-bg-header shadow-[2px_0_4px_rgba(0,0,0,0.06)]"
      )}
      style={{
        width: col.width,
        ...(pinned ? { left: pinnedLeft ?? 0 } : {}),
      }}
    >
      <button
        onClick={onClick}
        disabled={!col.sortable}
        title={col.sortable ? "Bấm để sắp xếp: tăng dần → giảm dần → bỏ sắp xếp" : col.label}
        className={cn(
          "flex-1 px-2 flex items-center gap-1 overflow-hidden",
          justify,
          col.sortable && "cursor-pointer hover:bg-black/5 dark:hover:bg-white/10 transition-colors",
          active && "text-accent"
        )}
      >
        <span className="truncate">{col.label}</span>
        {col.sortable && (
          <span className={cn("text-[10px] shrink-0", !active && "opacity-50")}>
            {arrow}
          </span>
        )}
      </button>
      {filterable && (
        <button
          ref={filterBtnRef}
          onClick={(e) => {
            e.stopPropagation();
            if (filterBtnRef.current) onFilterClick(filterBtnRef.current);
          }}
          title={
            filterActive
              ? "Đang lọc cột này — click để chỉnh"
              : "Lọc theo giá trị cột này"
          }
          className={cn(
            "shrink-0 px-1.5 flex items-center justify-center transition-colors text-[10px]",
            filterActive
              ? "text-accent bg-accent/15"
              : "text-fg-muted opacity-50 hover:opacity-100 hover:bg-black/5 dark:hover:bg-white/10"
          )}
          aria-label="Lọc cột"
        >
          ⌕
        </button>
      )}
    </div>
  );
}

/* ---------- Data row ---------- */

interface GridRowProps {
  row: AnyRow;
  columns: ColumnSpec[];
  onOpenPair?: (row: AnyRow) => void;
  isChild?: boolean;
  selectionMode: boolean;
  checked: boolean;
  onToggleCheck: () => void;
  searchHighlight: string;
  pinFirst: boolean;
  onHoverEnter?: (row: AnyRow, anchor: HTMLElement) => void;
  onHoverLeave?: () => void;
}

function GridRow({
  row,
  columns,
  onOpenPair,
  isChild,
  selectionMode,
  checked,
  onToggleCheck,
  searchHighlight,
  pinFirst,
  onHoverEnter,
  onHoverLeave,
}: GridRowProps) {
  // Chỉ enable hover preview nếu row có counterpart (matched / review nhóm / có matched_id)
  const hasCounterpart =
    row.status === "matched" ||
    (row.status === "review" && (row.review_group_id || (row as { matched_bank_id?: string }).matched_bank_id || (row as { matched_system_id?: string }).matched_system_id));

  const rowRef = useRef<HTMLDivElement>(null);

  return (
    <div
      ref={rowRef}
      onDoubleClick={() => onOpenPair?.(row)}
      onMouseEnter={() => {
        if (hasCounterpart && onHoverEnter && rowRef.current) {
          onHoverEnter(row, rowRef.current);
        }
      }}
      onMouseLeave={() => {
        if (hasCounterpart && onHoverLeave) onHoverLeave();
      }}
      className={cn(
        "h-full flex items-stretch text-xs cursor-pointer transition-colors animate-fade-in",
        isChild
          ? "bg-bg-subtle/70 hover:bg-bg-hover border-l-4 border-l-accent/40"
          : cn("hover:bg-bg-hover", rowBgClass(row.status)),
        // Khi đã check: nền vàng nhạt + viền vàng + chữ đậm hơn để nổi bật rõ.
        checked && "!bg-amber-200/70 dark:!bg-amber-300/30 ring-2 ring-inset ring-amber-400 dark:ring-amber-500 font-medium"
      )}
    >
      {selectionMode && (
        <div
          className={cn(
            "shrink-0 flex items-center justify-center border-r border-border/50",
            // Pin selection col cũng cần fully opaque để khi cuộn ngang
            // không bị các cột khác lộ qua.
            pinFirst && "sticky left-0 z-10",
            pinFirst &&
              (checked
                ? "bg-amber-200 dark:bg-amber-700/90"
                : row.status === "matched"
                ? "bg-status-matched"
                : row.status === "review"
                ? "bg-status-review"
                : row.status === "unmatched"
                ? "bg-status-unmatched"
                : "bg-bg-card")
          )}
          style={{ width: SELECT_COL_WIDTH }}
          onClick={(e) => {
            e.stopPropagation();
            onToggleCheck();
          }}
        >
          <input
            type="checkbox"
            checked={checked}
            onChange={onToggleCheck}
            onClick={(e) => e.stopPropagation()}
            className="accent-accent cursor-pointer"
          />
        </div>
      )}
      {columns.map((col, idx) => {
        const value = col.getDisplay(row);
        const isFirstDataCol = idx === 0;
        const pinned = pinFirst && isFirstDataCol;
        const pinnedLeft = pinned ? (selectionMode ? SELECT_COL_WIDTH : 0) : undefined;
        return (
          <CellRenderer
            key={col.id}
            row={row}
            col={col}
            value={value}
            isChild={isChild ?? false}
            isFirstDataCol={isFirstDataCol}
            searchHighlight={searchHighlight}
            pinned={pinned}
            pinnedLeft={pinnedLeft}
            checked={checked}
          />
        );
      })}
    </div>
  );
}

function CellRenderer({
  row,
  col,
  value,
  isChild,
  isFirstDataCol,
  searchHighlight,
  pinned,
  pinnedLeft,
  checked,
}: {
  row: AnyRow;
  col: ColumnSpec;
  value: string;
  isChild: boolean;
  isFirstDataCol: boolean;
  searchHighlight: string;
  pinned?: boolean;
  pinnedLeft?: number;
  checked?: boolean;
}) {
  const isMoney = col.kind === "money";
  const isNeg = isMoney && isNegativeValue(value);
  const isDirection = col.kind === "direction";
  const isStatus = col.kind === "status";
  const isRowNum = col.kind === "row_num";

  const align =
    col.align === "right"
      ? "justify-end text-right"
      : col.align === "center"
      ? "justify-center text-center"
      : "justify-start text-left";

  // Không set title trên cell có badge (status/direction) — badge đã có nội dung
  // và title-tooltip native dễ bị stuck khi virtualizer recycle DOM.
  const cellTitle = isStatus || isDirection ? undefined : value;

  // Background cho pinned cell: BẮT BUỘC fully opaque để khi cuộn ngang,
  // nội dung của các cột khác không bị nhìn xuyên qua (do row dùng tint /40).
  // Dùng solid color tokens, không alpha modifier.
  const pinnedBg = pinned
    ? checked
      ? "bg-amber-200 dark:bg-amber-700/90"
      : isChild
      ? "bg-bg-subtle"
      : row.status === "matched"
      ? "bg-status-matched"
      : row.status === "review"
      ? "bg-status-review"
      : row.status === "unmatched"
      ? "bg-status-unmatched"
      : "bg-bg-card"
    : "";

  return (
    <div
      className={cn(
        "px-2 border-r border-border/50 last:border-r-0 flex items-center overflow-hidden",
        align,
        isMoney && "tabular-nums font-semibold",
        isNeg && "text-chip-unmatched-fg",
        isFirstDataCol && isChild && "pl-4 text-fg-muted",
        // Pin: solid bg + shadow rõ + viền phải accent để tách khỏi data scroll qua
        pinned && "sticky z-10 border-r-2 border-r-bg-header-divider shadow-[3px_0_6px_-1px_rgba(0,0,0,0.12)]",
        pinned && pinnedBg
      )}
      style={{
        width: col.width,
        ...(pinned ? { left: pinnedLeft ?? 0 } : {}),
      }}
      title={cellTitle}
    >
      {isStatus ? (
        <StatusBadge row={row} />
      ) : isDirection ? (
        <DirectionBadge direction={row.direction} />
      ) : isFirstDataCol && isChild && isRowNum ? (
        <span className="tabular-nums truncate min-w-0 block flex-1">
          <span className="text-border mr-0.5">└</span>
          {value}
        </span>
      ) : (
        // `block` + `flex-1` + `min-w-0` cần thiết để `truncate` (ellipsis "…")
        // hoạt động đúng trong flex container có width cố định.
        <span className="truncate min-w-0 block flex-1">
          <HighlightedText text={value || (isMoney ? "" : "—")} highlight={searchHighlight} />
        </span>
      )}
    </div>
  );
}

/**
 * Bôi nền vàng cho phần text trùng `highlight` (case-insensitive).
 * Empty highlight → render text thường.
 */
function HighlightedText({
  text,
  highlight,
}: {
  text: string;
  highlight: string;
}) {
  if (!highlight || !text) return <>{text}</>;
  const lower = text.toLowerCase();
  const needle = highlight.toLowerCase();
  if (!lower.includes(needle)) return <>{text}</>;

  const parts: React.ReactNode[] = [];
  let i = 0;
  let key = 0;
  while (i < text.length) {
    const idx = lower.indexOf(needle, i);
    if (idx < 0) {
      parts.push(text.slice(i));
      break;
    }
    if (idx > i) parts.push(text.slice(i, idx));
    parts.push(
      <mark
        key={key++}
        className="bg-amber-300/70 dark:bg-amber-400/40 text-fg-primary rounded-sm px-0.5"
      >
        {text.slice(idx, idx + needle.length)}
      </mark>
    );
    i = idx + needle.length;
  }
  return <>{parts}</>;
}

function isNegativeValue(s: string): boolean {
  const t = s.trim();
  if (!t) return false;
  if (t.startsWith("-")) return /-\d/.test(t);
  if (t.startsWith("(") && t.endsWith(")")) return true;
  return false;
}

/* ---------- Direction badge ---------- */

function DirectionBadge({ direction }: { direction: string }) {
  const isIncome = direction === "income";
  return (
    <span
      className={cn(
        "px-2 py-0.5 rounded-md text-[10px] font-bold whitespace-nowrap border inline-flex items-center gap-1",
        isIncome
          ? "bg-chip-matched/40 text-chip-matched-fg border-chip-matched-fg/40"
          : "bg-chip-unmatched/40 text-chip-unmatched-fg border-chip-unmatched-fg/40"
      )}
    >
      <span className="text-[9px]">{isIncome ? "↓" : "↑"}</span>
      <span>{isIncome ? "Thu" : "Chi"}</span>
    </span>
  );
}

/* ---------- Group header ---------- */

interface GroupHeaderRowProps {
  item: Extract<DisplayItem, { kind: "group_header" }>;
  totalWidth: number;
  onToggle: () => void;
}

function SectionDivider({ label }: { label: string }) {
  // Phát hiện loại section qua label để tô màu khác nhau cho dễ phân biệt
  const isGroupSection = label.startsWith("Nhóm");
  const icon = isGroupSection ? "▦" : "≡";
  return (
    <div
      className={cn(
        "h-full w-full px-3 flex items-center gap-2 text-[10px] uppercase tracking-wider font-bold border-y",
        isGroupSection
          ? "bg-accent/10 text-accent border-accent/30"
          : "bg-bg-subtle text-fg-secondary border-border-strong/40"
      )}
    >
      <span aria-hidden className="text-xs">
        {icon}
      </span>
      <span>{label}</span>
    </div>
  );
}

function GroupHeaderRow({ item, totalWidth, onToggle }: GroupHeaderRowProps) {
  const totalAmount = item.children.reduce((acc, r) => acc + r.amount, 0);
  const sideAccent =
    item.headerRow.status === "matched"
      ? "border-l-chip-matched-fg/70"
      : item.headerRow.status === "review"
      ? "border-l-chip-review-fg/70"
      : "border-l-chip-unmatched-fg/70";

  const pretty = prettyGroupLabel(item.groupId);
  // Cluster summary: cách thức match đã dùng, suy ra từ rule_code + reason.
  const clusterSummary = describeClusterMethod(item.headerRow);
  // Date range của cluster (min → max)
  const dateRange = computeDateRange(item.children);

  return (
    <button
      onClick={onToggle}
      className={cn(
        "h-full flex items-center text-xs font-semibold border-l-4 transition-all",
        "hover:bg-bg-hover focus-visible:outline-none",
        item.expanded
          ? "bg-bg-subtle border-y-2 border-y-accent/30"
          : "bg-bg-subtle/60 border-y border-y-border",
        sideAccent
      )}
      style={{ width: totalWidth }}
    >
      <div className="px-3 py-1.5 flex items-center gap-2 text-left flex-wrap">
        <span
          className={cn(
            "transition-transform inline-block w-3 text-center text-fg-muted",
            item.expanded && "rotate-90"
          )}
        >
          ▶
        </span>
        <GroupBadge name={pretty.name} status={item.headerRow.status} />
        <span className="font-mono text-[10px] px-1 py-0.5 rounded bg-bg-card border border-border text-fg-muted">
          {pretty.serial}
        </span>
        <span className="text-border">·</span>
        <span className="tabular-nums text-fg-secondary font-normal">
          {item.children.length} dòng
        </span>
        {dateRange && (
          <>
            <span className="text-border">·</span>
            <span className="text-fg-muted text-[10px] font-normal">
              {dateRange}
            </span>
          </>
        )}
        <span className="text-border">·</span>
        <span className="tabular-nums font-bold">
          {new Intl.NumberFormat("en-US").format(totalAmount)}
        </span>
        <StatusBadge row={item.headerRow} />
        {clusterSummary && (
          <span className="text-[10px] text-fg-muted italic font-normal hidden md:inline">
            ({clusterSummary})
          </span>
        )}
      </div>
    </button>
  );
}

/** Suy ra cách thức match từ rule_code + match_reason (cho group summary). */
function describeClusterMethod(row: AnyRow): string {
  const code = row.rule_code;
  const reason = row.match_reason || "";
  if (code === "tax_vat_group") return "Đối chiếu qua: Gom phí + VAT cùng ngày";
  if (code === "bank_composite_split")
    return "Đối chiếu qua: Tách 1 sao kê thành nhiều bút toán (Nợ + Phí + VAT)";
  if (code === "review_nn_group" || code === "review_weak_key")
    return "Cụm cần kế toán xác nhận thủ công";
  if (code === "inverse_direction")
    return "Đối chiếu qua: Giao dịch ngược chiều (chuyển nội bộ / kết hối)";
  // Lookup keyword trong reason
  if (reason.includes("Trùng mã tham chiếu")) return "Đối chiếu qua: Mã tham chiếu";
  if (reason.includes("Tên phiên âm")) return "Đối chiếu qua: Tên phiên âm Việt-Trung";
  if (reason.includes("Số bút toán") && reason.includes("xuất hiện"))
    return "Đối chiếu qua: Số bút toán trong sao kê";
  if (reason.includes("Tên đối tác trùng tự động"))
    return "Đối chiếu qua: Tên đối tác chia sẻ";
  if (reason.includes("Nhóm số tiền này là duy nhất") || reason.includes("duy nhất"))
    return "Đối chiếu qua: Cặp 1 ↔ 1 duy nhất";
  return "";
}

function computeDateRange(rows: AnyRow[]): string | null {
  const dates: string[] = [];
  for (const r of rows) {
    const d = "voucher_date" in r ? r.voucher_date : r.transaction_date;
    if (d) dates.push(d.length > 10 ? d.slice(0, 10) : d);
  }
  if (dates.length === 0) return null;
  dates.sort();
  const first = formatVN(dates[0]);
  const last = formatVN(dates[dates.length - 1]);
  return first === last ? first : `${first} → ${last}`;
}

function formatVN(iso: string): string {
  const parts = iso.split("-");
  if (parts.length === 3) return `${parts[2]}/${parts[1]}/${parts[0].slice(2)}`;
  return iso;
}

function GroupBadge({ name, status }: { name: string; status: string }) {
  const cls =
    status === "matched"
      ? "bg-chip-matched/40 text-chip-matched-fg border-chip-matched-fg/50"
      : status === "review"
      ? "bg-chip-review/40 text-chip-review-fg border-chip-review-fg/50"
      : "bg-chip-unmatched/40 text-chip-unmatched-fg border-chip-unmatched-fg/50";
  return (
    <span
      className={cn(
        "px-2 py-0.5 rounded-md text-[10px] uppercase tracking-wider font-bold border",
        cls
      )}
    >
      {name}
    </span>
  );
}

function StatusBadge({ row, showConfidence = true }: { row: AnyRow; showConfidence?: boolean }) {
  const cls =
    row.status === "matched"
      ? "bg-chip-matched text-chip-matched-fg"
      : row.status === "review"
      ? "bg-chip-review text-chip-review-fg"
      : "bg-chip-unmatched text-chip-unmatched-fg";

  const icon =
    row.status === "matched" ? "✓" : row.status === "review" ? "⚠" : "✗";

  const label =
    row.status === "matched"
      ? row.match_type === "group"
        ? "Khớp nhóm"
        : "Khớp"
      : row.status === "review"
      ? "Cần kiểm tra"
      : "Chưa khớp";

  // Confidence chỉ hiện khi matched/review (unmatched không có score)
  const confidenceLabel =
    showConfidence && (row.status === "matched" || row.status === "review") && row.confidence > 0
      ? row.confidence
      : null;

  return (
    <span
      className={cn(
        "px-2 py-0.5 rounded-md text-[10px] font-bold whitespace-nowrap inline-flex items-center gap-1",
        cls
      )}
      title={
        row.match_reason
          ? `${label} (độ tin cậy ${row.confidence}/100)\n${row.match_reason}`
          : label
      }
    >
      <span aria-hidden>{icon}</span>
      <span>{label}</span>
      {confidenceLabel != null && (
        <span className="opacity-70 font-mono text-[9px] tabular-nums border-l border-current/30 pl-1 ml-0.5">
          {confidenceLabel}
        </span>
      )}
    </span>
  );
}

function rowBgClass(status: string) {
  switch (status) {
    case "matched":
      return "bg-status-matched/40";
    case "review":
      return "bg-status-review/30";
    case "unmatched":
      return "bg-status-unmatched/20";
    default:
      return "";
  }
}

/* ---------- Build display items ---------- */

function buildDisplayItems(
  rows: AnyRow[],
  side: Side,
  expandedGroups: Set<string>,
  groupingMode: "grouped" | "flat",
  sortState: { column: string | null; dir: "asc" | "desc" | null }
): { displayItems: DisplayItem[]; allGroupKeys: string[] } {
  if (groupingMode === "flat") {
    return {
      displayItems: rows.map((row) => ({ kind: "single", row })),
      allGroupKeys: [],
    };
  }

  const groups = new Map<string, AnyRow[]>();
  const groupOrderList: string[] = [];
  const singleRows: AnyRow[] = [];

  for (const row of rows) {
    const groupId = row.group_id ?? row.review_group_id;
    if (!groupId) {
      singleRows.push(row);
      continue;
    }
    const key = `${side}:${groupId}`;
    if (!groups.has(key)) {
      groups.set(key, []);
      groupOrderList.push(key);
    }
    groups.get(key)!.push(row);
  }

  for (const [key, members] of groups) {
    if (members.length < 2) {
      singleRows.push(...members);
      groups.delete(key);
      const idx = groupOrderList.indexOf(key);
      if (idx >= 0) groupOrderList.splice(idx, 1);
    }
  }

  const out: DisplayItem[] = [];
  const allGroupKeys: string[] = [];

  if (groupOrderList.length > 0) {
    out.push({ kind: "section", label: `Nhóm giao dịch (${groupOrderList.length})` });
    for (const key of groupOrderList) {
      const members = groups.get(key)!;
      const sortedMembers = sortState.column
        ? [...members]
        : [...members].sort(
            (a, b) =>
              (a.group_order || a.review_group_order || 0) -
                (b.group_order || b.review_group_order || 0) ||
              a.excel_row - b.excel_row
          );
      const expanded = expandedGroups.has(key);
      const headerRow = sortedMembers[0];
      const groupId = headerRow.group_id ?? headerRow.review_group_id ?? "?";
      const groupKindLabel = describeGroupKind(headerRow.rule_code, groupId);
      out.push({
        kind: "group_header",
        groupKey: key,
        groupId,
        groupKindLabel,
        headerRow,
        children: sortedMembers,
        expanded,
      });
      allGroupKeys.push(key);
      if (expanded) {
        for (const child of sortedMembers) {
          out.push({ kind: "group_child", row: child, groupKey: key });
        }
      }
    }
  }

  if (singleRows.length > 0) {
    if (groupOrderList.length > 0) {
      out.push({ kind: "section", label: `Giao dịch đơn lẻ (${singleRows.length})` });
    }
    const finalRows = sortState.column
      ? singleRows
      : [...singleRows].sort((a, b) => a.excel_row - b.excel_row);
    for (const row of finalRows) {
      out.push({ kind: "single", row });
    }
  }

  return { displayItems: out, allGroupKeys };
}

function describeGroupKind(ruleCode: string, groupId: string): string {
  if (groupId.startsWith("VAT-")) return "Gom phí + VAT";
  if (groupId.startsWith("CMP-")) return "Tách bút toán";
  if (groupId.startsWith("R-")) return "Cụm cần kiểm tra";
  switch (ruleCode) {
    case "tax_vat_group":
      return "Gom phí + VAT";
    case "bank_composite_split":
      return "Tách bút toán";
    case "review_nn_group":
    case "review_weak_key":
      return "Cụm cần kiểm tra";
    default:
      return "Nhóm";
  }
}
