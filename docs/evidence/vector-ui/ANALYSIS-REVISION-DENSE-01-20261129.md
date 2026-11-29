# Large chart ranking revision-cache benchmark

- **Result:** PASS for cache correctness, real-corpus regression coverage, and dense headless frame performance.
- **Source:** dense frame benchmarks were measured on `f5a6726`; final merge-invalidation review and regression validation were completed on `d4fcd553ac753b45df2bf34934328c2a6ea40b83` on `codex/ui-00-chart-nested-conditions`. No benchmark rerun on `d4fcd55` is claimed.
- **Fixture:** fictional dense chart, 10,000 entities and 100,000 relationship records; SHA-256 `8f7127eee91ab5ea912e0865755202f3b05b35d0347012774c056ddd948318a8`.
- **Method:** optimized release test binary, same fixture and executable, 5 warmup frames and 7 measured frames per state at 1440 × 900 points.
- **Raw output:** [`ANALYSIS-REVISION-DENSE-20261129.json`](artifacts/ANALYSIS-REVISION-DENSE-20261129.json).

| Analysis state | First frame build | Warmed median app frame build | Median CPU tessellation | Clipped shapes |
|---|---:|---:|---:|---:|
| Expanded | 68.68 ms | 18.96 ms | 1.09 ms | 20,350 |
| Collapsed | 21.69 ms | 18.39 ms | 1.08 ms | 20,336 |

The earlier content-fingerprint cache measured 28.33 ms expanded and 18.46 ms collapsed. Replacing the repeated entity/link fingerprint scan with an O(1) graph revision reduced expanded median frame construction by 33.1%; expanded and collapsed are now within 0.57 ms in this run. First-frame cost includes case-local geometry and ranking setup. This measures headless Rust app frame construction and egui CPU tessellation, not GPU presentation or physical input latency.

The cache revision advances through graph invalidation for chart switches, imports, edits, case loads/replacements, new cases, and successful entity merges. Entity-name, relationship-label, and direction edits explicitly invalidate after the UI edit. The audit found merge invalidation occurred before endpoint rewiring and entity removal; it now advances after a successful merge. A regression populates the cache, merges duplicate entities, and checks refreshed relationship options, revision, and ranking counts. Other tests cover cache reuse, ranking measure changes, and stale filters. This avoids relying on a probabilistic content hash for correctness.

## Clinton corpus acceptance

The retained Clinton corpus checks passed on the candidate: 2,813 entities and 6,173 relationship records; topology rendering represents 1,315 records in 48 sampled groups and 47 contact pairs, with sampled crossings reduced from 23 to 3. The latest matched production-pane A/B measured a 50.07 ms median with topology visible and 46.38 ms without; it excludes topology computation, GPU, compositor, and input-to-display latency.

## Checks

- Full Rust suite: `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --locked --offline` — exit 0, 133 passed, 0 failed, 3 ignored (final handoff for `d4fcd55`).
- Retained Clinton checks: `ARCH_NOTEBOOK_CLINTON_CASE_PATH=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json TMPDIR=/home/sysadmin/.cache/arch-notebook-test-tmp CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --locked --offline clinton_case_topology -- --ignored --nocapture` — exit 0, 2 passed.
- Expanded benchmark: `ARCH_NOTEBOOK_CHART_RENDER_BENCH_CASE=/tmp/arch-notebook-dense-a.case.json ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=7 ARCH_NOTEBOOK_CHART_RENDER_BENCH_WARMUPS=5 ARCH_NOTEBOOK_CHART_RENDER_BENCH_COLLAPSE_ANALYSIS_SECTIONS=0 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --release --locked --offline benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --nocapture` — exit 0.
- Collapsed benchmark: same command with `ARCH_NOTEBOOK_CHART_RENDER_BENCH_COLLAPSE_ANALYSIS_SECTIONS=1` — exit 0.
- Standalone release build after the merge-invalidation fix: **BLOCKED / unverified**. The command session stopped returning output while the process disappeared; the existing binary timestamp (08:44) predates this candidate, so it is not counted as a current-source build.
- Formatting and whitespace: `cargo fmt --all -- --check` and `git diff --check` — exit 0.

An installed release binary opened a native 1440 × 900 X11 window from the dense case with isolated user data, but its timestamp predates `d4fcd55`. The desktop screenshot captured a different open notebook window; activation failed because the X11 client utility could not connect. This does not establish current-source native visual/input acceptance, which remains **BLOCKED**. The standalone current-source release build, GPU presentation, and exact-head hosted checks remain open.
