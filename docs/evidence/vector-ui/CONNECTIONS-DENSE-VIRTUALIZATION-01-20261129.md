# CONNECTIONS-DENSE-VIRTUALIZATION-01 — dense record workspace QA

## Handoff

- **Task / owner:** Break and repair dense Connections / Link records UI / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline source:** `ada5fb06f359730a59a82cbb242392e0b2c56f02`.
- **Candidate source:** `5054d9f8cd0a0c88a5b3cba1fc8dd9287c8a0bba`.
- **Changed product path:** `src/main.rs`.
- **Data boundary:** synthetic fixtures derived from the checked-in fictional correctness fixture; no retained Clinton case or source records were modified.

## Reproduced issues and repairs

1. **Empty search hid every connection.** The production Connections page passes parsed search terms to `link_matches_search`, which returned `false` when the search field was empty. The page therefore displayed zero records by default. Empty terms now match all records; actual non-empty terms retain normal filtering.
2. **Large Link records tables built every row.** A 10,000-record case caused the flat table to construct all rows on each frame. It now uses viewport row virtualization, fixed one-line cells, hover disclosure for full cell values, and keeps the sorted record index intact. The production test confirms fewer than 100 visible record IDs, all 10,000 records counted, and scrolling reaches record 9,999.
3. **Large Connections overviews expanded all pairs inline.** The old overview created every entity-pair row and attached an inline record grid to each collapsible pair. It now virtualizes pair summaries and opens a selected pair in Link records with a pair filter. A clear-filter action returns to the full overview. The test creates 2,000 distinct pairs and confirms only viewport rows are built, then opens a pair and verifies exactly its record is shown.

## Acceptance results

| Gate | Result | Evidence |
| --- | --- | --- |
| Empty-query production behavior | **PASS** | The 10,000-record headless Connections workspace now displays all 10,000 records when the search query is empty. Before repair, the same test rendered `0 link records`. |
| 10,000 Link records virtualization and tail access | **PASS** | `link_record_table_virtualizes_dense_import_rows_and_reaches_tail`: fewer than 100 viewport record IDs are painted; scrolling reveals `STRESS-09999`. |
| 2,000-pair Connections overview and record drilldown | **PASS** | `connections_overview_virtualizes_pairs_and_opens_pair_records`: fewer than 100 pair buttons are painted; opening a pair switches to Link records and scopes to that pair; clear-filter control is visible. |
| Full Rust suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`: 137 passed, 0 failed, 3 ignored. |
| Workspace check | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline`: exit 0. |
| Formatting and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check`: exit 0. |
| Optimized release build and version | **PASS** | `CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo build --release --locked --offline`: exit 0. `--version --json`: `0.1.0`. Binary SHA-256 `07a6c258ffd711f8b2d69725467deb0483982ee8bca763ca8743c9c3b040c85c`. |
| Retained Clinton topology regression | **PASS, bounded UI scope** | `ARCH_NOTEBOOK_CLINTON_CASE_PATH=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline clinton_case_topology -- --ignored --nocapture`: 2 passed. 2,813 entities / 6,173 records; topology remains 48 groups, 47 pairs, 1,315 represented records, crossings 23→3. Production topology-visible/hidden frame-build medians were 64.03/56.47 ms; CPU tessellation medians 3.25/2.15 ms. This excludes topology computation, GPU, compositor, physical input latency, and FPS. The case was read only. |
| Native interaction and GPU presentation | **BLOCKED / NOT MEASURED** | This session still cannot open X11 and has no `/dev/dri` or `/dev/kfd`. Headless UI acceptance does not substitute for physical interaction or GPU presentation. |

The first release build attempt on `/tmp` failed with `ENOSPC`; only its partial generated release directory was removed. The final optimized build passed in the existing home cache on a filesystem with available capacity. No incomplete build is presented as a pass.

## Reproduction

```sh
cargo fmt --all -- --check
git diff --check
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline
ARCH_NOTEBOOK_CLINTON_CASE_PATH=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json \
  CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline \
  clinton_case_topology -- --ignored --nocapture
CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target \
  cargo build --release --locked --offline
```

## Handoff status

Dense Connections/Link records empty-query behavior, pair drilldown, and viewport virtualization: **PASS** within tested scope. Clinton SQL/Qwen evidence is unchanged; see the [Clinton/Qwen ledger](../sql-automation/CLINTON-CORPUS-QWEN-EVIDENCE-LEDGER-01-20261129.md). Clinton Qwen email-content inference, native input review, and GPU/compositor timing remain **OPEN/BLOCKED**.
