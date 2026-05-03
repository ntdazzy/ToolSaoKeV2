import { invoke } from "@tauri-apps/api/core";
import type {
  FileKind,
  HistoryEntry,
  ReconciliationResult,
} from "@/types/models";

export async function detectFileKind(path: string): Promise<FileKind> {
  return invoke<FileKind>("detect_file_kind", { path });
}

export async function runScan(
  systemPath: string,
  bankPath: string
): Promise<ReconciliationResult> {
  return invoke<ReconciliationResult>("run_scan", {
    systemPath,
    bankPath,
  });
}

export async function listHistory(limit = 8): Promise<HistoryEntry[]> {
  return invoke<HistoryEntry[]>("list_history", { limit });
}

export interface ExportRowPayload {
  display_values: string[];
  status: string;
}

export async function exportGrid(
  headers: string[],
  rows: ExportRowPayload[],
  outputPath: string,
  highlightUnmatched: boolean,
  sheetName: string,
  attachedStatementPath?: string | null
): Promise<void> {
  return invoke("export_grid", {
    headers,
    rows,
    outputPath,
    highlightUnmatched,
    sheetName,
    attachedStatementPath: attachedStatementPath ?? null,
  });
}

/* ============ Logging ============ */

export type LogLevel = "DEBUG" | "INFO" | "WARN" | "ERROR";

export interface LogEntryDTO {
  timestamp: string;
  level: string;
  message: string;
  data: string | null;
  source?: string | null;
}

export async function logEvent(
  level: LogLevel,
  message: string,
  data?: unknown
): Promise<void> {
  // Best-effort: invocation thất bại không nên crash app
  try {
    await invoke("log_event", {
      level,
      message,
      data: data === undefined ? null : JSON.stringify(data),
    });
  } catch (e) {
    // Swallow — log to console as fallback
    // eslint-disable-next-line no-console
    console.warn("logEvent failed", e);
  }
}

export async function readLogDay(ymd = ""): Promise<LogEntryDTO[]> {
  return invoke<LogEntryDTO[]>("read_log_day", { ymd });
}

export async function listLogDays(): Promise<string[]> {
  return invoke<string[]>("list_log_days");
}

export async function openLogDir(): Promise<string> {
  return invoke<string>("open_log_dir");
}

/** Helper viết tắt: log info. */
export const logger = {
  debug: (msg: string, data?: unknown) => logEvent("DEBUG", msg, data),
  info: (msg: string, data?: unknown) => logEvent("INFO", msg, data),
  warn: (msg: string, data?: unknown) => logEvent("WARN", msg, data),
  error: (msg: string, data?: unknown) => logEvent("ERROR", msg, data),
};
