# Current-head timeline-filter frame latency at 40k/400k — 2026-12-12

## Finding and fix

**FAIL → PASS — timeline-filtered chart interaction now stays below the 16.667 ms headless CPU frame budget.** A 40,000-entity / 400,000-link case at zoom 3 with the timeline and range filter enabled exposed repeated scans to format the start and end date labels. Each frame searched all links twice and reparsed date strings, making 400,000-link charts stall.

Before the fix, steady app-update medians were 62.890–63.407 ms and maxima 65.629–67.596 ms. egui tessellation added up to 1.185 ms; the conservative sum of the largest separately measured app-update and tessellation times reached 68.517 ms.

The fix builds a first-link index for each date ordinal at the same time as the existing timeline date cache and uses indexed lookups for the visible date labels. Afterward, across five warmups and five samples per culling configuration, app-update maxima were **7.688–7.848 ms** and tessellation maxima were **2.713–2.716 ms**. The conservative maximum sum was **10.565 ms**, under 16.667 ms. The cold first update frame was 8.074–9.166 ms. Route picking passed all 30 probes.

## Verification

- Focused timeline-cache invalidation test: **PASS**, exit 0.
- Full optimized release suite: **PASS**, 207 passed, 0 failed, 16 ignored, exit 0 (25.43 s).
- `cargo fmt --all -- --check`: **PASS**.
- `git diff --check`: **PASS**.
- `cargo check --tests --release --locked --offline`: **PASS**, exit 0.

## Reproduction

```sh
ARCH_NOTEBOOK_CHART_RENDER_BENCH_CASE=/tmp/arch-notebook-qa-40k-400k-varied.case.json \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=5 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_WARMUPS=5 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_SHOW_TIMELINE=1 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_TIMELINE_RANGE=1 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_ZOOM=3.0 \
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
CARGO_PROFILE_TEST_LTO=false \
CARGO_PROFILE_TEST_CODEGEN_UNITS=64 \
CARGO_BUILD_JOBS=1 \
cargo test --release --locked --offline benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --nocapture --test-threads=1
```

The fictional temporary case SHA-256 is `68308c5e09ea41527bea8169ed1fa842410632642925b0e3e2289a1dd699c2ab`. The machine-readable before/after results are in [the run artifact](artifacts/CURRENT-HEAD-TIMELINE-FILTER-40K-400K-20261212.json).

## Limits

This measures headless CPU app-update and egui tessellation; it does not measure native GPU/compositor presentation or physical input latency. The fixture is synthetic and is not the Clinton mailbox.
