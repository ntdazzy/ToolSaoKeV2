import { useEffect, useRef, useState } from "react";
import { StartupPage } from "@/pages/StartupPage";
import { ResultsPage } from "@/pages/ResultsPage";
import { ThemeToggle } from "@/components/ThemeToggle";
import { Toast } from "@/components/Toast";
import { useScanStore } from "@/store/scan";
import { useThemeStore } from "@/store/theme";
import { formatScannedAt } from "@/lib/format";
import { logger } from "@/lib/tauri";

export default function App() {
  const result = useScanStore((s) => s.result);
  const theme = useThemeStore((s) => s.theme);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
  }, [theme]);

  // FIX: HMR safety — Zustand store persist qua hot-reload nên `loading=true` từ
  // session trước có thể kẹt lại làm overlay cover màn hình → không click được gì.
  // Reset mọi transient state lúc app mount.
  useEffect(() => {
    const s = useScanStore.getState();
    if (s.loading) {
      logger.warn("App mount: phát hiện loading=true bị kẹt, force reset");
      useScanStore.setState({ loading: false });
    }
  }, []);

  // FIX: Global Escape twice trong 700ms = "panic exit" — clear toàn bộ overlay
  // dù ở page nào. Phòng case state bị kẹt mà các Esc handler khác không bắt được.
  const lastEscRef = useRef(0);
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      const now = Date.now();
      if (now - lastEscRef.current < 700) {
        // Panic exit: force-clear loading + toast + dispatch event để dialog tự đóng.
        const s = useScanStore.getState();
        const reasons: string[] = [];
        if (s.loading) {
          useScanStore.setState({ loading: false });
          reasons.push("loading");
        }
        if (s.toast) {
          useScanStore.setState({ toast: null });
          reasons.push("toast");
        }
        // Dispatch custom event — các dialog có listener sẽ tự đóng
        window.dispatchEvent(new CustomEvent("bsr:panic-close-dialogs"));
        if (reasons.length > 0) {
          logger.warn("Double-Esc panic exit", { cleared: reasons });
        }
        lastEscRef.current = 0;
      } else {
        lastEscRef.current = now;
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  return (
    <div className="min-h-screen flex flex-col bg-bg-main text-fg-primary">
      <header className="flex items-center justify-between px-6 py-3 border-b border-border bg-bg-card/60 backdrop-blur">
        <div className="flex items-center gap-3">
          <div className="w-9 h-9 rounded-xl bg-accent text-accent-fg flex items-center justify-center font-bold text-base shadow-sm">
            BSR
          </div>
          <h1 className="text-base font-semibold leading-tight">
            Tool đối soát giao dịch
          </h1>
          {result && <LastScanInfo scannedAt={result.scanned_at} />}
        </div>
        <div className="flex items-center gap-3">
          {result && (
            <button
              onClick={() => useScanStore.getState().reset()}
              className="px-3 py-1.5 rounded-lg text-xs font-medium border border-border hover:bg-bg-hover transition-colors"
              title="Quay về màn hình chọn file để dò lại"
            >
              ← Dò lại
            </button>
          )}
          <ThemeToggle />
        </div>
      </header>

      <main className="flex-1 overflow-hidden relative">
        <div
          key={result ? "results" : "startup"}
          className="absolute inset-0 animate-scale-in"
        >
          {result ? <ResultsPage /> : <StartupPage />}
        </div>
      </main>

      <Toast />
    </div>
  );
}

function LastScanInfo({ scannedAt }: { scannedAt: string }) {
  // Tự update mỗi 30s để "X phút trước" luôn fresh
  const [, setTick] = useState(0);
  useEffect(() => {
    const id = setInterval(() => setTick((n) => n + 1), 30_000);
    return () => clearInterval(id);
  }, []);
  const ago = relativeTime(scannedAt);
  return (
    <div className="hidden md:flex items-center gap-1.5 ml-3 px-2.5 py-1 rounded-lg bg-bg-subtle border border-border text-[11px] text-fg-muted">
      <span aria-hidden>🕒</span>
      <span>Dò lúc {formatScannedAt(scannedAt)}</span>
      <span className="text-border">·</span>
      <span className="text-fg-secondary font-medium">{ago}</span>
    </div>
  );
}

function relativeTime(iso: string): string {
  const t = new Date(iso).getTime();
  if (isNaN(t)) return "";
  const diff = Date.now() - t;
  const sec = Math.round(diff / 1000);
  if (sec < 30) return "vừa xong";
  if (sec < 60) return `${sec}s trước`;
  const min = Math.round(sec / 60);
  if (min < 60) return `${min} phút trước`;
  const hr = Math.round(min / 60);
  if (hr < 24) return `${hr} giờ trước`;
  const day = Math.round(hr / 24);
  return `${day} ngày trước`;
}
