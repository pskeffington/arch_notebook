# Current-source one-million parallel-record interaction — 2026-12-16

**Task / owner:** Graph detail expansion and UI responsiveness QA / Codex
**Branch / tested source:** `codex/ui-00-chart-nested-conditions` / `ef6b5c7fcdb8bda66f6f5aedf6e1448c0bef6d6c`
**Profile:** Optimized release test harness; generated two-entity graph with 1,000,000 parallel undirected relationship records

Test executable SHA-256: `a50d916b268bba80ab000a1171bbbf43c49503670c56e41f8ea468ac54bdeec0`.

## Command and result

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::one_million_parallel_records_expand_without_blocking_ui -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit code 0; 1 passed in 4.65 seconds.

```text
CHART_AND_LINKED_ROWS_1M_PARALLEL initial_frame_ms=3.205 pending_chart_disclosed=true settled_frame_ms=0.499 sampled_routes=1 selected_record=PARALLEL-0000000 max_zoom_initial_ms=0.721 max_zoom_settled_ms=0.523 max_zoom_routes=1 all_labels_initial_ms=0.692 all_labels_settled_ms=0.551 expansion_ms=2293.619 progress_frames=649 max_progress_frame=245 max_progress_frame_ms=14.005 max_frame_update_ms=13.789 central_panel_ms=13.731 chart_canvas_ms=4.606 analysis_panel_ms=8.458 state_prepare_ms=0.010 max_frame_phases=AppUpdatePhaseSample { early_worker_poll_ns: 2588, relationship_type_batch_ns: 0, background_worker_poll_ns: 39681, community_layout_poll_ns: 375, community_analysis_poll_ns: 996, path_analysis_poll_ns: 453, external_case_update_poll_ns: 35692, state_prepare_ns: 10413, chart_state_snapshot_ns: 783, chart_tab_toolbar_ns: 77295, chart_left_panel_ns: 174619, chart_analysis_panel_ns: 8458067, chart_prepare_ns: 5374, chart_scene_setup_ns: 9279, chart_dense_overview_ns: 8495, chart_canvas_pre_scene_ns: 1702236, chart_canvas_render_ns: 4545556, chart_canvas_post_entity_ns: 13859, chart_canvas_post_navigator_ns: 7927, chart_canvas_panel_ns: 4606254, chart_most_connected_ns: 3230839, chart_most_connected_rank_request_ns: 2675, chart_most_connected_relationship_filter_ns: 67718, chart_navigator_ns: 2776051, chart_relationship_paint_ns: 32093, chart_entity_paint_ns: 1553, central_panel_ns: 13731311, topology_poll_ns: 833, total_ns: 13788549 } neighbors=1 records=1000000
```

The test verified the sampled route retained exact record identity, one visible neighbor represented all 1,000,000 records, and the selected-item history exposed every source record ID. The chart disclosed route sampling while keeping all source records available in Connections. Expansion took 2.294 seconds across 649 progress frames; the maximum interaction frame was 14.005 ms, below the 16.7 ms optimized budget.

This is a synthetic headless CPU test; it does not measure native input latency, GPU/compositor presentation, or behavior on the Clinton email corpus.
