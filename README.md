# ToolSaoKe v2.0

Tool đối soát giao dịch giữa **file hệ thống nội bộ (.xls)** và **sao kê Techcombank (.xlsx)** — viết lại từ ToolSaoKe v1.0 (Python + PySide6) sang **Tauri 2 + Rust + React + TypeScript** để được:

- Bundle ~10-15 MB (so với ~150 MB của Electron, ~100 MB của PyInstaller)
- Engine matching nhanh hơn 5-10× nhờ Rust native + bitmask DP
- Dark Mode + Light Mode hiện đại
- Cross-platform: Windows (`.exe` + `.msi`) và macOS (`.app` + `.dmg`)
- Chạy hoàn toàn offline, không cần internet, không cần cài Chrome/Edge

## Stack

| Layer | Tech |
|---|---|
| Frontend | React 18 + TypeScript + Vite + Tailwind CSS + Zustand + TanStack Table/Virtual |
| Backend (in-process) | Rust + Tauri 2 + calamine (Excel) + rusqlite (SQLite) + rust_xlsxwriter |
| IPC | Tauri commands (serde JSON) |

## Cấu trúc thư mục

```
ToolSaoKev2.0/
├── src-tauri/                    # Rust backend
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── icons/                    # icons cho bundle
│   └── src/
│       ├── main.rs               # entry point
│       ├── lib.rs                # Tauri builder, plugin registration
│       ├── commands.rs           # IPC commands
│       ├── models.rs             # SystemTransaction, BankTransaction, ...
│       ├── normalize/            # parsing helpers (text, amount, date, reference)
│       ├── excel/                # loader cho .xls + .xlsx (calamine)
│       ├── reconcile/            # engine 7 cycle
│       │   ├── score.rs          # _score_pair (fix D.7)
│       │   ├── pairing.rs        # optimal pairing (bitmask DP)
│       │   ├── status.rs         # _resolve_status (fix D.1)
│       │   ├── tax_aggregate.rs  # cycle 4
│       │   ├── composite_split.rs # cycle 5 (fix D.5: subset-sum DP)
│       │   └── review_group.rs   # cycle 7 (fix D.2: weak-key fallback)
│       ├── history/              # SQLite history
│       └── export/               # Excel export
├── src/                          # React frontend
│   ├── main.tsx, App.tsx
│   ├── pages/                    # StartupPage, ResultsPage
│   ├── components/               # FilePicker, MetadataCard, SummaryChips,
│   │                             # FilterToolbar, TransactionGrid, PairDialog,
│   │                             # HistoryDialog, LoadingOverlay, Toast, ThemeToggle
│   ├── store/                    # Zustand: theme, scan, filter
│   ├── lib/                      # tauri.ts (invoke wrappers), filter.ts, format.ts, cn.ts
│   ├── types/models.ts           # TS types khớp Rust struct
│   └── styles/globals.css        # Tailwind + CSS variables (light/dark)
└── docs/
    ├── NGHIEP_VU_VA_QUY_TAC_DO.md   # rule nghiệp vụ (copy từ v1.0)
    └── ARCHITECTURE.md              # IPC contract + cycle pipeline
```

## Yêu cầu cài đặt (1 lần)

- **Node.js** ≥ 20 + **pnpm** ≥ 10 (`corepack enable pnpm`)
- **Rust** stable ≥ 1.77 (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`)
- **Windows**: cần `Microsoft C++ Build Tools` + `WebView2 Runtime` (Win10/11 đã có sẵn)
- **macOS**: cần Xcode Command Line Tools (`xcode-select --install`)
- **Linux**: cần `webkit2gtk` (xem [Tauri prereqs](https://v2.tauri.app/start/prerequisites/))

## Chạy dev

```bash
pnpm install              # cài frontend deps (1 lần)
pnpm tauri:dev            # khởi động Vite + Rust backend, hot reload
```

Cửa sổ desktop sẽ mở với devtools sẵn. Sửa code TS → Vite HMR. Sửa code Rust → tự build lại.

## Build production

```bash
pnpm tauri:build
```

Output:

- **macOS**: `src-tauri/target/release/bundle/dmg/ToolSaoKe v2.0_2.0.0_aarch64.dmg`
- **Windows** (chạy trên máy Windows): `src-tauri/target/release/bundle/msi/...msi` + `nsis/...exe`

## Test

```bash
# Unit + integration (Rust)
cd src-tauri && cargo test
# TypeScript type check
cd .. && pnpm exec tsc --noEmit
```

## Engine — 7 cycle pipeline

| # | Cycle | Status output | Fix v2.0 |
|---|---|---|---|
| 1 | **REFERENCE** — match qua mã FT/TT/LD/ST/SK/HB | `matched` | — |
| 2 | **VOUCHER_UNIQUE** — date_gap=0 + unique/mutual_closest | `matched` | — |
| 3 | **DERIVED_UNIQUE** — date từ token reference | `matched` | — |
| 4 | **TAX_AGGREGATE** — gom phí/VAT 1-n | `matched group VAT-XXXX` | — |
| 5 | **COMPOSITE_SPLIT** — 1 sao kê → N hệ thống | `matched group CMP-XXXX` | **D.5**: subset-sum DP cho N components |
| 6 | **FINAL_SCORED** — score ≥ 50, n-n bị skip | `matched`/`review` | **D.1, D.3, D.7** |
| 7 | **REVIEW_MARKING** — n-n group + weak-key fallback | `review group R-XXXX` | **D.2** |

### Bug fix v2.0 (port từ rule nghiệp vụ + báo cáo điều tra)

- **D.1** `mutual_closest` ở final + `date_gap > 3` → yêu cầu thêm `text_score >= 0.5` (giảm false positive)
- **D.2** Weak-key bipartite — cluster n-n cùng cardinality dù text yếu → vẫn gán `review_group`
- **D.3** `mutual_closest` threshold dynamic (≤3 cho cluster nhỏ, ≤1 cho cluster lớn)
- **D.5** `_component_partitions` tổng quát qua **set partition** (không hardcode 2-3 components)
- **D.6** Negative amount: chuẩn hoá `direction = sign(amount)`, `amount = abs(amount)` ở loader
- **D.7** Reference family soft boost (+10) khi prefix trùng (FT-FT, LD-LD…) dù token khác

## Quy tắc bất di bất dịch (giữ tuyệt đối)

1. **Sao kê là nguồn chuẩn** — `review > matched sai`
2. **n-n không bao giờ auto-match** — chỉ vào `review_group_id`
3. **Cùng `direction` + cùng `amount`** = điều kiện cứng (trừ tax_aggregate / composite_split)
4. **Reference token trùng** = bằng chứng mạnh nhất (+40 điểm)
5. **Ngưỡng cứng**: `MIN_SCORE=50`, `GREEN=82`, `SAFETY_GAP=12`

## IPC Commands

| Command | Input | Output |
|---|---|---|
| `detect_file_kind` | `path: string` | `"system" \| "bank" \| "unknown"` |
| `run_scan` | `system_path, bank_path: string` | `ReconciliationResult` |
| `list_history` | `limit: number` | `HistoryEntry[]` |
| `export_grid` | `headers, rows, output_path, highlight_unmatched, sheet_name` | `void` |

Tất cả command chạy off-main-thread qua `tauri::async_runtime::spawn_blocking` để UI không bị block.

## Phân khác biệt so với ToolSaoKe v1.0

| | v1.0 (PySide6) | v2.0 (Tauri + Rust) |
|---|---|---|
| Bundle | ~100 MB (PyInstaller) | ~12 MB |
| RAM | 200-400 MB | 80-150 MB |
| Engine 1.5M cặp | 10-15s | 2-3s (kỳ vọng) |
| Excel reader | xlrd + openpyxl (2 lib) | calamine (1 lib, native) |
| UI | QSS + Fusion style | Tailwind + CSS variables, dark/light |
| i18n | 3 ngôn ngữ (Vi/En/Zh) | Chỉ tiếng Việt (đã chốt với chủ dự án) |
| Test | unittest (Python) | cargo test + integration |

## Tham chiếu

- [Tauri 2 docs](https://v2.tauri.app/)
- [calamine](https://docs.rs/calamine)
- [rust_xlsxwriter](https://docs.rs/rust_xlsxwriter)
- [TanStack Table](https://tanstack.com/table)
- [TanStack Virtual](https://tanstack.com/virtual)

## License

Internal use only.
