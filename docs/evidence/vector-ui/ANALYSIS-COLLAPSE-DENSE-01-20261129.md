# Large chart Analysis pane collapse benchmark

- **Result:** PASS for the headless large-chart UI check.
- **Source baseline:** `029d4c8300ec8a8c6643545a8cddbe40f80a46ff` on `codex/ui-00-chart-nested-conditions`.
- **Fixture:** fictional dense chart, 10,000 entities and 100,000 relationship records; SHA-256 `8f7127eee91ab5ea912e0865755202f3b05b35d0347012774c056ddd948318a8`.
- **Viewport:** 1440 × 900 points.
- **Method:** optimized Rust release test binary; paired runs against the same fixture and test binary, 5 warmup frames and 7 measured frames per state. The expanded Analysis state preserves existing visible controls. The collapsed state is activated through a synthetic pointer click on the visible “MOST CONNECTED” heading.
- **Raw output:** [`ANALYSIS-COLLAPSE-DENSE-20261129.json`](artifacts/ANALYSIS-COLLAPSE-DENSE-20261129.json).

| Analysis state | Median app frame build | Median egui CPU tessellation | Clipped shapes |
|---|---:|---:|---:|
| Expanded | 58.86 ms | 1.03 ms | 20,350 |
| Collapsed | 18.86 ms | 1.11 ms | 20,336 |

Collapsing the ranking reduced the app-update median by 68.0% on this fixture. It removes only the 12 shapes used by the ranking controls; the chart and other Analysis sections remain rendered. The section remains expanded by default so the existing ranking and Map contacts workflow is immediately available. Analysts can collapse it when working with a dense chart. Singleton/leaf connectivity counts are now calculated only while “Select by connectivity” is expanded, a section that was already collapsed by default.

## Clinton corpus acceptance

The retained Clinton email case was exercised through the real-corpus topology and production Analysis pane checks. Both passed. The topology case reported 23 crossings before and 3 after sampled ordering. The production-pane check rendered 48 sampled groups, 47 contact pairs, and 1,315 represented relationship records. Its matched 1,440 × 1,600 frame comparison measured 65.20 ms median with the precomputed topology visible and 61.53 ms without it; analysis computation, GPU, compositor, and input-to-display latency are outside that comparison.

## Commands and checks

1. Expanded baseline: `ARCH_NOTEBOOK_CHART_RENDER_BENCH_CASE=/tmp/arch-notebook-dense-a.case.json ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=7 ARCH_NOTEBOOK_CHART_RENDER_BENCH_WARMUPS=5 ARCH_NOTEBOOK_CHART_RENDER_BENCH_COLLAPSE_ANALYSIS_SECTIONS=0 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --release --locked --offline benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --nocapture` — exit 0.
2. Collapsed run: same command with `ARCH_NOTEBOOK_CHART_RENDER_BENCH_COLLAPSE_ANALYSIS_SECTIONS=1` — exit 0.
3. Full Rust test suite: `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --locked --offline` — exit 0, 131 passed, 0 failed, 3 ignored.
4. Retained Clinton corpus: `ARCH_NOTEBOOK_CLINTON_CASE_PATH=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json TMPDIR=/home/sysadmin/.cache/arch-notebook-test-tmp CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --locked --offline clinton_case_topology -- --ignored --nocapture` — exit 0, 2 passed.
5. Formatting and whitespace: `cargo fmt --all` and `git diff --check` — exit 0.

These results measure headless app frame construction and egui CPU tessellation. They do not measure GPU presentation, compositor work, physical input latency, or FPS. Native desktop capture and pointer acceptance remain open, as do hosted checks for the exact commit and IBM application interoperability.
