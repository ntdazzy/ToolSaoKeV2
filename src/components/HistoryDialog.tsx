import { useEffect, useState } from "react";
import { listHistory } from "@/lib/tauri";
import { fileBaseName, formatScannedAt } from "@/lib/format";
import type { HistoryEntry } from "@/types/models";

interface Props {
  onClose: () => void;
}

export function HistoryDialog({ onClose }: Props) {
  const [entries, setEntries] = useState<HistoryEntry[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    listHistory(20)
      .then(setEntries)
      .catch((e) => setError(typeof e === "string" ? e : (e as Error).message));
  }, []);

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center p-6 bg-black/40 backdrop-blur-sm animate-fade-in"
      onClick={onClose}
    >
      <div
        className="bg-bg-card rounded-2xl shadow-lg border border-border w-full max-w-4xl max-h-[80vh] overflow-hidden flex flex-col animate-scale-in"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center justify-between px-5 py-3 border-b border-border">
          <h3 className="font-semibold text-base">Lịch sử dò</h3>
          <button
            onClick={onClose}
            className="px-3 py-1.5 rounded-lg text-xs font-medium border border-border hover:bg-bg-hover"
          >
            Đóng
          </button>
        </div>
        <div className="flex-1 overflow-auto">
          {error && (
            <div className="p-5 text-sm text-chip-unmatched-fg">Lỗi: {error}</div>
          )}
          {!error && entries === null && (
            <div className="p-5 text-sm text-fg-muted">Đang tải…</div>
          )}
          {entries && entries.length === 0 && (
            <div className="p-10 text-center text-sm text-fg-muted">
              Chưa có lần dò nào.
            </div>
          )}
          {entries && entries.length > 0 && (
            <table className="w-full text-xs">
              <thead className="sticky top-0 bg-bg-subtle border-b border-border">
                <tr>
                  <th className="px-3 py-2 text-left font-semibold uppercase tracking-wider text-fg-muted">
                    Thời điểm
                  </th>
                  <th className="px-3 py-2 text-left font-semibold uppercase tracking-wider text-fg-muted">
                    File hệ thống
                  </th>
                  <th className="px-3 py-2 text-left font-semibold uppercase tracking-wider text-fg-muted">
                    File sao kê
                  </th>
                  <th className="px-3 py-2 text-right font-semibold uppercase tracking-wider text-fg-muted">
                    Khớp
                  </th>
                  <th className="px-3 py-2 text-right font-semibold uppercase tracking-wider text-fg-muted">
                    Cần KT
                  </th>
                  <th className="px-3 py-2 text-right font-semibold uppercase tracking-wider text-fg-muted">
                    Chưa khớp
                  </th>
                </tr>
              </thead>
              <tbody>
                {entries.map((e) => (
                  <tr key={e.id} className="border-b border-border hover:bg-bg-hover">
                    <td className="px-3 py-2 whitespace-nowrap">
                      {formatScannedAt(e.scanned_at)}
                    </td>
                    <td className="px-3 py-2" title={e.system_file}>
                      {fileBaseName(e.system_file)}
                    </td>
                    <td className="px-3 py-2" title={e.bank_file}>
                      {fileBaseName(e.bank_file)}
                    </td>
                    <td className="px-3 py-2 text-right tabular-nums text-chip-matched-fg font-semibold">
                      {e.matched_system}
                    </td>
                    <td className="px-3 py-2 text-right tabular-nums text-chip-review-fg font-semibold">
                      {e.review_system}
                    </td>
                    <td className="px-3 py-2 text-right tabular-nums text-chip-unmatched-fg font-semibold">
                      {e.unmatched_system}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>
      </div>
    </div>
  );
}
