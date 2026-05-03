import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { cn } from "@/lib/cn";

export interface SelectOption<T extends string> {
  key: T;
  label: string;
  hint?: string;
}

interface Props<T extends string> {
  value: T;
  onChange: (v: T) => void;
  options: SelectOption<T>[];
  label?: string;
  /** Bề rộng tối thiểu cho trigger button. */
  minWidth?: number;
}

/**
 * Dropdown tuỳ biến — render qua portal vào <body> với fixed position để
 * KHÔNG bị cắt bởi parent có `overflow: hidden`. Tự xác định mở lên/xuống
 * tuỳ theo còn space nào.
 */
export function Select<T extends string>({
  value,
  onChange,
  options,
  label,
  minWidth = 140,
}: Props<T>) {
  const [open, setOpen] = useState(false);
  const buttonRef = useRef<HTMLButtonElement>(null);
  const popupRef = useRef<HTMLDivElement>(null);
  const [pos, setPos] = useState<{
    top: number;
    left: number;
    width: number;
    placement: "below" | "above";
  } | null>(null);

  const current = options.find((o) => o.key === value) ?? options[0];

  // Tính vị trí pop-up khi mở.
  useLayoutEffect(() => {
    if (!open || !buttonRef.current) return;
    const update = () => {
      const rect = buttonRef.current!.getBoundingClientRect();
      const POPUP_MAX_H = Math.min(280, window.innerHeight - 24);
      const spaceBelow = window.innerHeight - rect.bottom;
      const spaceAbove = rect.top;
      const placement: "below" | "above" =
        spaceBelow >= POPUP_MAX_H || spaceBelow >= spaceAbove ? "below" : "above";
      const top =
        placement === "below"
          ? rect.bottom + 4
          : Math.max(8, rect.top - POPUP_MAX_H - 4);
      // Clamp left để không tràn phải.
      const minWidthPx = Math.max(rect.width, 220);
      const maxRight = window.innerWidth - 8;
      let left = rect.left;
      if (left + minWidthPx > maxRight) {
        left = Math.max(8, maxRight - minWidthPx);
      }
      setPos({ top, left, width: minWidthPx, placement });
    };
    update();
    // Reposition khi scroll/resize.
    window.addEventListener("scroll", update, true);
    window.addEventListener("resize", update);
    return () => {
      window.removeEventListener("scroll", update, true);
      window.removeEventListener("resize", update);
    };
  }, [open]);

  // Click outside / Esc để close.
  useEffect(() => {
    if (!open) return;
    const onClick = (e: MouseEvent) => {
      const target = e.target as Node;
      if (
        buttonRef.current?.contains(target) ||
        popupRef.current?.contains(target)
      ) {
        return;
      }
      setOpen(false);
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setOpen(false);
        buttonRef.current?.focus();
      }
    };
    document.addEventListener("mousedown", onClick);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("mousedown", onClick);
      document.removeEventListener("keydown", onKey);
    };
  }, [open]);

  return (
    <div className="inline-flex items-center gap-1.5 text-xs">
      {label && (
        <span className="text-fg-muted font-medium shrink-0">{label}:</span>
      )}
      <button
        ref={buttonRef}
        onClick={() => setOpen((v) => !v)}
        className={cn(
          "px-2.5 py-1.5 rounded-lg border bg-bg-main text-sm flex items-center gap-1.5",
          "hover:border-accent/50 transition-colors",
          open ? "border-accent" : "border-border"
        )}
        style={{ minWidth }}
        aria-haspopup="listbox"
        aria-expanded={open}
      >
        <span className="truncate flex-1 text-left">{current?.label ?? "—"}</span>
        <span
          className={cn(
            "text-[10px] text-fg-muted transition-transform shrink-0",
            open && "rotate-180"
          )}
        >
          ▼
        </span>
      </button>

      {open && pos &&
        createPortal(
          <div
            ref={popupRef}
            className="rounded-lg border border-border bg-bg-card shadow-xl overflow-hidden animate-fade-in"
            style={{
              position: "fixed",
              top: pos.top,
              left: pos.left,
              minWidth: pos.width,
              maxWidth: Math.min(420, window.innerWidth - 16),
              zIndex: 1000,
            }}
            role="listbox"
          >
            <div className="max-h-[280px] overflow-auto py-1">
              {options.map((o) => {
                const active = o.key === value;
                return (
                  <button
                    key={o.key}
                    onClick={() => {
                      onChange(o.key);
                      setOpen(false);
                      buttonRef.current?.focus();
                    }}
                    className={cn(
                      "w-full px-3 py-1.5 text-left text-sm flex items-center gap-2 transition-colors",
                      active
                        ? "bg-accent/10 text-accent font-semibold"
                        : "hover:bg-bg-hover"
                    )}
                    role="option"
                    aria-selected={active}
                  >
                    <span
                      className={cn(
                        "w-3 text-center text-xs shrink-0",
                        active ? "text-accent" : "text-transparent"
                      )}
                    >
                      ✓
                    </span>
                    <span className="flex-1 truncate">{o.label}</span>
                  </button>
                );
              })}
            </div>
          </div>,
          document.body
        )}
    </div>
  );
}
