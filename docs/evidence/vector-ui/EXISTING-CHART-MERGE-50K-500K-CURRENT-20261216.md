# Current-source existing-chart merge stress — 2026-12-16

**Task / owner:** Large existing-chart snapshot, merge, and cancellation QA / Codex
**Branch / tested source:** `codex/ui-00-chart-nested-conditions` / `f50adde36902dafe853db79ececda895596a67ec`
**Profile:** Optimized release test harness, 50,000 entities / 500,000 existing links

Test executable SHA-256: `a50d916b268bba80ab000a1171bbbf43c49503670c56e41f8ea468ac54bdeec0`.

## Snapshot and merge into an existing chart

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::existing_chart_import_snapshots_50k_entities_and_500k_links_in_bounded_steps -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit code 0; 1 passed in 3.61 seconds.

```text
EXISTING_CHART_SNAPSHOT entities=50000 links=500000 page=Chart snapshot_steps=245 max_headless_chart_frame_ms=9.010 snapshot_and_merge_ms=916
```

The test verified the original case stayed unchanged while the existing chart was snapshotted over 245 UI frames, then merged one imported relationship after worker materialization. The maximum snapshot frame was 9.010 ms; total snapshot and merge time was 916 ms.

## Cancellation and stale graph invalidation

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::existing_chart_snapshot_cancel_and_graph_change_keep_the_case_unchanged -- --exact --nocapture --test-threads=1
```

**PASS**, exit code 0; 1 passed, 0 failed. The test cancelled snapshot preparation and separately changed the graph revision during preparation; both paths discarded the pending snapshot/worker and preserved the active chart's original entity/link counts.

These are synthetic headless UI checks, not native interaction or real-corpus merge validation.
