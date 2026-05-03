import { create } from "zustand";
import type { ReconciliationResult } from "@/types/models";

interface ScanState {
  systemPath: string | null;
  bankPath: string | null;
  loading: boolean;
  error: string | null;
  result: ReconciliationResult | null;
  toast: { kind: "info" | "error" | "success"; text: string } | null;

  setSystemPath: (p: string | null) => void;
  setBankPath: (p: string | null) => void;
  setLoading: (b: boolean) => void;
  setError: (e: string | null) => void;
  setResult: (r: ReconciliationResult | null) => void;
  setToast: (t: ScanState["toast"]) => void;
  reset: () => void;
}

export const useScanStore = create<ScanState>((set) => ({
  systemPath: null,
  bankPath: null,
  loading: false,
  error: null,
  result: null,
  toast: null,
  setSystemPath: (p) => set({ systemPath: p }),
  setBankPath: (p) => set({ bankPath: p }),
  setLoading: (b) => set({ loading: b }),
  setError: (e) => set({ error: e }),
  setResult: (r) => set({ result: r }),
  setToast: (t) => set({ toast: t }),
  reset: () =>
    set({
      systemPath: null,
      bankPath: null,
      loading: false,
      error: null,
      result: null,
      toast: null,
    }),
}));
