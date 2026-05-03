import { startTransition, useEffect, useMemo, useState, useTransition } from "react";
import { save } from "@tauri-apps/plugin-dialog";
import { MetadataCard } from "@/components/MetadataCard";
import { SummaryChips } from "@/components/SummaryChips";
import { FilterToolbar } from "@/components/FilterToolbar";
import { ActiveFilters } from "@/components/ActiveFilters";
import { TransactionGrid } from "@/components/TransactionGrid";
import { GridSkeleton } from "@/components/Skeleton";
import { PairDialog } from "@/components/PairDialog";
import { HistoryDialog } from "@/components/HistoryDialog";
import { SumDialog } from "@/components/SumDialog";
import { SettingsDialog } from "@/components/SettingsDialog";
import { LogViewer } from "@/components/LogViewer";
import { useScanStore } from "@/store/scan";
import { useFilterStore } from "@/store/filter";
import { useSettingsStore } from "@/store/settings";
import { exportGrid, logger } from "@/lib/tauri";
import { cn } from "@/lib/cn";
import type { ActiveGrid, BankTransaction, SystemTransaction } from "@/types/models";

export function ResultsPage() {
  const result = useScanStore((s) => s.result)!;
  const setToast = useScanStore((s) => s.setToast);
  const activeGrid = useFilterStore((s) => s.activeGrid);
  const setActiveGrid = useFilterStore((s) => s.setActiveGrid);
  const status = useFilterStore((s) => s.status);
  const selectionMode = useFilterStore((s) => s.selectionMode);
  const toggleSelectionMode = useFilterStore((s) => s.toggleSelectionMode);
  const checkedRows = useFilterStore((s) => s.checkedRows);

  const [pairTarget, setPairTarget] =
    useState<SystemTransaction | BankTransaction | null>(null);
  const [historyOpen, setHistoryOpen] = useState(false);
  const [sumOpen, setSumOpen] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [logsOpen, setLogsOpen] = useState(false);
  const attachStatement = useSettingsStore((s) => s.attachStatementOnExport);
  const splitScreen = useSettingsStore((s) => s.splitScreen);
  const setSplitScreen = useSettingsStore((s) => s.setSplitScreen);
  const [isExporting, setIsExporting] = useState(false);
  const [isSwitchingGrid, switchGrid] = useTransition();

  const checkedCount = useMemo(() => {
    let n = 0;
    const prefix = `${activeGrid}:`;
    for (const k of checkedRows) if (k.startsWith(prefix)) n++;
    return n;
  }, [checkedRows, activeGrid]);

  const clearChecked = useFilterStore((s) => s.clearChecked);

  /** Lấy các row đã tick ở phía hiện tại. */
  function getCheckedRows(): (SystemTransaction | BankTransaction)[] {
    const prefix = `${activeGrid}:`;
    const ids = Array.from(checkedRows)
      .filter((k) => k.startsWith(prefix))
      .map((k) => k.slice(prefix.length));
    const idSet = new Set(ids);
    const pool = activeGrid === "system" ? result.system_rows : result.bank_rows;
    return pool.filter((r) => idSet.has(r.row_id));
  }

  async function handleCopySelected() {
    const rows = getCheckedRows();
    if (rows.length === 0) return;
    const lines = rows.map((r) => {
      if ("voucher_date" in r) {
        return `${r.excel_row}\t${r.voucher_date ?? ""}\t${r.voucher_number}\t${r.summary}\t${r.amount}`;
      }
      return `${r.excel_row}\t${r.transaction_date ?? ""}\t${r.reference_number}\t${r.description}\t${r.amount}`;
    });
    const text = lines.join("\n");
    try {
      await navigator.clipboard.writeText(text);
      logger.info("Copy selected rows", { count: rows.length });
      setToast({
        kind: "success",
        text: `Đã copy ${rows.length} dòng vào clipboard.`,
      });
    } catch (e) {
      logger.error("Copy clipboard failed", { error: String(e) });
      setToast({ kind: "error", text: "Không copy được vào clipboard." });
    }
  }

  async function handleExportSelected() {
    const rows = getCheckedRows();
    if (rows.length === 0) return;
    try {
      setIsExporting(true);
      const isSystem = activeGrid === "system";
      const headers = isSystem ? result.system_headers : result.bank_headers;
      const rowsPayload = rows.map((r) => ({
        display_values: r.display_values,
        status: r.status,
      }));
      const path = await save({
        defaultPath: isSystem
          ? "HeThong_DaChon.xlsx"
          : "SaoKe_DaChon.xlsx",
        filters: [{ name: "Excel", extensions: ["xlsx"] }],
      });
      if (!path) {
        setIsExporting(false);
        return;
      }
      await exportGrid(
        headers,
        rowsPayload,
        path,
        false,
        isSystem ? "HeThong_DaChon" : "SaoKe_DaChon",
        null
      );
      logger.info("Export selected rows", { count: rows.length, path });
      setToast({
        kind: "success",
        text: `Đã xuất ${rows.length} dòng đã chọn.`,
      });
    } catch (e) {
      const msg = typeof e === "string" ? e : (e as Error).message;
      logger.error("Export selected failed", { error: msg });
      setToast({ kind: "error", text: `Lỗi xuất: ${msg}` });
    } finally {
      setIsExporting(false);
    }
  }

  // Keyboard shortcuts: Ctrl+F = focus search, Ctrl+R = reset filters,
  // Ctrl+Tab = switch grid, Esc = close dialogs.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const meta = e.ctrlKey || e.metaKey;
      const inField =
        document.activeElement instanceof HTMLInputElement ||
        document.activeElement instanceof HTMLTextAreaElement ||
        document.activeElement instanceof HTMLSelectElement;

      if (meta && e.key.toLowerCase() === "f") {
        e.preventDefault();
        const el = document.querySelector<HTMLInputElement>(
          "input[data-search-input]"
        );
        el?.focus();
        el?.select();
      } else if (meta && e.key.toLowerCase() === "r" && !inField) {
        e.preventDefault();
        useFilterStore.getState().reset();
      } else if (meta && e.key === "Tab") {
        e.preventDefault();
        const next: ActiveGrid = activeGrid === "system" ? "bank" : "system";
        setActiveGrid(next);
      } else if (e.key === "Escape") {
        if (pairTarget) setPairTarget(null);
        else if (sumOpen) setSumOpen(false);
        else if (historyOpen) setHistoryOpen(false);
        else if (settingsOpen) setSettingsOpen(false);
        else if (logsOpen) setLogsOpen(false);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [activeGrid, setActiveGrid, pairTarget, sumOpen, historyOpen, settingsOpen, logsOpen]);

  // Panic close — listen event từ App double-Esc để force đóng MỌI dialog,
  // kể cả khi chúng đang trong state inconsistent (vd. backdrop kẹt).
  useEffect(() => {
    const onPanic = () => {
      setPairTarget(null);
      setHistoryOpen(false);
      setSumOpen(false);
      setSettingsOpen(false);
      setLogsOpen(false);
    };
    window.addEventListener("bsr:panic-close-dialogs", onPanic);
    return () =>
      window.removeEventListener("bsr:panic-close-dialogs", onPanic);
  }, []);

  function handleSwitchGrid(target: ActiveGrid) {
    if (target === activeGrid) return;
    logger.info("Switch grid", { from: activeGrid, to: target });
    switchGrid(() => {
      setActiveGrid(target);
    });
  }

  async function handleExport() {
    try {
      setIsExporting(true);
      logger.info("Export Excel: start", { side: activeGrid, attachStatement });
      const isSystem = activeGrid === "system";
      const headers = isSystem ? result.system_headers : result.bank_headers;
      const rows = (isSystem ? result.system_rows : result.bank_rows).map(
        (r) => ({ display_values: r.display_values, status: r.status })
      );
      const path = await save({
        defaultPath: isSystem ? "HeThong_Xuat.xlsx" : "SaoKe_Xuat.xlsx",
        filters: [{ name: "Excel", extensions: ["xlsx"] }],
      });
      if (!path) {
        setIsExporting(false);
        logger.info("Export Excel: cancelled by user");
        return;
      }
      await exportGrid(
        headers,
        rows,
        path,
        status === "all",
        isSystem ? "HeThong_Xuat" : "SaoKe_Xuat",
        attachStatement ? result.bank_file : null
      );
      logger.info("Export Excel: success", { path, rows: rows.length });
      setToast({
        kind: "success",
        text: attachStatement
          ? "Đã xuất file kèm sheet sao kê gốc."
          : "Đã xuất file thành công.",
      });
    } catch (e) {
      const msg = typeof e === "string" ? e : (e as Error).message;
      logger.error("Export Excel: failed", { error: msg });
      setToast({
        kind: "error",
        text: `Lỗi xuất file: ${msg}`,
      });
    } finally {
      setIsExporting(false);
    }
  }

  return (
    <div className="h-full flex flex-col px-6 py-4 gap-3 overflow-hidden animate-slide-up">
      <MetadataCard metadata={result.metadata} />

      {/* HÀNG 1: chips (trái) + tab toggle + actions (phải, gom 1 cụm) */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <SummaryChips summary={result.summary} side={activeGrid} />

        <div className="flex items-center gap-2">
          {/* Tab Hệ thống / Sao kê (+ Split-screen) */}
          <div
            className={cn(
              "rounded-lg border border-border overflow-hidden flex transition-opacity shrink-0",
              isSwitchingGrid && "opacity-70"
            )}
          >
            <GridToggleButton
              active={activeGrid === "system" && !splitScreen}
              loading={isSwitchingGrid && activeGrid !== "system"}
              onClick={() => {
                if (splitScreen) setSplitScreen(false);
                handleSwitchGrid("system");
              }}
              label="Hệ thống"
            />
            <GridToggleButton
              active={activeGrid === "bank" && !splitScreen}
              loading={isSwitchingGrid && activeGrid !== "bank"}
              onClick={() => {
                if (splitScreen) setSplitScreen(false);
                handleSwitchGrid("bank");
              }}
              label="Sao kê"
            />
            <button
              onClick={() => setSplitScreen(!splitScreen)}
              className={cn(
                "px-3 py-1.5 text-xs font-semibold transition-all flex items-center gap-1 border-l border-border",
                splitScreen
                  ? "bg-accent text-accent-fg"
                  : "bg-bg-card text-fg-secondary hover:bg-bg-hover"
              )}
              title="Hiển thị song song Hệ thống ↔ Sao kê"
            >
              <span aria-hidden>⇋</span>
              <span className="hidden lg:inline">Song song</span>
            </button>
          </div>

          {/* Divider */}
          <div className="h-6 w-px bg-border mx-1" />

          {/* Cụm hành động: Lịch sử | Cài đặt | Xuất Excel */}
          <button
            onClick={() => setHistoryOpen(true)}
            className="px-3 py-1.5 rounded-lg text-xs font-medium border border-border bg-bg-card hover:bg-bg-hover transition-colors flex items-center gap-1.5"
            title="Xem lịch sử dò"
          >
            <span>Lịch sử</span>
          </button>
          <button
            onClick={() => setSettingsOpen(true)}
            className="px-2.5 py-1.5 rounded-lg text-xs font-medium border border-border bg-bg-card hover:bg-bg-hover transition-colors flex items-center gap-1.5"
            title="Cài đặt — theme, column visibility, log…"
            aria-label="Cài đặt"
          >
            <span className="text-base leading-none">⚙</span>
            <span className="hidden md:inline">Cài đặt</span>
          </button>
          <button
            onClick={() =>
              startTransition(() => {
                handleExport();
              })
            }
            disabled={isExporting}
            className={cn(
              "px-4 py-1.5 rounded-lg text-xs font-semibold bg-accent text-accent-fg transition-all",
              "hover:opacity-90 disabled:opacity-60 disabled:cursor-wait flex items-center gap-1.5 shadow-sm"
            )}
            title={
              attachStatement
                ? "Xuất Excel kèm sheet sao kê gốc"
                : "Xuất Excel (không kèm sao kê gốc — bật trong Cài đặt)"
            }
          >
            {isExporting && (
              <span className="w-3 h-3 border-2 border-current border-t-transparent rounded-full animate-spin" />
            )}
            <span>{isExporting ? "Đang xuất…" : "Xuất Excel"}</span>
          </button>
        </div>
      </div>

      <FilterToolbar
        selectionMode={selectionMode}
        toggleSelectionMode={toggleSelectionMode}
        checkedCount={checkedCount}
        onOpenSum={() => setSumOpen(true)}
        onCopySelected={handleCopySelected}
        onExportSelected={handleExportSelected}
        onClearSelection={clearChecked}
      />
      <ActiveFilters />

      <div className="flex-1 overflow-hidden relative">
        {isSwitchingGrid ? (
          <div className="absolute inset-0 animate-fade-in">
            <GridSkeleton />
          </div>
        ) : splitScreen ? (
          <div className="h-full flex gap-3 tab-content">
            <div className="flex-1 min-w-0">
              <TransactionGrid
                rows={result.system_rows}
                onOpenPair={setPairTarget}
                side="system"
              />
            </div>
            <div className="flex-1 min-w-0">
              <TransactionGrid
                rows={result.bank_rows}
                onOpenPair={setPairTarget}
                side="bank"
              />
            </div>
          </div>
        ) : (
          <div key={activeGrid} className="h-full tab-content">
            {activeGrid === "system" ? (
              <TransactionGrid
                rows={result.system_rows}
                onOpenPair={setPairTarget}
                side="system"
              />
            ) : (
              <TransactionGrid
                rows={result.bank_rows}
                onOpenPair={setPairTarget}
                side="bank"
              />
            )}
          </div>
        )}
      </div>

      {pairTarget && (
        <PairDialog
          result={result}
          selected={pairTarget}
          onClose={() => setPairTarget(null)}
        />
      )}
      {historyOpen && <HistoryDialog onClose={() => setHistoryOpen(false)} />}
      {sumOpen && <SumDialog onClose={() => setSumOpen(false)} />}
      {settingsOpen && (
        <SettingsDialog
          onClose={() => setSettingsOpen(false)}
          onOpenLogs={() => {
            setSettingsOpen(false);
            setLogsOpen(true);
          }}
        />
      )}
      {logsOpen && <LogViewer onClose={() => setLogsOpen(false)} />}
    </div>
  );
}

interface GridToggleButtonProps {
  active: boolean;
  loading: boolean;
  onClick: () => void;
  label: string;
}

function GridToggleButton({ active, loading, onClick, label }: GridToggleButtonProps) {
  return (
    <button
      onClick={onClick}
      disabled={loading}
      className={cn(
        "px-3 py-1.5 text-xs font-semibold transition-all min-w-[88px] flex items-center justify-center gap-1.5",
        active
          ? "bg-accent text-accent-fg"
          : "bg-bg-card text-fg-secondary hover:bg-bg-hover"
      )}
    >
      {loading && (
        <span className="w-3 h-3 border-2 border-current border-t-transparent rounded-full animate-spin" />
      )}
      <span>{label}</span>
    </button>
  );
}
