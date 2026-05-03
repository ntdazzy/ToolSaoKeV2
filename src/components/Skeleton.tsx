import { cn } from "@/lib/cn";

interface Props {
  className?: string;
  rows?: number;
}

export function Skeleton({ className }: Props) {
  return <div className={cn("skeleton", className)} />;
}

export function GridSkeleton({ rows = 14 }: { rows?: number }) {
  return (
    <div className="bg-bg-card rounded-xl border border-border overflow-hidden h-full flex flex-col">
      <div className="border-b border-border bg-bg-subtle px-3 py-2 flex items-center gap-2">
        <Skeleton className="h-4 w-24" />
        <div className="ml-auto">
          <Skeleton className="h-4 w-32" />
        </div>
      </div>
      <div className="border-b border-border bg-bg-subtle px-3 py-2.5 flex gap-3">
        {Array.from({ length: 7 }).map((_, i) => (
          <Skeleton key={i} className="h-3 flex-1" />
        ))}
      </div>
      <div className="flex-1 overflow-hidden flex flex-col gap-1.5 p-2">
        {Array.from({ length: rows }).map((_, i) => (
          <div key={i} className="flex gap-3 py-1">
            <Skeleton className="h-4 w-12" />
            {Array.from({ length: 6 }).map((_, j) => (
              <Skeleton key={j} className="h-4 flex-1" />
            ))}
            <Skeleton className="h-4 w-20" />
          </div>
        ))}
      </div>
    </div>
  );
}
