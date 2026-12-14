# Large chart pointer and zoom interaction stress

- **Task / owner:** Large-scale graph Q/A and UI/UX acceptance / Codex orchestrator
- **Branch / source:** `codex/ui-00-chart-nested-conditions`, code source `e7c98311e934f6730e0a7ade579d2d530806800e` (current code is unchanged; later commits add evidence only)
- **Fixture:** generated 100,000-entity / 1,000,000-relationship chart
- **Scope:** optimized, headless CPU interaction frames. These tests measure egui update and geometry work, not native GPU presentation or input-to-display latency.

## Pan, zoom, select, drag, and open linked rows

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::large_chart_pointer_pan_zoom_and_selection_remain_responsive -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 test passed in 3.09 s.

| Input / action | Time | Result |
|---|---:|---|
| Navigator pan press / release | 0.349 / 0.275 ms | Chart pan changed. |
| Pointer-anchored wheel zoom | 1.765 ms | Zoom reached 1.265; graph coordinate under pointer remained anchored. |
| Condensed marker select press / release / settle | 1.028 / 1.550 / 2.464 ms | Entity selected; linked rows and connection history were not eagerly scanned. |
| Drag selected entity update | 2.784 ms | Exactly one of 100k entities moved. |
| Open linked rows | 39.809 ms total; 9 progress frames; max frame 3.574 ms | 20 neighbors shown, progress stayed below 16.7 ms. |

## High-zoom geometry refresh

Command:

```sh
ARCH_NOTEBOOK_TRANSFORM_REFRESH_FRAME_BUDGET=1 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::large_chart_zoom_refresh_frames_remain_responsive -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 test passed in 2.87 s. Twenty wheel steps reached zoom 3.000. The maximum zoom-refresh frame was 3.407 ms (mean 2.142 ms, median 2.666 ms, p95 3.267 ms), below the explicit 16.7 ms frame gate. Latest dense geometry was ready in 27.635 ms with 34,998 visible entities and 1,533 rendered shapes.

These tests exercise input handling and chart work on generated scale-matched data. They do not establish native display smoothness, and the Clinton case remains unavailable in this current environment. See [File → Open topology stress](FILE-OPEN-TOPOLOGY-STRESS-20261214.md) for the separate large-case loading path and [native dense case open check](NATIVE-DENSE-CASE-OPEN-20261214.md) for the current display limitation.
