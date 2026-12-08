# 100k / 1m pointer interaction and selection QA — 2026-12-07

## Handoff

- **Task / owner:** Exercise actual chart pointer interactions at scale, isolate slow selection work, and fix avoidable UI-thread scans / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source baseline:** `0f0ccebf87b6e32d7e7af3e44655e6680c7f5eff` (candidate moves selected overview regrouping to a worker).
- **Changed product paths:** `src/main.rs`, `README.md`, and this report plus the latest trace artifact.
- **Fixture:** Deterministic fictional chart; 100,000 entities and 1,000,000 relationships. Same generated fixture as the earlier 100k/1m reports.

## Failure found and fixes

The first full-scale pointer run exposed a misleading stale-cache issue in the test helper: after pan/zoom it accepted any nonempty geometry cache, including one for the previous transform. The helper now waits for cached geometry matching the active pan and zoom.

The release interaction run then exposed avoidable work during selection. The collapsed Linked Entities panel built its complete neighbor table by scanning all relationship records even when the section was closed. A phase trace recorded up to 59.1 ms in Chart Analysis and 47.9 ms in the Chart canvas during the selected interaction. The panel now defers that work until the analyst opens “LINKED ENTITIES · expand to load”; once open, results are cached and the count is displayed.

Dense chart hit-testing now uses sorted, cached marker representatives when the current overview is available, rather than scanning all entities for every compact-marker pointer check. A single selected entity stays in the condensed overview, with that entity painted individually.

A follow-up code-path review found a second eager neighbor scan in the selected-item inspector. It also ran while its Linked Entities section was collapsed, rebuilding all neighbors and their relationship indices on each selected-item render. That scan is now deferred until the inspector section is expanded and its rows are cached by chart, graph revision, and selected entity. The 10k / 100k selected-hub test verifies both collapsed panels stay unloaded and both load the expected 9,999 neighbors / 100,000 relationship references on expansion.

The next trace isolated the remaining selection spike: changing the individually painted entity synchronously regrouped all visible nodes into dense screen-space markers. The selected-state grouping now runs on a cancellable worker, reuses the prior overview while it runs, and replaces that overview when the worker result matches the current chart, graph revision, transform cache, selection, and focus group. The worker checks cancellation while scanning. The full-scale pointer test waits for the selected overview result and verifies it eventually condenses the chart.

## Current-head acceptance

| Check | Result | Evidence |
|---|---|---|
| Full optimized Rust suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline` — exit 0, 201 passed, 0 failed, 8 ignored. |
| Selected hub, 10k entities / 100k links | **PASS** | `selected_hub_panel_handles_hundred_thousand_records_and_pages_all_neighbors` verifies both collapsed sections leave their row caches empty, each expansion loads 9,999 unique neighbors / 100,000 relationship references, and stable repaints reuse the caches. |
| Real pointer pan, zoom, and entity selection, 100k / 1m | **PASS** | Ignored optimized acceptance `large_chart_pointer_pan_zoom_and_selection_remain_responsive` passed. It clicks the navigator to pan, sends a wheel event to zoom while preserving the graph coordinate under the pointer, then clicks a visible compact marker and confirms entity selection and condensed overview. |
| Optimized action update timings | **PASS; measured interaction updates below 16.7 ms** | Pan click (two UI updates) 18.596 ms total; zoom update 9.479 ms; entity press 8.304 ms; entity release 8.808 ms; selected-state settle update 12.975 ms. Each selection update and settle is below 16.7 ms; the two-update pan total is not a single frame. These are full headless app update durations, not presentation or GPU timings. |
| Chart phase trace after lazy neighbor tables and worker overview | **PASS; observed chart phases below 16.7 ms** | Across 34 measured chart frames: Analysis panel maximum 3.673 ms, canvas panel maximum 7.819 ms, chart preparation maximum 2.418 ms, entity paint maximum 0.265 ms, and chart picking 0.048 ms. Raw trace: [phase diagnostics](artifacts/CHART-POINTER-100K-1M-OVERVIEW-WORKER-20261207.jsonl), SHA-256 `85733ee5b6a1c88d45be8edf5cddfe321e6fe2ef8ef040a458c73ae56ea46bed`. |
| Native display / GPU / compositor | **NOT MEASURED** | Headless egui input and CPU only; no physical display presentation claim. |

The before/after phase timings are from separate runs and are not paired benchmarks. The selected overview worker lowered the observed canvas maximum from 17.208 ms to 7.819 ms and the settle update from 22.762 ms to 12.975 ms in these runs. This passes the 16.7 ms CPU update target for the measured pointer and settle updates, but it is not a native display presentation or GPU frame-pacing claim.

## Reproduction

```sh
ARCH_NOTEBOOK_CHART_DIAGNOSTICS=/tmp/arch-notebook-chart-pointer-after.jsonl \
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
cargo test --release --locked --offline \
  large_chart_pointer_pan_zoom_and_selection_remain_responsive \
  -- --ignored --nocapture --test-threads=1
```

Full suite:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline
```

## Remaining limits

- Expanding the linked-entity section still constructs and sorts the selected entity’s relationship rows synchronously; this is explicit, cached work and its 1m-link expansion frame has not yet been performance-budgeted.
- The large fixture is fictional. The Clinton case is unavailable in this worktree.
- Native visual/input review, actual GPU use, compositor presentation, and physical frame pacing remain open.
