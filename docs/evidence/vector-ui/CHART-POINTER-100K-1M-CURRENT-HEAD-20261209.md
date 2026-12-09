# Current-head chart pointer and million-record stress — 2026-12-09

## Handoff

- **Task / owner:** Stress pointer navigation and dense relationship expansion after chart-analysis pending-state work / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source commit:** `d243daa2edc33a4650993feae9addb675267e15f`.
- **Fixture:** Deterministic fictional 100,000-entity / 1,000,000-link chart; a separate case has 1,000,000 parallel records. No real corpus content.

## Acceptance

| Check | Result | Evidence |
|---|---|---|
| Pointer drag, navigator pan, zoom, and entity selection at 100k / 1m | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline large_chart_pointer_pan_zoom_and_selection_remain_responsive -- --ignored --nocapture --test-threads=1` — 1 passed. Drag update 7.691 ms; linked-record loading 85.597 ms over 7 progress frames, max 9.586 ms; navigator pan press/release total 15.790 ms; zoom 9.048 ms; selection press/release/settle 8.046 / 9.511 / 9.489 ms. [Raw log](artifacts/CHART-POINTER-100K-1M-CURRENT-HEAD-20261209.log), SHA-256 `3dfaf5b27a53e9177046dc32a1943eef9635e7cebeebeb7505c52c0b9a39da53`. |
| One-neighbor history for 1,000,000 parallel records | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline one_million_parallel_records_expand_without_blocking_ui -- --ignored --nocapture --test-threads=1` — 1 passed. Full history completed in 652.066 ms over 281 progress frames; maximum frame 3.415 ms; all 1,000,000 records remained represented. [Raw log](artifacts/CHART-PARALLEL-RECORDS-1M-CURRENT-HEAD-20261209.log), SHA-256 `91ce571da2107317873855a9d01722bc234c901604d3d1b1951170df1fbecfc7`. |
| Formatting / whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check`. |

## Limits

- These are headless egui update measurements and CPU-only checks. Native display presentation, compositor behavior, physical frame pacing, and GPU rendering remain unmeasured.
- Fixtures are synthetic and do not establish performance on the Clinton corpus or other real imported cases.
- The pan measurement includes press and release events; it is a gesture total, not a single-frame update.
