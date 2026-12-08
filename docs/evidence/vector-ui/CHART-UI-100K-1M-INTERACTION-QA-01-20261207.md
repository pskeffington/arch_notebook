# CHART-UI-100K-1M-INTERACTION-QA-01 — dense focused chart rendering

## Handoff

- **Task / owner:** Continue large-scale graph UI and performance QA / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source commit:** `8c069e39a2395c80bc8fefed90cbc1781efe0e3a` (product source unchanged from `f00d92d`).
- **Fixture:** Generated fictional 100k entities / 1m links; SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`.
- **Measurement scope:** Full-app `eframe::App::update`, egui CPU tessellation, and headless pointer picking at 1440×900. No GPU, compositor, native display, or physical input claim.

## Findings

| Scenario | Result | Measurements |
| --- | --- | --- |
| Default Chart, neutral pan, culling on/off | **PASS; no warm-frame-build gain from culling in this viewport** | Cold update 11.90 / 13.45 ms. Warm frame-build medians 7.67 / 7.44 ms; CPU tessellation 0.889 / 0.914 ms. Draw output is identical at 3,799 shapes, 80,601 vertices, and 270,744 indices. Route-picking probe passes with 96 visible candidates and 2 nearby routes. |
| All 100k entities focused, all relationship labels, Analysis collapsed | **PASS after transition settles** | With five warmups, cold culling-enabled update 13.64 ms; warm frame-build medians 7.46 / 7.18 ms; tessellation 0.880 / 0.881 ms. Both variants draw the same 4,648 shapes. With ten warmups, culling-enabled cold update is 14.52 ms; both stay below the 16.7 ms CPU target. |
| Same focus/detail mode, Analysis expanded | **PASS with two warmups** | Cold update 9.54 / 11.58 ms; warm frame-build medians 7.87 / 7.29 ms; tessellation 0.845 / 0.811 ms. |
| Collapsed Analysis with only two warmups | **BENCHMARK FAIL, transient** | The harness's shape-stability assertion saw 4,652 then 4,648 shapes. The same mode passes after five or ten warmups; the expanded mode passes at two. The failure tracks the collapsed section's settling transition, not missing chart records. Use at least five warmups for collapsed-section measurements. |

Each passing benchmark run reports 10 measured samples after the listed warmups. Raw logs:

- [Default culling A/B](artifacts/CHART-UI-100K-1M-CULLING-20261207.log), SHA-256 `e34f2945eb93061de5da5b28006b32e03a19fc101831db5e44480989242fd577`.
- [Collapsed detail, 2 warmups (failure)](artifacts/CHART-UI-100K-1M-FOCUSED-DETAIL-20261207.log), SHA-256 `9bd00d3bb1577c002e59e040962006b5d4b50344d53e8703c86b143aa7c6f550`.
- [Collapsed detail, 5 warmups](artifacts/CHART-UI-100K-1M-FOCUSED-DETAIL-5WARMUP-20261207.log), SHA-256 `f15586181795d082280f801445f2f15bd0a04340949b2daef123f4213cf2b993`.
- [Collapsed detail, 10 warmups](artifacts/CHART-UI-100K-1M-FOCUSED-DETAIL-10WARMUP-20261207.log), SHA-256 `5cc0ece63d37593cc9ee34e5f4e05049ae8e622cb28442598f399c57d633647a`.
- [Expanded detail, 2 warmups](artifacts/CHART-UI-100K-1M-FOCUSED-DETAIL-EXPANDED-20261207.log), SHA-256 `ce08c9a43146193ac0e87c55f7cb0f9846161bc4303dd58924aabe21f3b0bd56`.

## Reproduction

```sh
ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=10 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_WARMUPS=5 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_SHOW_ALL_LABELS=1 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_FOCUS_MODE=all-entities-group \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_COLLAPSE_ANALYSIS_SECTIONS=1 \
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target \
cargo test --release --locked --offline \
  benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --nocapture --test-threads=1
```

## Limits

The real Clinton case is not mounted, so these results use the same-size fictional stress fixture. Current runtime probe: `wayland-info` fails with “Operation not permitted” and `/dev/dri` is absent. Native visual/input review, GPU use, compositor presentation, and FPS remain unverified. Existing matched extreme-pan route-culling evidence is in [G4 culling A/B](G4-CULLING-AB-01-linux.md); the neutral-pan run here does not show a frame-build speedup.
