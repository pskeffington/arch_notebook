# Cached Navigator Sampling at 100k/1m QA

**Outcome: PASS for headless CPU sampling and chart interaction.** The dense-chart navigator previously scanned the full entity list each frame to find selected/focused entities, despite an existing cached UUID-to-index map. It now resolves selected and focused IDs through that map, then builds the same bounded deterministic 1,200-entity sample.

## Source and scope

- Baseline: `1c86c0403d064c5ef3ff2d15ef6186eb68cb37ef`
- Branch: `codex/ui-00-chart-nested-conditions`
- Synthetic stress workload: 100,000 entities and 1,000,000 relationships.
- Measurements use optimized Rust release builds and headless egui. They do not establish native GPU, compositor, presentation, or real Clinton-corpus behavior.

## Implementation

- Added an indexed sampler that gathers selected IDs and small focus groups through the chart's cached entity index instead of iterating every entity.
- Preserved deterministic evenly spaced background sampling and the existing 1,200 marker cap.
- Kept the scan-based implementation under `cfg(test)` as a parity reference. Regression tests compare both outputs for selected entities, focus groups, all-selected input, and small charts.
- Added `navigator_entity_sample` CPU diagnostics around the production sampler.

## Verification

- Navigator sampling parity test: PASS.
- Full optimized suite: PASS, 201 passed, 0 failed, 9 ignored.
- Dense pointer and linked expansion stress passed four runs after the indexed sampler change. Maximum measured expansion frames: 12.566, 13.290, 13.053, and 13.100 ms; all below the 16.7 ms headless target. Expansion completed in 7–8 progress frames.
- The prior repeatability run on the baseline commit measured 18.304 ms, exceeding the target.
- Diagnostic samples for the indexed 1,200-item navigator sampler ranged from 3.2 to 124.8 μs across 20 retained trace frames.
- `cargo fmt --all -- --check`, `git diff --check`, and `cargo check --locked --offline` pass.
- Production `cargo build --release --locked --offline`: PASS. Built executable SHA-256 `e50f4e461e2b02eec7e69e465cbb9c54593e012cc9c88bde4e9b5befcf4930bf`.

## Evidence artifacts

- `artifacts/NAVIGATOR-CACHED-SAMPLE-100K-1M-20261208.log` — focused stress command output; SHA-256 `8ce1a4e3de7ae48d251b923a66ec960c04c4f5fdb8b3693330509fb30c1a49e7`
- `artifacts/NAVIGATOR-CACHED-SAMPLE-100K-1M-20261208.jsonl` — chart and navigator phase trace; SHA-256 `3165ae2e90bfa7a67add7560a44332d7fd4f630627fe29c9f6930e8fce890385`
- `artifacts/NAVIGATOR-CACHED-SAMPLE-FULL-RELEASE-20261208.log` — full test suite; SHA-256 `22ca3e87724d30d5e7cbf9bb89e7f1ac845ee43dddfba1682ab4b4b885967178`
- `artifacts/NAVIGATOR-CACHED-SAMPLE-RELEASE-BUILD-20261208.log` — production release build; SHA-256 `1d4a459075bb084f679636df54054e09c302d0ad0d545b52395925946c48d277`
- `artifacts/LINKED-ENTITY-EXPANSION-REPEATABILITY-FAIL-20261208.log` — prior baseline overrun, documented in [linked-entity expansion QA](LINKED-ENTITY-EXPANSION-100K-1M-QA-01-20261208.md).

## Remaining gates

Native visual and pointer review, GPU/compositor timing, and the real Clinton corpus remain unverified. Continue large-scale QA against the actual corpus and host desktop before treating chart latency as fully accepted.
