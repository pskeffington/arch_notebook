# Current-source GraphML/KML worker, UI, and rejection stress — 2026-12-16

**Task / owner:** Large-format import responsiveness and failure recovery QA / Codex
**Branch / tested source:** `codex/ui-00-chart-nested-conditions` / `4915e9349bc1fd45c3c7c49a8ad66ef0fdde4ede`
**Profile:** Optimized release test harness, generated XML fixtures, headless CPU UI frames

Test executable SHA-256: `a50d916b268bba80ab000a1171bbbf43c49503670c56e41f8ea468ac54bdeec0`.

## Worker parses 100k GraphML items

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::graphml_import_worker_processes_100k_items_without_ui_thread_work -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit code 0; 1 passed in 5.34 seconds.

```text
GRAPHML_100K_SCALE input_bytes=5066856 csv_bytes=25048288 items=100000 worker_elapsed_ms=5282
```

## Apply GraphML through the desktop UI path

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::graphml_import_applies_100k_items_without_blocking_the_ui -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit code 0; 1 passed in 5.89 seconds. The UI applied 10,000 entities and 90,000 links from a 5,066,856-byte GraphML source over 2,357 frames; maximum UI frame was 8.379 ms and total apply time was 5.847 seconds.

```text
GRAPHML_UI_100K input_bytes=5066856 entities=10000 links=90000 elapsed_ms=5847 ui_frames=2357 max_ui_frame_ms=8.379
```

## Reject truncated GraphML without changing the active chart

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::graphml_ui_rejects_large_truncated_import_without_mutating_active_chart -- --exact --nocapture --test-threads=1
```

**PASS**, exit code 0; 1 passed in 0.17 seconds. The 5,066,855-byte truncated document was rejected; the current chart retained its original 5 entities and 5 links. The UI rendered 57 frames during a 148 ms rejection path, with a 4.550 ms maximum frame.

These synthetic headless CPU checks do not establish native input/GPU behavior, interoperability with IBM's GraphML expectations, or processing of the real Clinton corpus. Test fixtures are removed by their cleanup guards.

## Related XML worker isolation and validation checks

These release-profile tests also passed on the same executable:

| Command filter | Result | Coverage |
|---|---|---|
| `tests::graphml_and_kml_import_workers_return_validated_payloads_and_errors` | **PASS**, 1 passed | Valid GraphML and KML return validated worker payloads; missing GraphML returns an error with the format/target metadata |
| `tests::graphml_menu_import_shows_loading_and_discards_result_after_chart_switch` | **PASS**, 1 passed | Background GraphML result is discarded after switching charts; the new chart is unchanged |
| `tests::xml_xslt_import_worker_reports_source_validation_errors_with_target_chart` | **PASS**, 1 passed | DTD-bearing XML is rejected and the worker returns the target chart ID with the validation error |

Each command used `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline <filter> -- --exact --nocapture --test-threads=1` and exited 0.

## Recheck against current Rust source

The two opt-in 100k-item tests were rerun on 2026-12-16 against Rust source commit `70ac65370b7f65a5f7ee90d2f9c9c2352a3abdc2`; intervening branch commits through `c24b93288ea6345b4f210493cea9b0d119d4d3d5` changed documentation only. The release test executable SHA-256 remained `a50d916b268bba80ab000a1171bbbf43c49503670c56e41f8ea468ac54bdeec0`.

The worker test passed: 1 passed, 0 failed, 0 ignored, 315 filtered; 5.55 seconds total.

```text
GRAPHML_100K_SCALE input_bytes=5066856 csv_bytes=25048288 items=100000 worker_elapsed_ms=5496
```

The UI import test passed: 1 passed, 0 failed, 0 ignored, 315 filtered; 6.34 seconds total. UI application completed in 6.297 seconds over 2,516 frames; the maximum measured frame was 9.078 ms.

```text
GRAPHML_UI_100K_PHASES max_frame=9.077978 max_frame_number=2516 update_ms=9.033 state_prepare_ms=2.338 central_panel_ms=6.692 chart_canvas_ms=1.000 chart_analysis_ms=0.765
GRAPHML_UI_100K input_bytes=5066856 entities=10000 links=90000 elapsed_ms=6297 ui_frames=2516 max_ui_frame_ms=9.078
```

The UI import rerun stayed under the 16.7 ms optimized frame target. Results remain generated-data, headless CPU checks and do not establish native interaction, IBM GraphML interoperability, or the absent Clinton-corpus path.
