# Architecture — ToolSaoKe v2.0

## High-level

```
┌──────────────────────────────────────────┐
│  React + TypeScript (Vite bundle)        │  Frontend
│  ─ Pages: Startup / Results              │
│  ─ Stores: theme / scan / filter         │
│  ─ Components: Grid (TanStack Virtual),  │
│    FilePicker, Dialogs, Toolbar          │
└──────────────────────────────────────────┘
              │  invoke('cmd', args)
              │  (serde JSON IPC)
              ▼
┌──────────────────────────────────────────┐
│  Rust backend (Tauri 2 lib)              │  Backend
│  ─ commands::detect_file_kind            │
│  ─ commands::run_scan ───┐               │
│  ─ commands::list_history│               │
│  ─ commands::export_grid │               │
│                          ▼               │
│           reconcile::run()               │
│             ├─ excel::load_system  (calamine .xls)
│             ├─ excel::load_bank    (calamine .xlsx)
│             └─ run_matching_cycles                │
│                  ├─ Cycle 1: reference            │
│                  ├─ Cycle 2: voucher_unique       │
│                  ├─ Cycle 3: derived_unique       │
│                  ├─ Cycle 4: tax_aggregate        │
│                  ├─ Cycle 5: composite_split      │
│                  ├─ Cycle 6: final_scored         │
│                  └─ Cycle 7: review_marking       │
└──────────────────────────────────────────┘
              │
              ▼
┌──────────────────────────────────────────┐
│  SQLite (~/Library/Application Support/...) │
│  reconciliation_history (lịch sử dò)        │
└──────────────────────────────────────────┘
```

## IPC contract

Frontend gọi Rust qua `invoke('command_name', argsObj)`. Tauri dùng serde để serialize/deserialize qua JSON. Tất cả command return `Result<T, String>` ở Rust → `Promise<T>` ở TS (throw nếu Err).

### `run_scan`

```ts
// FE
import { invoke } from "@tauri-apps/api/core";
const result: ReconciliationResult = await invoke("run_scan", {
  systemPath: "/path/to/Hệ Thống.xls",
  bankPath: "/path/to/TRANSACTION_HISTORY__xxx.xlsx",
});
```

```rust
// BE
#[tauri::command]
pub async fn run_scan(
    system_path: String,
    bank_path: String,
    store: State<'_, HistoryStore>,
) -> Result<ReconciliationResult, String> { ... }
```

Tauri tự convert camelCase ↔ snake_case (FE truyền `systemPath`, BE nhận `system_path`).

Engine chạy off-main-thread qua `tauri::async_runtime::spawn_blocking` để UI không bị block. Mặc dù vậy ScanWorker không cần signal/slot như Qt vì Tauri đã abstract async sang Promise.

## Data model

`ReconciliationResult` chứa:

- `system_rows: SystemTransaction[]` — mỗi row có 30+ field gồm `status`, `match_type`, `group_id`, `confidence`, `match_reason`, `matched_bank_id`, `review_bank_ids`, …
- `bank_rows: BankTransaction[]` — tương tự
- `metadata: BankMetadata` — thông tin sao kê (tên ngân hàng, MST, kỳ, số dư, …)
- `summary: ReconciliationSummary` — counters tổng

Một số field như `text_tokens`, `reference_tokens`, `reference_prefixes` (HashSet) chỉ có ở Rust — `#[serde(skip)]` để giảm payload IPC. Frontend tự suy ra prefix từ display values.

## Threading model

- **Main thread (Rust)**: Tauri event loop, webview rendering
- **Tokio thread pool**: handle async commands
- **`spawn_blocking`**: dành cho việc CPU-heavy (Excel parse, matching engine)
- **Frontend**: single-threaded JS event loop, không cần Web Worker vì compute đã ở Rust

## State management (Frontend)

Dùng Zustand 5 với 3 store độc lập:

- `useThemeStore` — `theme: 'light' | 'dark'`, persist localStorage
- `useScanStore` — `systemPath`, `bankPath`, `loading`, `result`, `toast`
- `useFilterStore` — toàn bộ filter criteria + `activeGrid: 'system' | 'bank'`

Filter dùng client-side predicate (`src/lib/filter.ts`) — không round-trip Rust.

## Performance

| Op | Target | Cách đạt |
|---|---|---|
| Scan 2000×800 | < 3s | Rust + bitmask DP, lru_cache memoize |
| Render 2000 rows | < 100ms | TanStack Virtual scroll (chỉ render rows visible) |
| Filter 2000 rows | < 50ms | useMemo + pure predicate |
| Toggle theme | < 16ms | CSS variables, không re-render |
| Bundle download | ~12 MB | Tauri bundle-only-frontend, native webview |

## Bug fixes summary

7 nhóm bug đã sửa khi port (chi tiết: `README.md` § Engine):

| Code | Vấn đề cũ | Sửa ở v2.0 |
|---|---|---|
| **D.1** | `mutual_closest` ở final stage có thể auto-match khi `date_gap > 3` | `score::resolve_status` + check `text_score >= 0.5` |
| **D.2** | Review group n-n bỏ sót khi text yếu | `review_group::apply_weak_key_review_groups` |
| **D.3** | `mutual_closest` hardcode `date_gap <= 3` | `score::build_stage_candidates` dynamic threshold |
| **D.5** | `_component_partitions` chỉ xử lý 2-3 components | `composite_split::component_partitions` set-partition tổng quát |
| **D.6** | Negative amount bị filter mất | Chuẩn hoá ở `excel::system::load_system_transactions` |
| **D.7** | Không boost khi cùng prefix family | `score::score_pair` thêm reference_prefix overlap soft boost |

## Future work

- Thêm regression test với cả 7 bộ data thật từ ToolSaoKe v1.0 (`file/202512` … `file/20260402`)
- Benchmark `cargo bench` cho `score_pair` + `optimal_pairings`
- Thêm CI matrix (Windows + macOS) để build .exe + .dmg
- Tối ưu hơn engine khi tỷ lệ matched thấp (cần phân tích thêm với data thực để tune ngưỡng)
- Đính kèm sao kê gốc khi xuất Excel (thêm sheet phụ — hiện đang stub)
