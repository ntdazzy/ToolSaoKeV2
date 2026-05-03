import { useThemeStore } from "@/store/theme";

export function ThemeToggle() {
  const { theme, toggle } = useThemeStore();
  const isDark = theme === "dark";
  return (
    <button
      onClick={toggle}
      className="px-3 py-1.5 rounded-lg text-xs font-medium border border-border hover:bg-bg-hover transition-colors flex items-center gap-1.5"
      aria-label="Chuyển dark/light mode"
      title={isDark ? "Chuyển sang Light" : "Chuyển sang Dark"}
    >
      <span className="text-base leading-none">{isDark ? "☀" : "☾"}</span>
      <span>{isDark ? "Light" : "Dark"}</span>
    </button>
  );
}
