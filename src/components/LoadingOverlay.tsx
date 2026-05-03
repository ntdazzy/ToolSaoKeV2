import { useEffect, useState } from "react";
import { useScanStore } from "@/store/scan";
import { logger } from "@/lib/tauri";

const STAGES = [
  "Đọc file Excel hệ thống & sao kê…",
  "Bước 1: Đối chiếu qua mã tham chiếu (FT/LD/ST/SK/HB/TT)…",
  "Bước 2-3: Đối chiếu qua ngày phiếu + ngày trong mã tham chiếu…",
  "Bước 4: Gom phí + VAT (1 dòng hệ thống ↔ nhiều dòng sao kê)…",
  "Bước 5: Tách 1 sao kê thành nhiều bút toán hệ thống (nợ + phí + VAT)…",
  "Bước 6: Chấm điểm vòng cuối, ngưỡng tối thiểu 50/100…",
  "Bước 7: Đánh dấu các cụm cần kiểm tra (nhiều dòng ↔ nhiều dòng)…",
  "Đang lưu vào lịch sử…",
];

export function LoadingOverlay() {
  const [stage, setStage] = useState(0);
  const [elapsed, setElapsed] = useState(0);

  useEffect(() => {
    const id = setInterval(() => {
      setStage((s) => (s + 1) % STAGES.length);
    }, 700);
    return () => clearInterval(id);
  }, []);

  useEffect(() => {
    const id = setInterval(() => {
      setElapsed((e) => e + 1);
    }, 1000);
    return () => clearInterval(id);
  }, []);

  // Sau 5s: hiện nút huỷ để user thoát nếu scan treo.
  const showCancel = elapsed >= 5;
  // Sau 30s: nghi ngờ kẹt → cảnh báo rõ ràng + huỷ tự nổi bật.
  const looksStuck = elapsed >= 30;

  function handleCancel() {
    logger.warn("User cancelled scan via LoadingOverlay button", { elapsed });
    useScanStore.setState({ loading: false });
    useScanStore.getState().setToast({
      kind: "info",
      text: "Đã huỷ chờ. Lưu ý: tiến trình dò ở backend có thể vẫn đang chạy.",
    });
  }

  return (
    <div className="fixed inset-0 z-40 flex items-center justify-center bg-black/40 backdrop-blur-sm animate-fade-in">
      <div className="bg-bg-card rounded-2xl p-8 shadow-lg border border-border flex flex-col items-center gap-4 min-w-[400px] max-w-md animate-scale-in">
        <div className="relative w-14 h-14">
          <div className="absolute inset-0 border-4 border-accent/20 rounded-full" />
          <div className="absolute inset-0 border-4 border-transparent border-t-accent rounded-full animate-spin" />
          <div className="absolute inset-0 flex items-center justify-center text-[10px] font-bold text-accent tabular-nums">
            {stage + 1}/{STAGES.length}
          </div>
        </div>
        <div className="text-center min-h-[40px]">
          <div className="text-sm font-semibold mb-1">Đang dò giao dịch…</div>
          <div className="text-xs text-fg-muted animate-fade-in" key={stage}>
            {STAGES[stage]}
          </div>
        </div>
        <div className="w-full h-1 bg-bg-subtle rounded-full overflow-hidden">
          <div
            className="h-full bg-accent transition-all duration-500 ease-out"
            style={{ width: `${((stage + 1) / STAGES.length) * 100}%` }}
          />
        </div>
        <div className="text-[10px] text-fg-muted tabular-nums">
          Đã chờ {elapsed}s
        </div>

        {looksStuck && (
          <div className="text-[11px] text-chip-review-fg bg-chip-review/30 border border-chip-review-fg/40 rounded-lg px-3 py-2 text-center">
            ⚠ Quá trình kéo dài bất thường. Có thể đã bị kẹt — bấm Huỷ để
            khôi phục giao diện.
          </div>
        )}

        {showCancel && (
          <button
            onClick={handleCancel}
            className={
              looksStuck
                ? "px-4 py-1.5 rounded-lg text-xs font-semibold bg-chip-unmatched-fg text-white hover:opacity-90"
                : "px-3 py-1 rounded-lg text-[11px] font-medium border border-border text-fg-secondary hover:bg-bg-hover"
            }
            title="Huỷ chờ và quay lại màn hình chọn file (Esc-Esc cũng được)"
          >
            Huỷ chờ {looksStuck && "(khôi phục giao diện)"}
          </button>
        )}
      </div>
    </div>
  );
}
