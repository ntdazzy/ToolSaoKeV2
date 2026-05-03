import { useTransition } from "react";
import { useFilterStore } from "@/store/filter";
import { cn } from "@/lib/cn";
import type { ReconciliationSummary, StatusFilter } from "@/types/models";

interface Props {
  summary: ReconciliationSummary;
  side: "system" | "bank";
}

export function SummaryChips({ summary, side }: Props) {
  const status = useFilterStore((s) => s.status);
  const setStatus = useFilterStore((s) => s.setStatus);
  const [isPending, startStatusTransition] = useTransition();

  const switchStatus = (next: StatusFilter) => {
    if (next === status) return;
    startStatusTransition(() => setStatus(next));
  };

  const total = side === "system" ? summary.total_system : summary.total_bank;
  const matched = side === "system" ? summary.matched_system : summary.matched_bank;
  const review = side === "system" ? summary.review_system : summary.review_bank;
  const unmatched = side === "system" ? summary.unmatched_system : summary.unmatched_bank;

  const items: {
    key: StatusFilter;
    label: string;
    value: number;
    icon: string;
    cls: string;
  }[] = [
    {
      key: "all",
      label: "Tất cả",
      value: total,
      icon: "∑",
      cls: "bg-bg-subtle text-fg-secondary border-border",
    },
    {
      key: "matched",
      label: "Khớp",
      value: matched,
      icon: "✓",
      cls: "bg-chip-matched text-chip-matched-fg border-chip-matched-fg/30",
    },
    {
      key: "review",
      label: "Cần kiểm tra",
      value: review,
      icon: "⚠",
      cls: "bg-chip-review text-chip-review-fg border-chip-review-fg/30",
    },
    {
      key: "unmatched",
      label: "Chưa khớp",
      value: unmatched,
      icon: "✗",
      cls: "bg-chip-unmatched text-chip-unmatched-fg border-chip-unmatched-fg/30",
    },
  ];

  return (
    <div
      className={cn(
        "flex flex-wrap gap-2 transition-opacity",
        isPending && "opacity-70"
      )}
    >
      {items.map((it) => {
        const active = status === it.key || (it.key === "matched" && status.startsWith("matched"));
        const loadingThis = isPending && status !== it.key;
        return (
          <button
            key={it.key}
            onClick={() => switchStatus(it.key)}
            disabled={isPending}
            className={cn(
              "px-3 py-1.5 rounded-full text-xs font-semibold border transition-all flex items-center gap-1.5",
              it.cls,
              active && "ring-2 ring-accent ring-offset-2 ring-offset-bg-main",
              !active && !isPending && "hover:scale-[1.02]",
              isPending && "cursor-wait"
            )}
          >
            {loadingThis ? (
              <span className="w-2.5 h-2.5 border-2 border-current border-t-transparent rounded-full animate-spin" />
            ) : (
              <span aria-hidden className="text-[11px]">{it.icon}</span>
            )}
            <span>{it.label}:</span>
            <span className="tabular-nums">{it.value.toLocaleString("vi-VN")}</span>
          </button>
        );
      })}
    </div>
  );
}
