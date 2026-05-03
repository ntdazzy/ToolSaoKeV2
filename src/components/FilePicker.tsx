import { open } from "@tauri-apps/plugin-dialog";
import { useState } from "react";
import { detectFileKind } from "@/lib/tauri";
import { cn } from "@/lib/cn";
import { fileBaseName } from "@/lib/format";
import type { FileKind } from "@/types/models";

interface Props {
  label: string;
  expectedKind: "system" | "bank";
  hint: string;
  value: string | null;
  onChange: (path: string | null) => void;
  onWarn?: (msg: string) => void;
}

export function FilePicker({
  label,
  expectedKind,
  hint,
  value,
  onChange,
  onWarn,
}: Props) {
  const [validating, setValidating] = useState(false);
  const [kind, setKind] = useState<FileKind | null>(null);

  async function pick() {
    // Defensive: nếu lần trước stuck validating=true, force false trước khi
    // thử lại — tránh button bị disable mãi.
    setValidating(false);
    let selected: string | string[] | null;
    try {
      selected = await open({
        multiple: false,
        filters: [
          {
            name: "Excel",
            extensions: ["xls", "xlsx", "xlsm"],
          },
        ],
      });
    } catch (e) {
      onWarn?.(`Không mở được hộp thoại chọn file: ${e}`);
      return;
    }
    if (typeof selected !== "string" || !selected) return;
    setValidating(true);
    try {
      const detected = await detectFileKind(selected);
      setKind(detected);
      if (detected === "unknown") {
        onWarn?.(`Không nhận diện được loại file: ${fileBaseName(selected)}`);
        return;
      }
      if (detected !== expectedKind) {
        onWarn?.(
          `File "${fileBaseName(selected)}" được nhận là ${detected === "system" ? "hệ thống" : "sao kê"}, không phải ${expectedKind === "system" ? "hệ thống" : "sao kê"}.`
        );
        return;
      }
      onChange(selected);
    } catch (e) {
      onWarn?.(`Lỗi đọc file: ${e}`);
    } finally {
      setValidating(false);
    }
  }

  function clear() {
    onChange(null);
    setKind(null);
  }

  const hasFile = !!value;
  const ok = hasFile && kind === expectedKind;

  return (
    <div
      className={cn(
        "rounded-2xl p-5 border-2 transition-all bg-bg-card shadow-sm",
        ok
          ? "border-chip-matched-fg/40 bg-chip-matched/30"
          : hasFile
          ? "border-chip-review-fg/40 bg-chip-review/20"
          : "border-dashed border-border hover:border-accent/60 hover:bg-bg-hover/40"
      )}
    >
      <div className="flex items-start justify-between mb-3">
        <div>
          <div className="text-xs uppercase tracking-wider text-fg-muted font-semibold mb-1">
            {label}
          </div>
          <div className="text-xs text-fg-secondary">{hint}</div>
        </div>
        {ok && (
          <span className="text-xs px-2 py-0.5 rounded-full bg-chip-matched text-chip-matched-fg font-medium">
            ✓ Đúng định dạng
          </span>
        )}
      </div>

      {hasFile ? (
        <div className="flex items-center gap-2">
          <div className="flex-1 truncate text-sm font-medium" title={value!}>
            {fileBaseName(value!)}
          </div>
          <button
            onClick={pick}
            className="px-3 py-1.5 rounded-lg text-xs font-medium border border-border hover:bg-bg-hover"
          >
            Thay
          </button>
          <button
            onClick={clear}
            className="px-3 py-1.5 rounded-lg text-xs font-medium border border-border hover:bg-bg-hover"
          >
            Xoá
          </button>
        </div>
      ) : (
        <button
          onClick={pick}
          disabled={validating}
          className="w-full py-3 rounded-xl bg-accent text-accent-fg text-sm font-medium hover:opacity-90 disabled:opacity-60"
        >
          {validating ? "Đang kiểm tra…" : "Chọn file Excel"}
        </button>
      )}
    </div>
  );
}
