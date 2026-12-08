# 100k / 1m pan and zoom rendering QA — 2026-12-07

## Handoff

- **Task / owner:** Extend the headless Chart benchmark to exercise realistic pan/zoom states and measure dense rendering and route picking / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source baseline:** `eb78e3112af05d5833884aba4c8260ef993494af`.
- **Changed path:** `src/main.rs`, ignored `benchmark_headless_chart_ui_and_tessellation_cpu` acceptance harness.
- **Fixture:** Deterministic fictional chart, 100,000 entities, 1,000,000 relationships, 455,593,839 bytes; SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`.

## Result

**PASS** for both views and for the pick probe. Warm app-update frame-build medians remained below 8 ms and tessellation below 0.9 ms. The panned/zoomed state increased visible route candidates from 24 to 96, and median pick scan from 2.629 μs to 10.513 μs. Selection still resolved using only the rendered route sample. This indicates expected cost growth with the zoom-sized route sample, without evidence of an unbounded scan.

| View | Zoom | Pan (points) | Culling on/off first update | Culling on/off warm frame-build median | Culling on/off tessellation median | Shapes, culling on/off | Mesh vertices | Visible pick candidates | Pick median |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Neutral | 1.0 | (0, 0) | 11.096 / 12.801 ms | 7.237 / 6.964 ms | 0.666 / 0.862 ms | 2,869 / 2,869 | 68,135 | 24 | 2.629 μs |
| Zoomed and panned | 2.0 | (-350, 220) | 10.912 / 12.514 ms | 7.945 / 7.739 ms | 0.794 / 0.863 ms | 3,715 / 3,823 | 77,297 | 96 | 10.513 μs |

The culling toggle did not reduce warm frame-build medians in either state. At zoom 2, tessellated vertex/index counts were equal despite a 108-shape clipped-output difference. This benchmark does not establish that route culling improves performance for these viewports.

## Reproduction

Both commands use five warmups and five measured samples, alternate culling order, generate the same deterministic fixture, and assert stable output within each culling variant:

```sh
ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=5 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_WARMUPS=5 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_ZOOM=1 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_PAN_X=0 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_PAN_Y=0 \
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
cargo test --release --locked --offline \
  benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --nocapture --test-threads=1
```

For the second run set `ARCH_NOTEBOOK_CHART_RENDER_BENCH_ZOOM=2`, `ARCH_NOTEBOOK_CHART_RENDER_BENCH_PAN_X=-350`, and `ARCH_NOTEBOOK_CHART_RENDER_BENCH_PAN_Y=220`.

The full optimized suite passed after the final benchmark instrumentation: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline` — exit 0, 201 passed, 0 failed, 7 ignored. An initial rebuild caught unqualified chart helper names inside the test module; qualifying them through `super::` fixed the compile error. Both neutral and zoomed/panned benchmark invocations passed (each 1 passed, 0 failed).

## Limits

Headless app update, route-sample picking, and egui CPU tessellation only. Native pointer input, visual review, GPU, compositor presentation, and physical frame pacing remain unverified. The real Clinton case is unavailable; this uses a same-scale fictional fixture.
