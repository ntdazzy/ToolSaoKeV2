import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { useFilterStore } from "@/store/filter";
import type { AnyRow, ColumnSpec, Side } from "@/lib/columns";
import { cn } from "@/lib/cn";

interface Props {
  col: ColumnSpec;
  side: Side;
  rows: AnyRow[];
  anchor: HTMLElement;
  onClose: () => void;
}

/**
 * Popover quick-filter từ header column. Hiển thị danh sách giá trị duy nhất
 * trong cột đó kèm checkbox + ô tìm trong danh sách.
 *
 * Render qua portal vào body để KHÔNG bị overflow header sticky cắt.
 */
export function ColumnFilterPopover({
  col,
  side,
  rows,
  anchor,
  onClose,
}: Props) {
  const filtersKey = side === "system" ? "columnFiltersSystem" : "columnFiltersBank";
  const filters = useFilterStore((s) => s[filtersKey]);
  const setColumnFilter = useFilterStore((s) => s.setColumnFilter);
  const popupRef = useRef<HTMLDivElement>(null);
  const [pos, setPos] = useState<{ top: number; left: number } | null>(null);
  const [search, setSearch] = useState("");
  // Snapshot state khi mở để user có thể tick nhiều rồi Apply.
  const [pendingValues, setPendingValues] = useState<Set<string>>(
    () => new Set(filters[col.id] ?? [])
  );

  // Compute unique values (top 200 để tránh chậm với cột text dài).
  const uniqueValues = useMemo(() => {
    const map = new Map<string, number>();
    for (const r of rows) {
      const v = col.getDisplay(r) || "(trống)";
      map.set(v, (map.get(v) ?? 0) + 1);
    }
    const list = Array.from(map.entries()).sort((a, b) => b[1] - a[1]);
    return list.slice(0, 500);
  }, [rows, col]);

  const filtered = useMemo(() => {
    if (!search.trim()) return uniqueValues;
    const q = search.toLowerCase();
    return uniqueValues.filter(([v]) => v.toLowerCase().includes(q));
  }, [uniqueValues, search]);

  // Position relative to anchor button
  useLayoutEffect(() => {
    const rect = anchor.getBoundingClientRect();
    const POPUP_WIDTH = 280;
    const POPUP_HEIGHT = 380;
    const margin = 8;
    let left = rect.left;
    if (left + POPUP_WIDTH > window.innerWidth - margin) {
      left = window.innerWidth - POPUP_WIDTH - margin;
    }
    if (left < margin) left = margin;
    let top = rect.bottom + 4;
    if (top + POPUP_HEIGHT > window.innerHeight - margin) {
      top = Math.max(margin, rect.top - POPUP_HEIGHT - 4);
    }
    setPos({ top, left });
  }, [anchor]);

  // Close on outside click / Escape
  useEffect(() => {
    const onClick = (e: MouseEvent) => {
      const target = e.target as Node;
      if (anchor.contains(target) || popupRef.current?.contains(target)) return;
      onClose();
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    document.addEventListener("mousedown", onClick);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("mousedown", onClick);
      document.removeEventListener("keydown", onKey);
    };
  }, [anchor, onClose]);

  function toggle(v: string) {
    setPendingValues((s) => {
      const next = new Set(s);
      if (next.has(v)) next.delete(v);
      else next.add(v);
      return next;
    });
  }

  function selectAll() {
    setPendingValues(new Set(filtered.map(([v]) => v)));
  }

  function deselectAll() {
    setPendingValues(new Set());
  }

  function apply() {
    setColumnFilter(side, col.id, pendingValues);
    onClose();
  }

  function clearFilter() {
    setColumnFilter(side, col.id, new Set());
    onClose();
  }

  if (!pos) return null;

  return createPortal(
    <div
      ref={popupRef}
      className="rounded-lg border border-border bg-bg-card shadow-xl overflow-hidden flex flex-col animate-fade-in"
      style={{
        position: "fixed",
        top: pos.top,
        left: pos.left,
        width: 280,
        maxHeight: 380,
        zIndex: 1000,
      }}
    >
      <div className="px-3 py-2 border-b border-border bg-bg-subtle">
        <div className="text-[10px] uppercase tracking-wider text-fg-muted font-bold">
          Lọc theo
        </div>
        <div className="text-sm font-semibold truncate">{col.label}</div>
      </div>

      <div className="px-2 py-2 border-b border-border">
        <input
          type="search"
          autoFocus
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="Tìm trong danh sách…"
          className="w-full px-2 py-1 rounded border border-border bg-bg-main text-xs"
        />
      </div>

      <div className="px-3 py-1 border-b border-border flex items-center gap-2 text-[10px]">
        <button onClick={selectAll} className="text-accent hover:underline">
          Chọn tất cả ({filtered.length})
        </button>
        <span className="text-border">·</span>
        <button onClick={deselectAll} className="text-fg-muted hover:text-fg-primary hover:underline">
          Bỏ chọn
        </button>
      </div>

      <div className="flex-1 overflow-auto py-1">
        {filtered.length === 0 ? (
          <div className="text-xs text-fg-muted px-3 py-4 text-center">
            Không tìm thấy giá trị
          </div>
        ) : (
          filtered.map(([v, count]) => {
            const isChecked = pendingValues.has(v);
            return (
              <label
                key={v}
                className={cn(
                  "flex items-center gap-2 px-3 py-1 cursor-pointer text-xs hover:bg-bg-hover",
                  isChecked && "bg-accent/5"
                )}
              >
                <input
                  type="checkbox"
                  checked={isChecked}
                  onChange={() => toggle(v)}
                  className="accent-accent"
                />
                <span className="flex-1 truncate" title={v}>
                  {v}
                </span>
                <span className="text-[10px] text-fg-muted tabular-nums shrink-0">
                  {count}
                </span>
              </label>
            );
          })
        )}
      </div>

      <div className="border-t border-border px-2 py-2 flex items-center gap-2 bg-bg-subtle">
        <button
          onClick={clearFilter}
          className="px-2 py-1 text-[11px] text-fg-secondary hover:text-fg-primary"
        >
          Xoá filter
        </button>
        <div className="ml-auto flex items-center gap-1.5">
          <button
            onClick={onClose}
            className="px-3 py-1 rounded text-[11px] border border-border bg-bg-card hover:bg-bg-hover"
          >
            Huỷ
          </button>
          <button
            onClick={apply}
            className="px-3 py-1 rounded text-[11px] font-semibold bg-accent text-accent-fg hover:opacity-90"
          >
            Áp dụng ({pendingValues.size})
          </button>
        </div>
      </div>
    </div>,
    document.body
  );
}
