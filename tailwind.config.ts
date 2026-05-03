import type { Config } from "tailwindcss";

export default {
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  darkMode: ["class", '[data-theme="dark"]'],
  theme: {
    extend: {
      colors: {
        bg: {
          main: "var(--bg-main)",
          card: "var(--bg-card)",
          subtle: "var(--bg-subtle)",
          hover: "var(--bg-hover)",
          header: "var(--bg-header)",
          "header-fg": "var(--bg-header-fg)",
          "header-divider": "var(--bg-header-divider)",
        },
        fg: {
          primary: "var(--text-primary)",
          secondary: "var(--text-secondary)",
          muted: "var(--text-muted)",
        },
        border: {
          DEFAULT: "var(--border)",
          strong: "var(--border-strong)",
        },
        status: {
          matched: "var(--status-matched)",
          review: "var(--status-review)",
          unmatched: "var(--status-unmatched)",
        },
        chip: {
          matched: "var(--chip-matched)",
          "matched-fg": "var(--chip-matched-fg)",
          review: "var(--chip-review)",
          "review-fg": "var(--chip-review-fg)",
          unmatched: "var(--chip-unmatched)",
          "unmatched-fg": "var(--chip-unmatched-fg)",
        },
        accent: {
          DEFAULT: "var(--accent)",
          fg: "var(--accent-fg)",
          subtle: "var(--accent-subtle)",
        },
      },
      fontFamily: {
        sans: ['"Inter"', "system-ui", "-apple-system", "sans-serif"],
        mono: ['"JetBrains Mono"', "ui-monospace", "monospace"],
      },
      animation: {
        "fade-in": "fadeIn 180ms ease-out",
        "slide-in": "slideIn 220ms ease-out",
        "slide-up": "slideUp 260ms cubic-bezier(0.16, 1, 0.3, 1)",
        "scale-in": "scaleIn 180ms cubic-bezier(0.16, 1, 0.3, 1)",
        "shimmer": "shimmer 1.6s infinite linear",
        "progress-bar": "progressBar 1.6s infinite linear",
      },
      keyframes: {
        fadeIn: {
          "0%": { opacity: "0" },
          "100%": { opacity: "1" },
        },
        slideIn: {
          "0%": { opacity: "0", transform: "translateY(8px)" },
          "100%": { opacity: "1", transform: "translateY(0)" },
        },
        slideUp: {
          "0%": { opacity: "0", transform: "translateY(16px)" },
          "100%": { opacity: "1", transform: "translateY(0)" },
        },
        scaleIn: {
          "0%": { opacity: "0", transform: "scale(0.96)" },
          "100%": { opacity: "1", transform: "scale(1)" },
        },
        shimmer: {
          "0%": { backgroundPosition: "-200% 0" },
          "100%": { backgroundPosition: "200% 0" },
        },
        progressBar: {
          "0%": { transform: "translateX(-100%)" },
          "100%": { transform: "translateX(400%)" },
        },
      },
    },
  },
  plugins: [],
} satisfies Config;
