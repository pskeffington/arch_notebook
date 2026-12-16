# Current-source large detail-panel stress — 2026-12-16

**Task / owner:** Large graph detail, record paging, and inspector QA / Codex
**Branch / tested source:** `codex/ui-00-chart-nested-conditions` / `120a7cc43e3c6cfcb24cdd2a2cd34e33ddb02140`
**Profile:** Optimized release tests, generated headless cases

Test executable SHA-256: `a50d916b268bba80ab000a1171bbbf43c49503670c56e41f8ea468ac54bdeec0`.

## Selected hub with 100k records

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::selected_hub_panel_handles_hundred_thousand_records_and_pages_all_neighbors -- --exact --nocapture --test-threads=1
```

**PASS**, exit code 0; 1 passed in 0.99 seconds.

```text
dense selected-hub frame: 9111477 ns for 10k entities, 100k records, 9,999 unique neighbors
LINKED_ROWS_10K_100K total_ms=530.643 progress_frames=115 max_progress_frame_ms=11.566
dense selected-hub cached frame median: 695830 ns
```

The initially collapsed detail panel did not scan the 100k relationships. Expansion produced 9,999 neighbor rows and conserved all 100,000 records; the selected-item cache also accounted for all records. The inspector showed `Neighbors 1–25 of 9999`; pressing Next reached `Neighbors 26–50 of 9999`. Range checks verified the final page is 9,975–9,999 and oversized page requests clamp to that tail. Expansion's maximum frame was 11.566 ms against the 16.7 ms optimized budget. Five cached repaint frames had a median of 0.696 ms.

## Additional large-detail checks

| Command | Result |
|---|---|
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::path_record_inspector_bounds_hundred_thousand_parallel_rows -- --exact --nocapture --test-threads=1` | **PASS**, 1 passed; 100k parallel rows remain bounded in the path inspector |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::link_record_table_virtualizes_dense_import_rows_and_reaches_tail -- --exact --nocapture --test-threads=1` | **PASS**, 1 passed; dense record table virtualizes rows and reaches its tail |

These are synthetic headless CPU checks; they do not measure native input or GPU/compositor presentation, and do not use the Clinton corpus.
