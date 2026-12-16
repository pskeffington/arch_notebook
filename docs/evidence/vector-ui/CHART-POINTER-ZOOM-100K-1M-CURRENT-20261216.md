# Current-source chart interaction stress — 2026-12-16

**Task / owner:** large-chart interaction and UI responsiveness QA / Codex orchestrator  
**Branch / tested source:** `codex/ui-00-chart-nested-conditions` / `5f33c51630dcefd7794c415c3753d41845e7485f` (later commits changed evidence and README only)  
**Fixture:** generated 100,000 entities and 1,000,000 relationships  
**Profile:** optimized release test harness, headless CPU event injection

Test executable:
`/tmp/arch-notebook-target/release/build/arch-notebook/61d7f5861b49ab99/out/arch_notebook-61d7f5861b49ab99`

SHA-256: `b9616f19fb09998591165179cab2fe3cd592276ec272be11c6e81b111ecf4a03`

## Pointer interaction

```sh
/tmp/arch-notebook-target/release/build/arch-notebook/61d7f5861b49ab99/out/arch_notebook-61d7f5861b49ab99 --ignored --exact --nocapture --test-threads=1 tests::large_chart_pointer_pan_zoom_and_selection_remain_responsive
```

**PASS**, exit code 0; 1 passed in 3.04 seconds. The event-driven regression panned with the navigator, zoomed around the pointer anchor, selected and dragged a visible entity, then expanded linked rows.

```text
CHART_DRAG_100K update_ms=4.112 moved_entities=1 total_entities=100000
LINKED_ROWS_100K_1M total_ms=159.523 progress_frames=31 max_progress_frame_ms=6.829 neighbors=20
CHART_POINTER_100K_1M pan_press_ms=0.646 pan_release_ms=0.399 zoom_ms=2.186 select_press_ms=1.212 select_release_ms=1.486 select_settle_ms=2.743 zoom=1.2645903 pan=(334.21768, 204.48997) selected=true
```

## High-zoom refresh

```sh
ARCH_NOTEBOOK_TRANSFORM_REFRESH_FRAME_BUDGET=1 /tmp/arch-notebook-target/release/build/arch-notebook/61d7f5861b49ab99/out/arch_notebook-61d7f5861b49ab99 --ignored --exact --nocapture --test-threads=1 tests::large_chart_zoom_refresh_frames_remain_responsive
```

**PASS**, exit code 0; 1 passed in 2.81 seconds. The 16.7 ms release frame gate was enabled explicitly.

```text
CHART_ZOOM_REFRESH_100K_1M steps=20 zoom=3.000 zoom_frames_ns={"max_ns":2900186,"mean_ns":1582514,"median_ns":1650381,"min_ns":630861,"p95_ns":2482186,"samples":20} latest_geometry_ready_ms=13.764 visible_entities=34998 total_entities=100000 rendered_shapes=1533
```

All 20 zoom frames stayed below 2.901 ms; the latest geometry became ready in 13.764 ms. These results test the application's headless pointer-event path and do not establish physical input latency or native compositor presentation.

## Native input and GPU availability

Rechecked from this session:

- `DISPLAY=:0 xwininfo -root -tree` and `DISPLAY=:0 xdpyinfo` both failed: unable to open display `:0`.
- `wayland-info` failed: `failed to create display: Operation not permitted`.
- `/dev/dri` is absent, and no Arch Notebook process/window was present.

Native pointer review and GPU/compositor rendering therefore remain **NOT VERIFIED** in this environment.
