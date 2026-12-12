# Current-head topology worker and UI stress — 2026-12-12

## Result

**PASS — 100,000 entities and 1,000,000 relationship records** on the current feature branch. The production proximity-analysis worker completed in **4,523.847 ms**. The test validated reachability for all entities, accounting across all relationship records, proxy generation, bounded 48-group/48-interaction display sample, and the production topology panel.

The headless app remained responsive during worker execution. Across measured pending frames, the maximum combined app-update plus egui tessellation frame was **7.520 ms**, below the 16.667 ms target. The topology result poll itself peaked at 4.474 ms; worker launch frame took 0.040 ms. The focused test exited 0 in 7.19 seconds.

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
CARGO_PROFILE_TEST_LTO=false \
CARGO_PROFILE_TEST_CODEGEN_UNITS=64 \
CARGO_BUILD_JOBS=1 \
cargo test --release --locked --offline \
  million_link_topology_analysis_runs_in_worker_and_renders_bounded_map \
  -- --ignored --nocapture --test-threads=1
```

The machine-readable run summary is in [the JSON artifact](artifacts/CURRENT-HEAD-TOPOLOGY-100K-1M-20261212.json).

## Limits

This is synthetic headless CPU evidence. It does not measure native GPU, compositor, display presentation, or physical input latency. It does not use the Clinton mailbox corpus or establish data extraction/Qwen processing performance.
