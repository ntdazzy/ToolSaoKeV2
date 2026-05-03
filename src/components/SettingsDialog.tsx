import { useState } from "react";
import { useSettingsStore } from "@/store/settings";
import { useThemeStore } from "@/store/theme";
import { BANK_COLUMNS, SYSTEM_COLUMNS } from "@/lib/columns";
import { cn } from "@/lib/cn";

interface Props {
  onClose: () => void;
  onOpenLogs?: () => void;
}

/**
 * Dialog cài đặt — chứa:
 *   - Theme (light/dark)
 *   - Visibility cột cho hệ thống / sao kê (persisted ở localStorage)
 *   - Tuỳ chọn export (kèm sao kê gốc)
 *   - Truy cập log viewer
 */
export function SettingsDialog({ onClose, onOpenLogs }: Props) {
  const theme = useThemeStore((s) => s.theme);
  const setTheme = useThemeStore((s) => s.setTheme);
  const settings = useSettingsStore();
  const [tab, setTab] = useState<"general" | "columns">("general");

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center p-6 bg-black/40 backdrop-blur-sm animate-fade-in"
      onClick={onClose}
    >
      <div
        className="bg-bg-card rounded-2xl shadow-lg border border-border w-full max-w-2xl max-h-[80vh] overflow-hidden flex flex-col animate-scale-in"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center justify-between px-5 py-3 border-b border-border bg-bg-subtle">
          <div className="flex items-center gap-2">
            <span className="text-lg">⚙</span>
            <h3 className="font-semibold text-base">Cài đặt</h3>
          </div>
          <button
            onClick={onClose}
            className="px-3 py-1.5 rounded-lg text-xs font-medium border border-border hover:bg-bg-hover"
          >
            Đóng
          </button>
        </div>

        {/* Tabs */}
        <div className="flex border-b border-border bg-bg-subtle/40">
          <TabBtn active={tab === "general"} onClick={() => setTab("general")}>
            Chung
          </TabBtn>
          <TabBtn active={tab === "columns"} onClick={() => setTab("columns")}>
            Hiển thị cột
          </TabBtn>
        </div>

        <div className="flex-1 overflow-auto p-5 space-y-4">
          {tab === "general" && (
            <>
              <Section title="Giao diện">
                <div className="flex items-center gap-2">
                  <label className="text-sm text-fg-secondary">Theme:</label>
                  <div className="rounded-lg border border-border overflow-hidden flex">
                    <ThemeBtn active={theme === "light"} onClick={() => setTheme("light")}>
                      ☀ Sáng
                    </ThemeBtn>
                    <ThemeBtn active={theme === "dark"} onClick={() => setTheme("dark")}>
                      ☾ Tối
                    </ThemeBtn>
                  </div>
                </div>
              </Section>

              <Section title="Hiển thị bảng">
                <div className="space-y-3">
                  <div>
                    <div className="text-xs text-fg-secondary font-medium mb-1.5">
                      Mật độ dòng:
                    </div>
                    <div className="rounded-lg border border-border overflow-hidden flex w-fit">
                      <DensityBtn
                        active={settings.density === "comfortable"}
                        onClick={() => settings.setDensity("comfortable")}
                      >
                        Thoáng
                      </DensityBtn>
                      <DensityBtn
                        active={settings.density === "compact"}
                        onClick={() => settings.setDensity("compact")}
                      >
                        Gọn
                      </DensityBtn>
                    </div>
                    <div className="text-xs text-fg-muted mt-1">
                      Gọn = thấy nhiều dòng/màn hình; Thoáng = dễ đọc.
                    </div>
                  </div>

                  <ToggleOption
                    checked={settings.autoFitColumns}
                    onChange={settings.setAutoFitColumns}
                    title="Tự co cột theo nội dung dữ liệu"
                    desc="Bật: cột tự co/giãn theo độ dài chữ trong dữ liệu (có giới hạn min/max). Tắt: dùng kích thước cố định."
                  />

                  <ToggleOption
                    checked={settings.pinFirstColumn}
                    onChange={settings.setPinFirstColumn}
                    title="Cố định cột # bên trái khi cuộn ngang"
                    desc="Cột số dòng luôn nhìn thấy khi cuộn qua nhiều cột (sao kê có nhiều cột — Ngày yêu cầu, Ngày giao dịch, Ngân hàng, …)."
                  />

                  <ToggleOption
                    checked={settings.hoverPreview}
                    onChange={settings.setHoverPreview}
                    title="Xem trước dòng đối ứng khi rê chuột"
                    desc="Rê chuột vào dòng đã khớp → hiện popup nhỏ chứa thông tin của dòng phía bên kia (hệ thống ↔ sao kê)."
                  />

                  <ToggleOption
                    checked={settings.splitScreen}
                    onChange={settings.setSplitScreen}
                    title="Hiển thị song song — Hệ thống + Sao kê cùng lúc"
                    desc="Phù hợp khi cần đối chiếu thủ công 2 bên cạnh nhau."
                  />
                </div>
              </Section>

              <Section title="Xuất file">
                <label className="flex items-center gap-2 cursor-pointer select-none">
                  <input
                    type="checkbox"
                    checked={settings.attachStatementOnExport}
                    onChange={(e) => settings.setAttachStatement(e.target.checked)}
                    className="accent-accent"
                  />
                  <span className="text-sm">Kèm sao kê gốc khi xuất Excel</span>
                </label>
                <div className="text-xs text-fg-muted mt-1 ml-6">
                  Khi bật: file Excel xuất ra sẽ có thêm 1 trang là bản sao kê gốc của ngân hàng.
                </div>
              </Section>

              {onOpenLogs && (
                <Section title="Nhật ký hệ thống">
                  <button
                    onClick={onOpenLogs}
                    className="px-3 py-1.5 rounded-lg text-xs font-semibold border border-border bg-bg-subtle hover:bg-bg-hover transition-colors"
                  >
                    📋 Xem nhật ký hôm nay
                  </button>
                  <div className="text-xs text-fg-muted mt-1.5">
                    Ghi lại mọi thao tác và lỗi của ứng dụng để dễ kiểm tra khi gặp sự cố.
                  </div>
                </Section>
              )}
            </>
          )}

          {tab === "columns" && (
            <>
              <Section title="Cột phía Hệ thống">
                <ColumnList
                  side="system"
                  hidden={settings.hiddenSystemCols}
                  onToggle={(id) => settings.toggleColumn("system", id)}
                  onShowAll={() => settings.showAllColumns("system")}
                />
              </Section>
              <Section title="Cột phía Sao kê">
                <ColumnList
                  side="bank"
                  hidden={settings.hiddenBankCols}
                  onToggle={(id) => settings.toggleColumn("bank", id)}
                  onShowAll={() => settings.showAllColumns("bank")}
                />
              </Section>
            </>
          )}
        </div>
      </div>
    </div>
  );
}

function TabBtn({
  active,
  onClick,
  children,
}: {
  active: boolean;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      onClick={onClick}
      className={cn(
        "px-4 py-2 text-sm font-medium transition-colors border-b-2",
        active
          ? "border-accent text-accent"
          : "border-transparent text-fg-secondary hover:text-fg-primary hover:bg-bg-hover"
      )}
    >
      {children}
    </button>
  );
}

function DensityBtn({
  active,
  onClick,
  children,
}: {
  active: boolean;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      onClick={onClick}
      className={cn(
        "px-3 py-1 text-xs transition-colors",
        active
          ? "bg-accent text-accent-fg font-semibold"
          : "bg-bg-card hover:bg-bg-hover"
      )}
    >
      {children}
    </button>
  );
}

function ToggleOption({
  checked,
  onChange,
  title,
  desc,
}: {
  checked: boolean;
  onChange: (v: boolean) => void;
  title: string;
  desc?: string;
}) {
  return (
    <div>
      <label className="flex items-center gap-2 cursor-pointer select-none">
        <input
          type="checkbox"
          checked={checked}
          onChange={(e) => onChange(e.target.checked)}
          className="accent-accent"
        />
        <span className="text-sm">{title}</span>
      </label>
      {desc && <div className="text-xs text-fg-muted mt-1 ml-6">{desc}</div>}
    </div>
  );
}

function ThemeBtn({
  active,
  onClick,
  children,
}: {
  active: boolean;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      onClick={onClick}
      className={cn(
        "px-3 py-1.5 text-sm transition-colors",
        active
          ? "bg-accent text-accent-fg font-semibold"
          : "bg-bg-card hover:bg-bg-hover"
      )}
    >
      {children}
    </button>
  );
}

function Section({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <div className="rounded-xl border border-border bg-bg-subtle/30 p-3">
      <div className="text-[10px] uppercase tracking-wider text-fg-muted font-bold mb-2">
        {title}
      </div>
      <div>{children}</div>
    </div>
  );
}

function ColumnList({
  side,
  hidden,
  onToggle,
  onShowAll,
}: {
  side: "system" | "bank";
  hidden: Set<string>;
  onToggle: (id: string) => void;
  onShowAll: () => void;
}) {
  const cols = side === "system" ? SYSTEM_COLUMNS : BANK_COLUMNS;
  const allShown = hidden.size === 0;
  return (
    <div>
      <div className="grid grid-cols-2 gap-2 mb-2">
        {cols.map((c) => {
          const visible = !hidden.has(c.id);
          return (
            <label
              key={c.id}
              className={cn(
                "flex items-center gap-2 px-2 py-1.5 rounded-md cursor-pointer transition-colors",
                visible
                  ? "bg-bg-card border border-border hover:bg-bg-hover"
                  : "bg-bg-main border border-dashed border-border opacity-60 hover:opacity-100"
              )}
            >
              <input
                type="checkbox"
                checked={visible}
                onChange={() => onToggle(c.id)}
                className="accent-accent"
              />
              <span className="text-xs flex-1 truncate">{c.label}</span>
            </label>
          );
        })}
      </div>
      {!allShown && (
        <button
          onClick={onShowAll}
          className="text-xs text-accent hover:underline"
        >
          Hiển thị tất cả cột
        </button>
      )}
    </div>
  );
}
