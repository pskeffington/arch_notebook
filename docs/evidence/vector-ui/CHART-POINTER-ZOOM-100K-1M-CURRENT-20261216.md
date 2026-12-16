# Current-source chart interaction stress — 2026-12-16

**Task / owner:** Large-chart interaction and UI responsiveness QA / Codex
**Branch / tested source:** `codex/ui-00-chart-nested-conditions` / `ef6b5c7fcdb8bda66f6f5aedf6e1448c0bef6d6c`
**Fixture:** Generated 100,000 entities and 1,000,000 relationships
**Profile:** Optimized release test harness with headless CPU event injection

Test executable:
`/tmp/arch-notebook-target/release/build/arch-notebook/61d7f5861b49ab99/out/arch_notebook-61d7f5861b49ab99`

SHA-256: `a50d916b268bba80ab000a1171bbbf43c49503670c56e41f8ea468ac54bdeec0`

## Pointer interaction

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::large_chart_pointer_pan_zoom_and_selection_remain_responsive -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit code 0; 1 passed in 3.13 seconds. The test panned with the navigator, zoomed at the pointer anchor, selected and dragged an entity, and expanded linked rows.

```text
CHART_DRAG_100K update_ms=9.389 moved_entities=1 total_entities=100000
LINKED_ROWS_100K_1M total_ms=110.032 progress_frames=24 max_progress_frame_ms=6.893 neighbors=20
CHART_POINTER_100K_1M pan_press_ms=0.606 pan_release_ms=0.492 zoom_ms=2.193 select_press_ms=2.960 select_release_ms=4.202 select_settle_ms=6.963 zoom=1.2645903 pan=(334.21768, 204.48997) selected=true
```

Linked-row expansion remained below the test's 16.7 ms optimized frame budget; it reached 20 neighbors in 24 progress frames.

## High-zoom refresh

```sh
ARCH_NOTEBOOK_TRANSFORM_REFRESH_FRAME_BUDGET=1 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::large_chart_zoom_refresh_frames_remain_responsive -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit code 0; 1 passed in 3.05 seconds. Setting `ARCH_NOTEBOOK_TRANSFORM_REFRESH_FRAME_BUDGET=1` activates the explicit 16.7 ms assertion for all 20 zoom frames.

```text
CHART_ZOOM_REFRESH_100K_1M steps=20 zoom=3.000 zoom_frames_ns={"max_ns":3130189,"mean_ns":1810982,"median_ns":1881581,"min_ns":613638,"p95_ns":3023691,"samples":20} latest_geometry_ready_ms=13.471 visible_entities=34998 total_entities=100000 rendered_shapes=1533
```

The maximum zoom frame was 3.130 ms; complete geometry refresh took 13.471 ms. The test also compares the cached dense overview against a full scan at the final transform.

These checks cover the headless pointer-event path, not physical input latency or native compositor presentation.

## Native input and GPU availability

Native pointer review and GPU/compositor rendering remain **NOT VERIFIED** in this environment. The latest recorded environment probe reported no usable X11/Wayland display and no `/dev/dri` device.
