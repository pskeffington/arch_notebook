# Current-head chart rendering stress at 100k / 1m

- **Task / owner:** Large-scale chart UI QA / Codex
- **Source revision:** `d4823a2c428df664a66e33be78523710bd285190`
- **Branch:** `codex/ui-00-chart-nested-conditions`
- **Fixture:** The benchmark generated the deterministic synthetic 100,000-entity / 1,000,000-link case in an isolated temporary directory. Fixture SHA-256: `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`.
- **Viewport:** 1440×900 points; zoom 3.0; pan [0, 0].
- **Method:** Optimized release build, 3 warmups and 12 measured frames per culling variant. Each run alternated the culling variant order. The benchmark covers headless full-app egui frame building and egui CPU tessellation; it excludes GPU, compositor, presentation, input-to-display latency and FPS.

## Acceptance results

| Scenario | Variant | First frame | Warm frame median / max | Tessellation median / max | Outcome |
| --- | --- | ---: | ---: | ---: | --- |
| Default analyst view, run 1 | Culling enabled | 9.15 ms | 7.25 / 7.83 ms | 0.67 / 0.92 ms | PASS |
| Default analyst view, run 1 | Culling disabled | 9.42 ms | 7.19 / 9.43 ms | 0.69 / 1.19 ms | PASS |
| Default analyst view, run 2 | Culling enabled | 10.17 ms | 7.18 / 7.89 ms | 0.69 / 1.24 ms | PASS |
| Default analyst view, run 2 | Culling disabled | 12.37 ms | 7.00 / 7.48 ms | 0.67 / 0.95 ms | PASS |
| All relationship labels + whole-chart focus | Culling enabled | 10.45 ms | 7.79 / 10.68 ms | 0.81 / 1.15 ms | PASS |
| All relationship labels + whole-chart focus | Culling disabled | 13.97 ms | 8.07 / 8.74 ms | 0.98 / 1.27 ms | PASS |

Every measured first-frame update and warm frame stayed below the 16.7 ms CPU frame budget. The pointer-picking probe also passed in all three runs with 216 visible route candidates and 30 repeated samples; its maximum scan was 123 μs. Culling reduced emitted clipped-shape counts, but the default-view warm frame medians do not show a repeatable speedup from culling. This evidence supports the existing decision to avoid adding a spatial-index optimization without a demonstrated transform-refresh bottleneck.

| Gate | Result | Evidence |
| --- | --- | --- |
| Default analyst view at 3× on 100k / 1m | PASS, two current-head repeats | [run 1](artifacts/CHART-RENDER-CURRENT-HEAD-100K-1M-20261209-DEFAULT-01.log), [run 2](artifacts/CHART-RENDER-CURRENT-HEAD-100K-1M-DEFAULT-02.log) |
| All labels and whole-chart focus at 3× on 100k / 1m | PASS | [raw run](artifacts/CHART-RENDER-CURRENT-HEAD-100K-1M-ALL-LABELS-FOCUS.log) |
| Benchmark process | PASS, each exit 0 | The logs report one test passed, zero failed. |
| Real Clinton corpus | NOT RUN | The previously referenced converted case was absent at the checked local paths. |
| Native GPU/compositor presentation | NOT RUN | This was a headless CPU benchmark. |

## Reproduction

```sh
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target \
  ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=12 \
  ARCH_NOTEBOOK_CHART_RENDER_BENCH_WARMUPS=3 \
  ARCH_NOTEBOOK_CHART_RENDER_BENCH_ZOOM=3 \
  cargo test --release --locked --offline \
  benchmark_headless_chart_ui_and_tessellation_cpu \
  -- --ignored --nocapture --test-threads=1
```

For the dense analyst view, add:

```sh
ARCH_NOTEBOOK_CHART_RENDER_BENCH_SHOW_ALL_LABELS=1 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_FOCUS_MODE=all-entities-group
```

## Raw log SHA-256

- `CHART-RENDER-CURRENT-HEAD-100K-1M-20261209-DEFAULT-01.log`: `348a5200253edf31e935f7041f624f39c30fb90483ef63b0b8a45bad8b4f8911`
- `CHART-RENDER-CURRENT-HEAD-100K-1M-DEFAULT-02.log`: `ff812d1b49c5d69da0d91561ee0a429f72a529b17658235456b47559d6341c34`
- `CHART-RENDER-CURRENT-HEAD-100K-1M-ALL-LABELS-FOCUS.log`: `2205926b484b1d337f2bc2af691ed2262929d12899efd5bfbb177284bbbdfc39`
