# 100k / 1m pointer interaction and selection QA — 2026-12-07

## Handoff

- **Task / owner:** Exercise actual chart pointer interactions at scale, isolate slow selection work, and fix avoidable UI-thread scans / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source baseline:** `446410392e2b5b6d42007e9a4453c43f3a449ddb`.
- **Changed product path:** `src/main.rs`.
- **Fixture:** Deterministic fictional chart; 100,000 entities and 1,000,000 relationships. Same generated fixture as the earlier 100k/1m reports.

## Failure found and fixes

The first full-scale pointer run exposed a misleading stale-cache issue in the test helper: after pan/zoom it accepted any nonempty geometry cache, including one for the previous transform. The helper now waits for cached geometry matching the active pan and zoom.

The release interaction run then exposed avoidable work during selection. The collapsed Linked Entities panel built its complete neighbor table by scanning all relationship records even when the section was closed. A phase trace recorded up to 59.1 ms in Chart Analysis and 47.9 ms in the Chart canvas during the selected interaction. The panel now defers that work until the analyst opens “LINKED ENTITIES · expand to load”; once open, results are cached and the count is displayed.

Dense chart hit-testing now uses sorted, cached marker representatives when the current overview is available, rather than scanning all entities for every compact-marker pointer check. A single selected entity stays in the condensed overview, with that entity painted individually.

## Current-head acceptance

| Check | Result | Evidence |
|---|---|---|
| Full optimized Rust suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline` — exit 0, 201 passed, 0 failed, 8 ignored. |
| Selected hub, 10k entities / 100k links | **PASS** | `selected_hub_panel_handles_hundred_thousand_records_and_pages_all_neighbors` verifies the collapsed section does not populate the linked-row cache, expansion populates 9,999 unique neighbors / 100,000 relationship records, and stable repaints reuse the cache. |
| Real pointer pan, zoom, and entity selection, 100k / 1m | **PASS, interaction; frame budget not fully met** | Ignored optimized acceptance `large_chart_pointer_pan_zoom_and_selection_remain_responsive` passed. It clicks the navigator to pan, sends a wheel event to zoom while preserving the graph coordinate under the pointer, then clicks a visible compact marker and confirms entity selection and condensed overview. |
| Optimized action update timings | **MEASURED; selection remains over 16.7 ms** | Pan click (two UI updates) 18.821 ms total; zoom update 9.653 ms; entity press 9.971 ms; entity release 22.748 ms; selected-state settle update 35.857 ms. These are full headless app update durations, not presentation or GPU timings. |
| Chart phase trace after fix | **PASS for removal of eager neighbor scan; residual panel work remains** | Across 33 measured chart frames: chart-analysis panel maximum 14.394 ms, chart-canvas panel maximum 16.833 ms, chart preparation maximum 3.185 ms, chart entity paint maximum 0.298 ms, and chart picking 0.063 ms. Raw trace: [phase diagnostics](artifacts/CHART-POINTER-100K-1M-PHASES-20261207.jsonl), SHA-256 `84d00ee14ca814c80ddb9a45578a01abe745eac72e0a6c81845ddad8a145cf1c`. |
| Native display / GPU / compositor | **NOT MEASURED** | Headless egui input and CPU only; no physical display presentation claim. |

The before/after phase timings are from separate runs and are not paired benchmarks. The remaining 22.7 ms click-release and 35.9 ms settle updates mean this interaction path does not yet meet a strict 16.7 ms full-app CPU update budget in every frame; the result is reported as partial performance improvement, not a full frame-budget pass.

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
