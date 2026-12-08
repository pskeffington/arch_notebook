# 100k / 1m pointer interaction and selection QA — 2026-12-07

## Handoff

- **Task / owner:** Exercise actual chart pointer interactions at scale, isolate slow selection work, and fix avoidable UI-thread scans / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source baseline:** `f28faf3f67c9e55b45f5a2078a490ca243a7fd37` (candidate includes the selected-item neighbor-table deferral).
- **Changed product path:** `src/main.rs`.
- **Fixture:** Deterministic fictional chart; 100,000 entities and 1,000,000 relationships. Same generated fixture as the earlier 100k/1m reports.

## Failure found and fixes

The first full-scale pointer run exposed a misleading stale-cache issue in the test helper: after pan/zoom it accepted any nonempty geometry cache, including one for the previous transform. The helper now waits for cached geometry matching the active pan and zoom.

The release interaction run then exposed avoidable work during selection. The collapsed Linked Entities panel built its complete neighbor table by scanning all relationship records even when the section was closed. A phase trace recorded up to 59.1 ms in Chart Analysis and 47.9 ms in the Chart canvas during the selected interaction. The panel now defers that work until the analyst opens “LINKED ENTITIES · expand to load”; once open, results are cached and the count is displayed.

Dense chart hit-testing now uses sorted, cached marker representatives when the current overview is available, rather than scanning all entities for every compact-marker pointer check. A single selected entity stays in the condensed overview, with that entity painted individually.

A follow-up code-path review found a second eager neighbor scan in the selected-item inspector. It also ran while its Linked Entities section was collapsed, rebuilding all neighbors and their relationship indices on each selected-item render. That scan is now deferred until the inspector section is expanded and its rows are cached by chart, graph revision, and selected entity. The 10k / 100k selected-hub test verifies both collapsed panels stay unloaded and both load the expected 9,999 neighbors / 100,000 relationship references on expansion.

## Current-head acceptance

| Check | Result | Evidence |
|---|---|---|
| Full optimized Rust suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline` — exit 0, 201 passed, 0 failed, 8 ignored. |
| Selected hub, 10k entities / 100k links | **PASS** | `selected_hub_panel_handles_hundred_thousand_records_and_pages_all_neighbors` verifies both collapsed sections leave their row caches empty, each expansion loads 9,999 unique neighbors / 100,000 relationship references, and stable repaints reuse the caches. |
| Real pointer pan, zoom, and entity selection, 100k / 1m | **PASS, interaction; frame budget not fully met** | Ignored optimized acceptance `large_chart_pointer_pan_zoom_and_selection_remain_responsive` passed. It clicks the navigator to pan, sends a wheel event to zoom while preserving the graph coordinate under the pointer, then clicks a visible compact marker and confirms entity selection and condensed overview. |
| Optimized action update timings | **MEASURED; selection path improved, settle remains over 16.7 ms** | Pan click (two UI updates) 18.740 ms total; zoom update 10.717 ms; entity press 8.580 ms; entity release 9.031 ms; selected-state settle update 22.762 ms. These are full headless app update durations, not presentation or GPU timings. |
| Chart phase trace after both lazy-load fixes | **PASS for removal of collapsed-panel neighbor scans; residual canvas work remains** | Across 35 measured chart frames: Analysis panel maximum 4.260 ms, canvas panel maximum 17.208 ms, chart preparation maximum 2.955 ms, entity paint maximum 0.238 ms, and chart picking 0.043 ms. Raw trace: [phase diagnostics](artifacts/CHART-POINTER-100K-1M-LAZY-BOTH-20261207.jsonl), SHA-256 `8b45b2ba7eabc9d4047bd86fe7bd718f01b5923cb70bdd90095ff84d02ea5ab6`. |
| Native display / GPU / compositor | **NOT MEASURED** | Headless egui input and CPU only; no physical display presentation claim. |

The before/after phase timings are from separate runs and are not paired benchmarks. The second deferral lowered the observed Analysis panel maximum from 14.394 ms to 4.260 ms in these runs. The settle update remains 22.762 ms and the canvas phase peaks at 17.208 ms, so this interaction path still does not meet a strict 16.7 ms full-app CPU update budget in every frame; this is a partial performance improvement, not a full frame-budget pass.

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
