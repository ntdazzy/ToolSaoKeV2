import { create } from "zustand";
import { logger } from "@/lib/tauri";
import type {
  ActiveGrid,
  FlowFilter,
  MatchKindFilter,
  ReferenceFilter,
  StatusFilter,
} from "@/types/models";

export type SortDir = "asc" | "desc" | null;
export type GroupingMode = "grouped" | "flat";

export interface SortState {
  column: string | null;
  dir: SortDir;
}

interface FilterState {
  status: StatusFilter;
  flow: FlowFilter;
  reference: ReferenceFilter;
  matchKind: MatchKindFilter;
  search: string;
  dateFrom: string | null;
  dateTo: string | null;
  activeGrid: ActiveGrid;
  expandedGroups: Set<string>;
  // Hiển thị nhóm hay từng dòng đơn lẻ (áp dụng cho cả 2 grid).
  groupingMode: GroupingMode;
  // Sort state per side. Click cùng cột: default → asc → desc → default.
  sortSystem: SortState;
  sortBank: SortState;
  // Chế độ chọn (hiển thị cột checkbox + nút tính tổng).
  selectionMode: boolean;
  // Set row_id đang được tick — namespaced theo `${side}:${row_id}`.
  checkedRows: Set<string>;
  // Quick filter từ header column — Map<colId, Set<value>>. Set rỗng = không filter.
  columnFiltersSystem: Record<string, Set<string>>;
  columnFiltersBank: Record<string, Set<string>>;

  setStatus: (s: StatusFilter) => void;
  setFlow: (f: FlowFilter) => void;
  setReference: (r: ReferenceFilter) => void;
  setMatchKind: (m: MatchKindFilter) => void;
  setSearch: (s: string) => void;
  setDateFrom: (d: string | null) => void;
  setDateTo: (d: string | null) => void;
  setActiveGrid: (g: ActiveGrid) => void;
  toggleGroup: (key: string) => void;
  expandAllGroups: (keys: string[]) => void;
  collapseAllGroups: () => void;
  setGroupingMode: (m: GroupingMode) => void;
  cycleSort: (side: ActiveGrid, column: string) => void;
  resetSort: (side: ActiveGrid) => void;
  toggleSelectionMode: () => void;
  setSelectionMode: (on: boolean) => void;
  toggleChecked: (side: ActiveGrid, rowId: string) => void;
  setCheckedBulk: (side: ActiveGrid, rowIds: string[], checked: boolean) => void;
  clearChecked: () => void;
  setColumnFilter: (side: ActiveGrid, colId: string, values: Set<string>) => void;
  clearColumnFilter: (side: ActiveGrid, colId: string) => void;
  clearAllColumnFilters: (side: ActiveGrid) => void;
  reset: () => void;
}

const EMPTY_SORT: SortState = { column: null, dir: null };

export const useFilterStore = create<FilterState>((set) => ({
  status: "all",
  flow: "all",
  reference: "all",
  matchKind: "all",
  search: "",
  dateFrom: null,
  dateTo: null,
  activeGrid: "system",
  expandedGroups: new Set<string>(),
  groupingMode: "grouped",
  sortSystem: { ...EMPTY_SORT },
  sortBank: { ...EMPTY_SORT },
  selectionMode: false,
  checkedRows: new Set<string>(),
  columnFiltersSystem: {},
  columnFiltersBank: {},

  setStatus: (status) => {
    logger.debug("filter.setStatus", { status });
    set({ status });
  },
  setFlow: (flow) => {
    logger.debug("filter.setFlow", { flow });
    set({ flow });
  },
  setReference: (reference) => {
    logger.debug("filter.setReference", { reference });
    set({ reference });
  },
  setMatchKind: (matchKind) => {
    logger.debug("filter.setMatchKind", { matchKind });
    set({ matchKind });
  },
  setSearch: (search) => {
    // Debounced log để tránh spam khi gõ search
    set({ search });
    if (typeof window !== "undefined") {
      const w = window as unknown as { __searchLogTimer?: ReturnType<typeof setTimeout> };
      if (w.__searchLogTimer) clearTimeout(w.__searchLogTimer);
      w.__searchLogTimer = setTimeout(() => {
        if (search.trim()) logger.debug("filter.setSearch", { search });
      }, 600);
    }
  },
  setDateFrom: (dateFrom) => {
    logger.debug("filter.setDateFrom", { dateFrom });
    set({ dateFrom });
  },
  setDateTo: (dateTo) => {
    logger.debug("filter.setDateTo", { dateTo });
    set({ dateTo });
  },
  setActiveGrid: (activeGrid) => {
    logger.debug("filter.setActiveGrid", { activeGrid });
    set({ activeGrid });
  },

  toggleGroup: (key) =>
    set((state) => {
      const next = new Set(state.expandedGroups);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return { expandedGroups: next };
    }),
  expandAllGroups: (keys) => set({ expandedGroups: new Set(keys) }),
  collapseAllGroups: () => set({ expandedGroups: new Set() }),

  setGroupingMode: (groupingMode) => {
    logger.debug("filter.setGroupingMode", { groupingMode });
    set({ groupingMode });
  },

  cycleSort: (side, column) =>
    set((state) => {
      const cur = side === "system" ? state.sortSystem : state.sortBank;
      let next: SortState;
      if (cur.column !== column) next = { column, dir: "asc" };
      else if (cur.dir === "asc") next = { column, dir: "desc" };
      else if (cur.dir === "desc") next = { ...EMPTY_SORT };
      else next = { column, dir: "asc" };
      logger.debug("filter.cycleSort", { side, column, dir: next.dir });
      return side === "system" ? { sortSystem: next } : { sortBank: next };
    }),
  resetSort: (side) =>
    set(side === "system"
      ? { sortSystem: { ...EMPTY_SORT } }
      : { sortBank: { ...EMPTY_SORT } }),

  toggleSelectionMode: () =>
    set((state) => {
      const next = !state.selectionMode;
      logger.debug("filter.toggleSelectionMode", { selectionMode: next });
      return {
        selectionMode: next,
        checkedRows: state.selectionMode ? new Set() : state.checkedRows,
      };
    }),
  setSelectionMode: (on) =>
    set((state) => ({
      selectionMode: on,
      checkedRows: on ? state.checkedRows : new Set(),
    })),
  toggleChecked: (side, rowId) =>
    set((state) => {
      const key = `${side}:${rowId}`;
      const next = new Set(state.checkedRows);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return { checkedRows: next };
    }),
  setCheckedBulk: (side, rowIds, checked) =>
    set((state) => {
      const next = new Set(state.checkedRows);
      for (const id of rowIds) {
        const key = `${side}:${id}`;
        if (checked) next.add(key);
        else next.delete(key);
      }
      return { checkedRows: next };
    }),
  clearChecked: () => set({ checkedRows: new Set() }),

  setColumnFilter: (side, colId, values) =>
    set((state) => {
      const key = side === "system" ? "columnFiltersSystem" : "columnFiltersBank";
      const cur = state[key];
      const next = { ...cur };
      if (values.size === 0) {
        delete next[colId];
      } else {
        next[colId] = values;
      }
      logger.debug("filter.setColumnFilter", {
        side,
        colId,
        count: values.size,
      });
      return { [key]: next } as Partial<FilterState>;
    }),

  clearColumnFilter: (side, colId) =>
    set((state) => {
      const key = side === "system" ? "columnFiltersSystem" : "columnFiltersBank";
      const cur = state[key];
      if (!cur[colId]) return {};
      const next = { ...cur };
      delete next[colId];
      return { [key]: next } as Partial<FilterState>;
    }),

  clearAllColumnFilters: (side) =>
    set(() => {
      const key = side === "system" ? "columnFiltersSystem" : "columnFiltersBank";
      return { [key]: {} } as Partial<FilterState>;
    }),

  reset: () => {
    logger.info("filter.reset: xoá toàn bộ bộ lọc");
    set({
      status: "all",
      flow: "all",
      reference: "all",
      matchKind: "all",
      search: "",
      dateFrom: null,
      dateTo: null,
      sortSystem: { ...EMPTY_SORT },
      sortBank: { ...EMPTY_SORT },
      columnFiltersSystem: {},
      columnFiltersBank: {},
    });
  },
}));
