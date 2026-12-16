# Current-source one-million parallel-record interaction — 2026-12-16

**Task / owner:** graph detail expansion and UI responsiveness QA / Codex orchestrator  
**Branch / tested source:** `codex/ui-00-chart-nested-conditions` / `5f33c51630dcefd7794c415c3753d41845e7485f` (subsequent commits changed docs only)  
**Profile:** optimized release test harness; generated two-entity graph with 1,000,000 parallel undirected relationship records

Test executable SHA-256: `b9616f19fb09998591165179cab2fe3cd592276ec272be11c6e81b111ecf4a03`.

## Command and result

```sh
/tmp/arch-notebook-target/release/build/arch-notebook/61d7f5861b49ab99/out/arch_notebook-61d7f5861b49ab99 --ignored --exact --nocapture --test-threads=1 tests::one_million_parallel_records_expand_without_blocking_ui
```

**PASS**, exit code 0; 1 passed, 0 failed, 0 ignored; 6.43 seconds.

```text
CHART_AND_LINKED_ROWS_1M_PARALLEL initial_frame_ms=3.068 pending_chart_disclosed=true settled_frame_ms=0.403 sampled_routes=1 selected_record=PARALLEL-0000000 max_zoom_initial_ms=0.583 max_zoom_settled_ms=0.477 max_zoom_routes=1 all_labels_initial_ms=0.570 all_labels_settled_ms=0.503 expansion_ms=4056.761 progress_frames=863 max_progress_frame=539 max_progress_frame_ms=11.029 max_frame_update_ms=10.808 central_panel_ms=10.787 chart_canvas_ms=3.256 analysis_panel_ms=6.830 state_prepare_ms=0.009 neighbors=1 records=1000000
```

The test verified the sampled route retained exact record identity, one visible neighbor represented all 1,000,000 records, and the selected-item record history exposed all 1,000,000 IDs. The chart disclosed that routes were sampled while all source records remained available in Connections. Maximum interaction frame was 11.029 ms, below the 16.7 ms target. Expansion took 4.057 seconds across 863 progress frames.

This is a synthetic headless CPU test; it does not measure native input latency, GPU/compositor presentation, or behavior on the Clinton email corpus.
