import { useFilterStore } from "@/store/filter";
import { REFERENCE_TYPE_LABELS, getColumns } from "@/lib/columns";
import { cn } from "@/lib/cn";

const FLOW_LABELS: Record<string, string> = {
  income: "Tiền vào",
  expense: "Tiền ra",
  tax: "Có VAT/Thuế",
};

const MATCHKIND_LABELS: Record<string, string> = {
  exact: "Đối chiếu 1 ↔ 1",
  tax_group: "Gom phí + VAT",
  composite_group: "Tách bút toán",
  review_nn_group: "Cụm cần kiểm tra",
};

const STATUS_LABELS: Record<string, string> = {
  matched: "Khớp",
  matched_exact: "Khớp 1 ↔ 1",
  matched_group: "Khớp theo nhóm",
  review: "Cần kiểm tra",
  unmatched: "Chưa khớp",
};

/**
 * Hiển thị các filter đang được áp dụng dưới dạng chip có thể click ✕ để xoá.
 * Hiện ngay phía dưới FilterToolbar — cho user biết ngay lập tức đang lọc gì
 * mà không phải scan 3 hàng dropdown.
 */
export function ActiveFilters() {
  const f = useFilterStore();
  const sortSystem = useFilterStore((s) => s.sortSystem);
  const sortBank = useFilterStore((s) => s.sortBank);
  const activeGrid = useFilterStore((s) => s.activeGrid);
  const sort = activeGrid === "system" ? sortSystem : sortBank;

  const chips: {
    key: string;
    label: string;
    clear: () => void;
    icon?: string;
    /** Style đặc biệt cho sort vs filter (tách biệt rõ ràng) */
    variant?: "filter" | "sort";
  }[] = [];

  if (f.status !== "all") {
    chips.push({
      key: "status",
      label: `Trạng thái: ${STATUS_LABELS[f.status] ?? f.status}`,
      clear: () => f.setStatus("all"),
    });
  }
  if (f.flow !== "all") {
    chips.push({
      key: "flow",
      label: `Chiều: ${FLOW_LABELS[f.flow] ?? f.flow}`,
      clear: () => f.setFlow("all"),
    });
  }
  if (f.reference !== "all") {
    chips.push({
      key: "reference",
      label: `Mã TC: ${f.reference} – ${REFERENCE_TYPE_LABELS[f.reference] ?? ""}`,
      clear: () => f.setReference("all"),
    });
  }
  if (f.matchKind !== "all") {
    chips.push({
      key: "matchKind",
      label: `Kiểu: ${MATCHKIND_LABELS[f.matchKind] ?? f.matchKind}`,
      clear: () => f.setMatchKind("all"),
    });
  }
  if (f.search.trim()) {
    chips.push({
      key: "search",
      label: `Tìm: "${f.search}"`,
      clear: () => f.setSearch(""),
    });
  }
  if (f.dateFrom) {
    chips.push({
      key: "dateFrom",
      label: `Từ: ${formatVN(f.dateFrom)}`,
      clear: () => f.setDateFrom(null),
    });
  }
  if (f.dateTo) {
    chips.push({
      key: "dateTo",
      label: `Đến: ${formatVN(f.dateTo)}`,
      clear: () => f.setDateTo(null),
    });
  }
  // Column filters từ header popover
  const colFilters =
    activeGrid === "system" ? f.columnFiltersSystem : f.columnFiltersBank;
  const allCols = getColumns(activeGrid);
  for (const [colId, values] of Object.entries(colFilters)) {
    if (values.size === 0) continue;
    const colLabel = allCols.find((c) => c.id === colId)?.label ?? colId;
    const valueSnippet =
      values.size === 1
        ? `"${Array.from(values)[0]}"`
        : `${values.size} giá trị`;
    chips.push({
      key: `col-${colId}`,
      label: `${colLabel}: ${valueSnippet}`,
      icon: "⌕",
      clear: () => f.clearColumnFilter(activeGrid, colId),
    });
  }

  if (sort.column && sort.dir) {
    const cols = getColumns(activeGrid);
    const colLabel = cols.find((c) => c.id === sort.column)?.label ?? sort.column;
    const arrow = sort.dir === "asc" ? "↑" : "↓";
    const dirLabel = sort.dir === "asc" ? "tăng dần" : "giảm dần";
    chips.push({
      key: "sort",
      label: `${colLabel} ${arrow} (${dirLabel})`,
      icon: "⇅",
      variant: "sort",
      clear: () => useFilterStore.getState().resetSort(activeGrid),
    });
  }

  if (chips.length === 0) return null;

  // Tách filter chips và sort chip — sort hiển thị màu khác cho phân biệt rõ.
  const filterChips = chips.filter((c) => c.variant !== "sort");
  const sortChips = chips.filter((c) => c.variant === "sort");

  return (
    <div className="flex flex-wrap items-center gap-1.5 px-1 -mt-1">
      {filterChips.length > 0 && (
        <>
          <span className="text-[10px] uppercase tracking-wider text-fg-muted font-semibold">
            Lọc:
          </span>
          {filterChips.map((c) => (
            <button
              key={c.key}
              onClick={c.clear}
              className={cn(
                "group flex items-center gap-1 px-2 py-0.5 rounded-md",
                "bg-accent/10 border border-accent/30 text-accent text-[11px] font-medium",
                "hover:bg-accent/20 transition-colors"
              )}
              title="Click để xoá filter này"
            >
              {c.icon && <span aria-hidden>{c.icon}</span>}
              <span>{c.label}</span>
              <span className="text-fg-muted group-hover:text-accent">✕</span>
            </button>
          ))}
        </>
      )}

      {sortChips.length > 0 && (
        <>
          {filterChips.length > 0 && (
            <span className="text-border mx-1">·</span>
          )}
          <span className="text-[10px] uppercase tracking-wider text-fg-muted font-semibold">
            Sắp xếp:
          </span>
          {sortChips.map((c) => (
            <button
              key={c.key}
              onClick={c.clear}
              className={cn(
                "group flex items-center gap-1 px-2 py-0.5 rounded-md",
                "bg-chip-review/30 border border-chip-review-fg/40 text-chip-review-fg text-[11px] font-medium",
                "hover:bg-chip-review/50 transition-colors"
              )}
              title="Click để xoá sắp xếp"
            >
              {c.icon && <span aria-hidden>{c.icon}</span>}
              <span>{c.label}</span>
              <span className="text-fg-muted group-hover:text-chip-review-fg">✕</span>
            </button>
          ))}
        </>
      )}

      <button
        onClick={() => f.reset()}
        className="text-[11px] text-fg-muted hover:text-fg-primary underline ml-1"
      >
        Xoá tất cả
      </button>
    </div>
  );
}

function formatVN(iso: string): string {
  const [y, m, d] = iso.split("-");
  return `${d}/${m}/${y}`;
}
