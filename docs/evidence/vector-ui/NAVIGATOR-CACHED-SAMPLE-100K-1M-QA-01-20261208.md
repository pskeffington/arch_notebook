# Cached Navigator Sampling at 100k/1m QA

**Outcome: PASS for headless CPU sampling and chart interaction.** The dense-chart navigator previously scanned the full entity list each frame to find selected/focused entities, despite an existing cached UUID-to-index map. It now resolves selected and focused IDs through that map, then builds the same bounded deterministic 1,200-entity sample.

## Source and scope

- Baseline: `572bd09c89088078ae51db8eb187a23a3c7bf758`
- Branch: `codex/ui-00-chart-nested-conditions`
- Synthetic stress workload: 100,000 entities and 1,000,000 relationships.
- Measurements use optimized Rust release builds and headless egui. They do not establish native GPU, compositor, presentation, or real Clinton-corpus behavior.

## Implementation

- Added an indexed sampler that gathers selected IDs and small focus groups through the chart's cached entity index instead of iterating every entity.
- Preserved deterministic evenly spaced background sampling and the existing 1,200 marker cap.
- Kept the scan-based implementation under `cfg(test)` as a parity reference. Regression tests compare both outputs for selected entities, focus groups, all-selected input, and small charts.
- Added `navigator_entity_sample` CPU diagnostics around the production sampler.
- Pointer drag now uses the cached entity index both to capture selected, unlocked entity origins and to apply each movement delta. A small selection no longer scans all entities on press or on each drag frame.
- A 100k-entity regression selects two movable entities, one locked entity, and one missing ID; it confirms only the two selected, unlocked entities move.

## Verification

- Navigator sampling parity test: PASS.
- Large-scale drag semantics test: PASS for 100k entities.
- Full optimized suite: PASS, 202 passed, 0 failed, 9 ignored.
- Dense pointer and linked expansion stress passed four runs after the indexed sampler change. Maximum measured expansion frames: 12.566, 13.290, 13.053, and 13.100 ms; all below the 16.7 ms headless target. Expansion completed in 7–8 progress frames.
- Current-head repeat on `bf95a86ae3a52ce07a65c6af0bd4062eb863081c`: four more optimized runs passed. 100k/1m linked-row preparation measured 9.362–10.261 ms maximum progress-frame update (7–8 frames); single-entity drag updates measured 6.693–7.197 ms. The pan-click total spans its pointer-down/up frames (16.189–18.759 ms), so it is not a per-frame 16.7 ms comparison. See [current-head repeat log](artifacts/CHART-POINTER-LINKED-EXPANSION-REPEAT-20261208.log), SHA-256 `ca3c9e1de7fc67790bf9c402affccad4cecb06c2e7f189b7b3d5469a8e25d52f`.
- The earlier pre-cached-navigator repeatability run on commit `1c86c0403d064c5ef3ff2d15ef6186eb68cb37ef` measured 18.304 ms, exceeding the target.
- Diagnostic samples for the indexed 1,200-item navigator sampler ranged from 3.2 to 124.8 μs across 20 retained trace frames.
- `cargo fmt --all -- --check`, `git diff --check`, and `cargo check --locked --offline` pass.
- Production `cargo build --release --locked --offline`: PASS. Built executable SHA-256 `7ee2a29635b92bd076d9e83fe2e64008ebcbee194b092c9bd54062f2bab62358`.

## Evidence artifacts

- `artifacts/NAVIGATOR-CACHED-SAMPLE-100K-1M-20261208.log` — focused stress command output; SHA-256 `8ce1a4e3de7ae48d251b923a66ec960c04c4f5fdb8b3693330509fb30c1a49e7`
- `artifacts/NAVIGATOR-CACHED-SAMPLE-100K-1M-20261208.jsonl` — chart and navigator phase trace; SHA-256 `3165ae2e90bfa7a67add7560a44332d7fd4f630627fe29c9f6930e8fce890385`
- `artifacts/NAVIGATOR-CACHED-SAMPLE-FULL-RELEASE-20261208.log` — full test suite; SHA-256 `f259a40e1fb3c6bcb2def286cd83a04a7d67c714162f381accdded0fd1a78c2a`
- `artifacts/NAVIGATOR-CACHED-SAMPLE-RELEASE-BUILD-20261208.log` — production release build; SHA-256 `438220df6d3d4308a3ab6c0377c1961cedbfc2c44355c75b3c1cc26599fdf5c8`
- `artifacts/LINKED-ENTITY-EXPANSION-REPEATABILITY-FAIL-20261208.log` — prior baseline overrun, documented in [linked-entity expansion QA](LINKED-ENTITY-EXPANSION-100K-1M-QA-01-20261208.md).

## Remaining gates

Native visual and pointer review, GPU/compositor timing, and the real Clinton corpus remain unverified. Continue large-scale QA against the actual corpus and host desktop before treating chart latency as fully accepted.
