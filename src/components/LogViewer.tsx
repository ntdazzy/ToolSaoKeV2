import { useEffect, useState } from "react";
import { listLogDays, openLogDir, readLogDay, type LogEntryDTO } from "@/lib/tauri";
import { cn } from "@/lib/cn";

interface Props {
  onClose: () => void;
}

const LEVEL_COLOR: Record<string, string> = {
  DEBUG: "text-fg-muted",
  INFO: "text-accent",
  WARN: "text-chip-review-fg",
  ERROR: "text-chip-unmatched-fg",
};

export function LogViewer({ onClose }: Props) {
  const [days, setDays] = useState<string[]>([]);
  const [selected, setSelected] = useState<string>("");
  const [entries, setEntries] = useState<LogEntryDTO[]>([]);
  const [loading, setLoading] = useState(false);
  const [filter, setFilter] = useState("");
  const [levelFilter, setLevelFilter] = useState<string>("ALL");

  useEffect(() => {
    listLogDays().then((d) => {
      setDays(d);
      const today = todayYmd();
      // Nếu hôm nay có log thì select ngày đó, không thì ngày mới nhất.
      if (d.includes(today)) setSelected(today);
      else if (d.length > 0) setSelected(d[0]);
      else setSelected(today); // Vẫn read để hiện rỗng đẹp đẽ
    });
  }, []);

  useEffect(() => {
    if (!selected) return;
    setLoading(true);
    readLogDay(selected)
      .then((es) => {
        setEntries(es);
        setLoading(false);
      })
      .catch(() => {
        setEntries([]);
        setLoading(false);
      });
  }, [selected]);

  const filtered = entries
    .filter((e) => (levelFilter === "ALL" ? true : e.level === levelFilter))
    .filter((e) => {
      if (!filter.trim()) return true;
      const q = filter.toLowerCase();
      return (
        e.message.toLowerCase().includes(q) ||
        (e.data ?? "").toLowerCase().includes(q)
      );
    });

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center p-6 bg-black/40 backdrop-blur-sm animate-fade-in"
      onClick={onClose}
    >
      <div
        className="bg-bg-card rounded-2xl shadow-lg border border-border w-full max-w-5xl max-h-[88vh] overflow-hidden flex flex-col animate-scale-in"
        onClick={(e) => e.stopPropagation()}
      >
        {/* Header */}
        <div className="flex items-center justify-between px-5 py-3 border-b border-border bg-bg-subtle">
          <div className="flex items-center gap-2">
            <span className="text-lg">📋</span>
            <h3 className="font-semibold text-base">Nhật ký hệ thống</h3>
            <span className="text-xs text-fg-muted">·</span>
            <span className="text-xs text-fg-muted">
              {entries.length.toLocaleString("vi-VN")} dòng
              {filtered.length !== entries.length &&
                ` (đang xem ${filtered.length.toLocaleString("vi-VN")})`}
            </span>
          </div>
          <div className="flex items-center gap-2">
            <button
              onClick={() => openLogDir()}
              className="px-3 py-1.5 rounded-lg text-xs font-medium border border-border hover:bg-bg-hover transition-colors"
              title="Mở thư mục chứa file log bằng file manager"
            >
              📁 Mở thư mục log
            </button>
            <button
              onClick={onClose}
              className="px-3 py-1.5 rounded-lg text-xs font-medium border border-border hover:bg-bg-hover"
            >
              Đóng
            </button>
          </div>
        </div>

        {/* Toolbar */}
        <div className="flex flex-wrap items-center gap-2 px-5 py-2 border-b border-border bg-bg-subtle/40">
          <label className="text-xs text-fg-muted">Ngày:</label>
          <select
            value={selected}
            onChange={(e) => setSelected(e.target.value)}
            className="px-2 py-1 rounded border border-border bg-bg-main text-xs"
          >
            {days.length === 0 && <option value={selected}>{formatYmd(selected)}</option>}
            {days.map((d) => (
              <option key={d} value={d}>
                {formatYmd(d)}
                {d === todayYmd() ? " (hôm nay)" : ""}
              </option>
            ))}
          </select>

          <label className="text-xs text-fg-muted ml-2">Cấp độ:</label>
          <div className="rounded-md border border-border overflow-hidden flex">
            {["ALL", "DEBUG", "INFO", "WARN", "ERROR"].map((lv) => (
              <button
                key={lv}
                onClick={() => setLevelFilter(lv)}
                className={cn(
                  "px-2 py-0.5 text-[11px] transition-colors",
                  levelFilter === lv
                    ? "bg-accent text-accent-fg"
                    : "bg-bg-card hover:bg-bg-hover"
                )}
              >
                {lv}
              </button>
            ))}
          </div>

          <input
            type="search"
            placeholder="Tìm trong log…"
            value={filter}
            onChange={(e) => setFilter(e.target.value)}
            className="ml-auto flex-1 max-w-sm px-2 py-1 rounded border border-border bg-bg-main text-xs"
          />
        </div>

        {/* Body */}
        <div className="flex-1 overflow-auto p-3 font-mono text-[11px] leading-relaxed bg-bg-main">
          {loading ? (
            <div className="text-fg-muted text-center py-6">Đang tải log…</div>
          ) : filtered.length === 0 ? (
            <div className="text-fg-muted text-center py-12">
              {entries.length === 0
                ? "Chưa có log nào cho ngày này."
                : "Không có dòng log nào khớp bộ lọc."}
            </div>
          ) : (
            <div className="space-y-0.5">
              {filtered.map((e, i) => (
                <div
                  key={i}
                  className="flex gap-2 px-2 py-1 rounded hover:bg-bg-hover"
                >
                  <span className="text-fg-muted shrink-0 tabular-nums">
                    {e.timestamp}
                  </span>
                  <span
                    className={cn(
                      "shrink-0 font-bold uppercase w-12",
                      LEVEL_COLOR[e.level] ?? "text-fg-secondary"
                    )}
                  >
                    {e.level}
                  </span>
                  {e.source && (
                    <span className="text-fg-muted shrink-0 max-w-[200px] truncate" title={e.source}>
                      {shortenSource(e.source)}
                    </span>
                  )}
                  <span className="break-words flex-1 min-w-0">
                    {e.message}
                    {e.data && (
                      <span className="text-fg-muted ml-2">{e.data}</span>
                    )}
                  </span>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

/** Rút gọn module path: "tool_saoke_v2_lib::reconcile::mod" → "reconcile" */
function shortenSource(src: string): string {
  // Bỏ prefix crate name
  const stripped = src.replace(/^tool_saoke_v2_lib::/, "");
  // Lấy 2 segment đầu cho đỡ dài
  const parts = stripped.split("::");
  if (parts.length <= 2) return stripped;
  return parts.slice(0, 2).join("::");
}

function todayYmd(): string {
  const d = new Date();
  return `${d.getFullYear()}${String(d.getMonth() + 1).padStart(2, "0")}${String(d.getDate()).padStart(2, "0")}`;
}

function formatYmd(ymd: string): string {
  if (ymd.length !== 8) return ymd;
  return `${ymd.slice(6, 8)}/${ymd.slice(4, 6)}/${ymd.slice(0, 4)}`;
}
