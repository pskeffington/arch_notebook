# Large chart ranking cache benchmark

- **Result:** PASS for the expanded and collapsed Analysis ranking on the fictional dense chart.
- **Source baseline:** local feature branch commit `b3001e0` (`codex/ui-00-chart-nested-conditions`). This change adds a content-keyed Most connected ranking cache.
- **Fixture:** 10,000 entities and 100,000 relationship records; SHA-256 `8f7127eee91ab5ea912e0865755202f3b05b35d0347012774c056ddd948318a8`.
- **Viewport:** 1440 × 900 points.
- **Method:** optimized release binary, same fixture and executable for both states, 5 warmups and 7 measured frames. “Expanded” is the default-visible Analysis section. “Collapsed” was activated with a synthetic pointer click.
- **Raw output:** [`ANALYSIS-CACHE-DENSE-20261129.json`](artifacts/ANALYSIS-CACHE-DENSE-20261129.json).

| Analysis state | First frame build | Warmed median frame build | Median CPU tessellation | Clipped shapes |
|---|---:|---:|---:|---:|
| Expanded | 79.47 ms | 28.33 ms | 1.10 ms | 20,350 |
| Collapsed | 27.94 ms | 18.46 ms | 1.08 ms | 20,336 |

The first expanded frame includes construction of the ranking cache. After warmup, the expanded frame median is 51.9% lower than the pre-cache 58.86 ms measurement on the same dense fixture. Collapsing the section saves a further 9.87 ms median while removing only the ranking controls. The ranking remains visible by default.

The cache key covers active chart identity, ordered entity IDs and names, relationship endpoints, labels and direction, ranking measure, and selected relationship filter. It retains the sorted top ten and relationship options. Regression coverage checks cache reuse and invalidation after entity renames, relationship relabeling/direction changes, measure changes, and stale filters. As with other content fingerprints, cache validity uses a 64-bit hash; collision risk is very small but nonzero.

## Clinton corpus acceptance

The current source passed both retained Clinton corpus checks. They report 2,813 entities and 6,173 relationship records; the topology rendering represents 1,315 records in 48 groups and 47 pairs, with sampled crossings reduced from 23 to 3. The current production-pane A/B measured 53.16 ms median with the precomputed topology visible and 49.47 ms without it. That comparison excludes topology computation, GPU presentation, compositor work, and input-to-display latency.

## Commands and checks

1. Expanded release run: `ARCH_NOTEBOOK_CHART_RENDER_BENCH_CASE=/tmp/arch-notebook-dense-a.case.json ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=7 ARCH_NOTEBOOK_CHART_RENDER_BENCH_WARMUPS=5 ARCH_NOTEBOOK_CHART_RENDER_BENCH_COLLAPSE_ANALYSIS_SECTIONS=0 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --release --locked --offline benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --nocapture` — exit 0.
2. Collapsed release run: same command with `ARCH_NOTEBOOK_CHART_RENDER_BENCH_COLLAPSE_ANALYSIS_SECTIONS=1` — exit 0.
3. Full suite: `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --locked --offline` — exit 0, 132 passed, 0 failed, 3 ignored.
4. Clinton corpus: `ARCH_NOTEBOOK_CLINTON_CASE_PATH=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json TMPDIR=/home/sysadmin/.cache/arch-notebook-test-tmp CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --locked --offline clinton_case_topology -- --ignored --nocapture` — exit 0, 2 passed.
5. Release app build: `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo build --release --locked --offline` — exit 0.
6. `cargo fmt --all -- --check` and `git diff --check` — exit 0.

The native X11 run created a 1440 × 900 Arch Notebook window from the current release binary with an isolated `XDG_DATA_HOME` and the dense fixture path. The foreground capture still showed another existing Arch Notebook window, so current-source native visual/input acceptance is not claimed. GPU presentation and hosted exact-head checks also remain open.
