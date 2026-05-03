import { create } from "zustand";

const STORAGE_KEY = "tsk-settings";

export type Density = "compact" | "comfortable";

export interface SettingsState {
  /** Cột bị ẩn (id) — phía system */
  hiddenSystemCols: Set<string>;
  /** Cột bị ẩn (id) — phía bank */
  hiddenBankCols: Set<string>;
  /** Khi xuất Excel có kèm sheet sao kê gốc */
  attachStatementOnExport: boolean;
  /** Auto-fit width cột theo content data (thay vì width cứng) */
  autoFitColumns: boolean;
  /** Mật độ row: compact (gọn) / comfortable (thoáng) */
  density: Density;
  /** Pin cột # ở bên trái khi scroll ngang */
  pinFirstColumn: boolean;
  /** Hiện hover preview cho row đã matched */
  hoverPreview: boolean;
  /** Split-screen: hiển thị Hệ thống + Sao kê đồng thời */
  splitScreen: boolean;

  toggleColumn: (side: "system" | "bank", colId: string) => void;
  setColumnVisible: (side: "system" | "bank", colId: string, visible: boolean) => void;
  showAllColumns: (side: "system" | "bank") => void;
  setAttachStatement: (v: boolean) => void;
  setAutoFitColumns: (v: boolean) => void;
  setDensity: (d: Density) => void;
  setPinFirstColumn: (v: boolean) => void;
  setHoverPreview: (v: boolean) => void;
  setSplitScreen: (v: boolean) => void;
}

interface PersistShape {
  hiddenSystemCols: string[];
  hiddenBankCols: string[];
  attachStatementOnExport: boolean;
  autoFitColumns: boolean;
  density: Density;
  pinFirstColumn: boolean;
  hoverPreview: boolean;
  splitScreen: boolean;
}

function load(): PersistShape {
  const def: PersistShape = {
    hiddenSystemCols: [],
    hiddenBankCols: [],
    attachStatementOnExport: true,
    autoFitColumns: true,
    density: "comfortable",
    pinFirstColumn: true,
    hoverPreview: true,
    splitScreen: false,
  };
  if (typeof window === "undefined") return def;
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return def;
    const parsed = JSON.parse(raw);
    return {
      hiddenSystemCols: Array.isArray(parsed.hiddenSystemCols) ? parsed.hiddenSystemCols : [],
      hiddenBankCols: Array.isArray(parsed.hiddenBankCols) ? parsed.hiddenBankCols : [],
      attachStatementOnExport:
        typeof parsed.attachStatementOnExport === "boolean"
          ? parsed.attachStatementOnExport
          : true,
      autoFitColumns:
        typeof parsed.autoFitColumns === "boolean" ? parsed.autoFitColumns : true,
      density:
        parsed.density === "compact" || parsed.density === "comfortable"
          ? parsed.density
          : "comfortable",
      pinFirstColumn:
        typeof parsed.pinFirstColumn === "boolean" ? parsed.pinFirstColumn : true,
      hoverPreview:
        typeof parsed.hoverPreview === "boolean" ? parsed.hoverPreview : true,
      splitScreen:
        typeof parsed.splitScreen === "boolean" ? parsed.splitScreen : false,
    };
  } catch {
    return def;
  }
}

function persist(snapshot: {
  hiddenSystemCols: Set<string>;
  hiddenBankCols: Set<string>;
  attachStatementOnExport: boolean;
  autoFitColumns: boolean;
  density: Density;
  pinFirstColumn: boolean;
  hoverPreview: boolean;
  splitScreen: boolean;
}) {
  if (typeof window === "undefined") return;
  const shape: PersistShape = {
    hiddenSystemCols: Array.from(snapshot.hiddenSystemCols),
    hiddenBankCols: Array.from(snapshot.hiddenBankCols),
    attachStatementOnExport: snapshot.attachStatementOnExport,
    autoFitColumns: snapshot.autoFitColumns,
    density: snapshot.density,
    pinFirstColumn: snapshot.pinFirstColumn,
    hoverPreview: snapshot.hoverPreview,
    splitScreen: snapshot.splitScreen,
  };
  localStorage.setItem(STORAGE_KEY, JSON.stringify(shape));
}

const initial = load();

export const useSettingsStore = create<SettingsState>((set) => ({
  hiddenSystemCols: new Set(initial.hiddenSystemCols),
  hiddenBankCols: new Set(initial.hiddenBankCols),
  attachStatementOnExport: initial.attachStatementOnExport,
  autoFitColumns: initial.autoFitColumns,
  density: initial.density,
  pinFirstColumn: initial.pinFirstColumn,
  hoverPreview: initial.hoverPreview,
  splitScreen: initial.splitScreen,

  toggleColumn: (side, colId) =>
    set((s) => {
      const key = side === "system" ? "hiddenSystemCols" : "hiddenBankCols";
      const next = new Set(s[key]);
      if (next.has(colId)) next.delete(colId);
      else next.add(colId);
      persist({
        hiddenSystemCols: side === "system" ? next : s.hiddenSystemCols,
        hiddenBankCols: side === "bank" ? next : s.hiddenBankCols,
        attachStatementOnExport: s.attachStatementOnExport,
        autoFitColumns: s.autoFitColumns,
        density: s.density,
        pinFirstColumn: s.pinFirstColumn,
        hoverPreview: s.hoverPreview,
        splitScreen: s.splitScreen,
      });
      return { [key]: next } as Partial<SettingsState>;
    }),

  setColumnVisible: (side, colId, visible) =>
    set((s) => {
      const key = side === "system" ? "hiddenSystemCols" : "hiddenBankCols";
      const next = new Set(s[key]);
      if (visible) next.delete(colId);
      else next.add(colId);
      persist({
        hiddenSystemCols: side === "system" ? next : s.hiddenSystemCols,
        hiddenBankCols: side === "bank" ? next : s.hiddenBankCols,
        attachStatementOnExport: s.attachStatementOnExport,
        autoFitColumns: s.autoFitColumns,
        density: s.density,
        pinFirstColumn: s.pinFirstColumn,
        hoverPreview: s.hoverPreview,
        splitScreen: s.splitScreen,
      });
      return { [key]: next } as Partial<SettingsState>;
    }),

  showAllColumns: (side) =>
    set((s) => {
      const empty = new Set<string>();
      const key = side === "system" ? "hiddenSystemCols" : "hiddenBankCols";
      persist({
        hiddenSystemCols: side === "system" ? empty : s.hiddenSystemCols,
        hiddenBankCols: side === "bank" ? empty : s.hiddenBankCols,
        attachStatementOnExport: s.attachStatementOnExport,
        autoFitColumns: s.autoFitColumns,
        density: s.density,
        pinFirstColumn: s.pinFirstColumn,
        hoverPreview: s.hoverPreview,
        splitScreen: s.splitScreen,
      });
      return { [key]: empty } as Partial<SettingsState>;
    }),

  setAttachStatement: (v) =>
    set((s) => {
      persistAll(s, { attachStatementOnExport: v });
      return { attachStatementOnExport: v };
    }),

  setAutoFitColumns: (v) =>
    set((s) => {
      persistAll(s, { autoFitColumns: v });
      return { autoFitColumns: v };
    }),

  setDensity: (v) =>
    set((s) => {
      persistAll(s, { density: v });
      return { density: v };
    }),

  setPinFirstColumn: (v) =>
    set((s) => {
      persistAll(s, { pinFirstColumn: v });
      return { pinFirstColumn: v };
    }),

  setHoverPreview: (v) =>
    set((s) => {
      persistAll(s, { hoverPreview: v });
      return { hoverPreview: v };
    }),

  setSplitScreen: (v) =>
    set((s) => {
      persistAll(s, { splitScreen: v });
      return { splitScreen: v };
    }),
}));

// Helper: persist current state với 1 field override
function persistAll(s: SettingsState, override: Partial<SettingsState>) {
  persist({
    hiddenSystemCols: s.hiddenSystemCols,
    hiddenBankCols: s.hiddenBankCols,
    attachStatementOnExport: s.attachStatementOnExport,
    autoFitColumns: s.autoFitColumns,
    density: s.density,
    pinFirstColumn: s.pinFirstColumn,
    hoverPreview: s.hoverPreview,
    splitScreen: s.splitScreen,
    ...override,
  });
}
