import { useEffect } from "react";
import { useScanStore } from "@/store/scan";
import { cn } from "@/lib/cn";

export function Toast() {
  const toast = useScanStore((s) => s.toast);
  const setToast = useScanStore((s) => s.setToast);

  useEffect(() => {
    if (!toast) return;
    const t = setTimeout(() => setToast(null), 4500);
    return () => clearTimeout(t);
  }, [toast, setToast]);

  if (!toast) return null;
  return (
    <div className="fixed bottom-6 right-6 z-50 animate-slide-in">
      <div
        className={cn(
          "px-4 py-3 rounded-xl shadow-lg text-sm font-medium border flex items-center gap-2",
          toast.kind === "error"
            ? "bg-chip-unmatched text-chip-unmatched-fg border-chip-unmatched-fg/30"
            : toast.kind === "success"
            ? "bg-chip-matched text-chip-matched-fg border-chip-matched-fg/30"
            : "bg-bg-card text-fg-primary border-border"
        )}
      >
        {toast.text}
      </div>
    </div>
  );
}
