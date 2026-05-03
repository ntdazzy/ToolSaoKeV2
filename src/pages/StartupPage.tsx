import { useEffect } from "react";
import { FilePicker } from "@/components/FilePicker";
import { LoadingOverlay } from "@/components/LoadingOverlay";
import { runScan, logger } from "@/lib/tauri";
import { useScanStore } from "@/store/scan";

export function StartupPage() {
  const {
    systemPath,
    bankPath,
    loading,
    setSystemPath,
    setBankPath,
    setLoading,
    setError,
    setResult,
    setToast,
  } = useScanStore();

  // Defensive: nếu mount với loading=true (vd. HMR hoặc store bị stuck), reset.
  // Hạn chế trường hợp người dùng mở app thấy ngay overlay che màn hình.
  useEffect(() => {
    if (useScanStore.getState().loading) {
      logger.warn("StartupPage mount: loading=true bị kẹt, force reset");
      setLoading(false);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  async function handleScan() {
    if (!systemPath || !bankPath) {
      setToast({ kind: "error", text: "Vui lòng chọn đủ 2 file Excel." });
      return;
    }
    setLoading(true);
    setError(null);
    const t0 = Date.now();
    logger.info("Scan: start", { systemPath, bankPath });
    try {
      const result = await runScan(systemPath, bankPath);
      setResult(result);
      const elapsed = Date.now() - t0;
      logger.info("Scan: done", {
        elapsed_ms: elapsed,
        total_system: result.summary.total_system,
        matched_system: result.summary.matched_system,
        review_system: result.summary.review_system,
        unmatched_system: result.summary.unmatched_system,
        total_bank: result.summary.total_bank,
        matched_bank: result.summary.matched_bank,
        review_bank: result.summary.review_bank,
        unmatched_bank: result.summary.unmatched_bank,
      });
      setToast({
        kind: "success",
        text: `Dò xong: ${result.summary.matched_system} khớp · ${result.summary.review_system} cần kiểm tra · ${result.summary.unmatched_system} chưa khớp.`,
      });
    } catch (e) {
      const msg = typeof e === "string" ? e : (e as Error).message;
      logger.error("Scan: failed", { error: msg, systemPath, bankPath });
      setError(msg);
      // Toast ngắn gọn — user đọc chi tiết ở error panel hoặc log
      const shortMsg = msg.length > 120 ? msg.slice(0, 117) + "…" : msg;
      setToast({ kind: "error", text: `Lỗi dò: ${shortMsg}` });
    } finally {
      setLoading(false);
    }
  }

  const canScan = !!systemPath && !!bankPath && !loading;
  const error = useScanStore((s) => s.error);

  return (
    <div className="h-full overflow-auto">
      <div className="max-w-3xl mx-auto py-12 px-6">
        <div className="text-center mb-10">
          <h2 className="text-2xl font-bold mb-2">Đối soát giao dịch</h2>
          <p className="text-fg-secondary text-sm">
            Chọn file hệ thống và file sao kê để bắt đầu.
          </p>
        </div>

        <div className="grid md:grid-cols-2 gap-4 mb-6">
          <FilePicker
            label="File hệ thống"
            expectedKind="system"
            hint="Định dạng .xls"
            value={systemPath}
            onChange={setSystemPath}
            onWarn={(text) => setToast({ kind: "error", text })}
          />
          <FilePicker
            label="File sao kê"
            expectedKind="bank"
            hint="Định dạng .xlsx (Techcombank)"
            value={bankPath}
            onChange={setBankPath}
            onWarn={(text) => setToast({ kind: "error", text })}
          />
        </div>

        {error && <ErrorPanel error={error} onDismiss={() => setError(null)} />}

        <button
          onClick={handleScan}
          disabled={!canScan}
          className="w-full py-4 rounded-2xl bg-accent text-accent-fg text-base font-semibold shadow-md hover:opacity-90 disabled:opacity-50 disabled:cursor-not-allowed transition-opacity"
        >
          {loading ? "Đang dò…" : "Bắt đầu dò"}
        </button>
      </div>

      {loading && <LoadingOverlay />}
    </div>
  );
}

function ErrorPanel({ error, onDismiss }: { error: string; onDismiss: () => void }) {
  // Heuristic: gợi ý xử lý dựa trên loại lỗi.
  const hints: string[] = [];
  if (error.includes("thiếu cột bắt buộc") || error.includes("Header")) {
    hints.push("Mở file Excel trong Microsoft Excel / Google Sheets, kiểm tra hàng đầu tiên có đủ cột header (凭证日期, 凭证字号, 摘要, 对方科目, 金额借方, 金额贷方).");
    hints.push("Nếu cột bị rename (vd. 'Ngày KT' thay vì '凭证日期') → đổi lại tên header chuẩn rồi save lại.");
    hints.push("File xuất từ phần mềm khác có thể có thêm cột (vd. '登账标志') — không sao, app tự skip; nhưng các cột chính phải đúng tên.");
  }
  if (error.includes("không có sheet") || error.includes("rỗng")) {
    hints.push("File có thể đã bị xóa hết dữ liệu hoặc mở nhầm file template trống.");
  }
  if (error.includes("Không mở được") || error.includes("bị khóa")) {
    hints.push("Đóng file đó trong Excel rồi thử lại — file đang được khóa bởi process khác.");
    hints.push("Kiểm tra quyền đọc file (right-click → Properties → Permissions).");
  }
  if (error.includes("sao kê Techcombank")) {
    hints.push("File sao kê phải là bản gốc download từ TCB Online Banking (.xlsx).");
    hints.push("Không chỉnh sửa cấu trúc file sao kê (đặc biệt 4 dòng metadata phía trên).");
  }
  if (hints.length === 0) {
    hints.push("Mở Cài đặt → Xem log để xem chi tiết lỗi.");
  }

  return (
    <div className="rounded-xl border border-chip-unmatched-fg/40 bg-chip-unmatched/20 p-4 mb-4">
      <div className="flex items-start gap-3">
        <span className="text-xl shrink-0">⚠</span>
        <div className="flex-1 min-w-0">
          <div className="font-semibold text-chip-unmatched-fg mb-1">
            Không thể dò file
          </div>
          <div className="text-xs text-fg-secondary mb-2 break-words whitespace-pre-wrap">
            {error}
          </div>
          {hints.length > 0 && (
            <div className="mt-2">
              <div className="text-[10px] uppercase tracking-wider text-fg-muted font-bold mb-1">
                Gợi ý xử lý:
              </div>
              <ul className="text-xs space-y-0.5 text-fg-secondary list-disc list-inside">
                {hints.map((h, i) => (
                  <li key={i}>{h}</li>
                ))}
              </ul>
            </div>
          )}
        </div>
        <button
          onClick={onDismiss}
          className="text-fg-muted hover:text-fg-primary text-lg leading-none"
          aria-label="Đóng"
        >
          ✕
        </button>
      </div>
    </div>
  );
}
