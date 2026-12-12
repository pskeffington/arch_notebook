# Dense chart render at 40k entities / 400k links — 2026-12-12

## Result

**PASS — headless first-frame build, steady app-update, CPU tessellation, and route picking checks** on the synthetic 40,000-entity / 400,000-link case. The case SHA-256 is `68308c5e09ea41527bea8169ed1fa842410632642925b0e3e2289a1dd699c2ab`; the generated case remains in `/tmp` and is not checked into Git.

Two five-sample release runs used the production `App::update` and egui CPU tessellator at a 1440×900 viewport, zoom 2.0, neutral pan, and both culling flag settings:

| Rendering mode | First update frame, culling on/off | Steady update median, on/off | Tessellation median, on/off | Draw shapes, on/off |
| --- | ---: | ---: | ---: | ---: |
| Default labels, no focus | 8.184 / 8.552 ms | 2.084 / 1.933 ms | 0.840 / 0.856 ms | 3,805 / 3,805 |
| Show all relationship labels, all-entity focus | 8.622 / 8.876 ms | 2.080 / 1.976 ms | 0.753 / 0.675 ms | 4,011 / 4,011 |

The route picking probe passed in both runs (30 repetitions each; maximum scan was under 0.062 ms). Both focused benchmark commands exited 0. The full release test suite also passes: 207 passed, 0 failed, 16 ignored.

A preliminary one-warmup run exited 101 because it sampled before the asynchronous overview/geometry caches had settled, then detected a changing shape count. Rerunning with the benchmark's intended five warmups passed consistently. This was a test setup issue, not a product failure.

## Reproduction

```sh
ARCH_NOTEBOOK_CHART_RENDER_BENCH_CASE=/tmp/arch-notebook-qa-40k-400k-varied.case.json \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=5 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_WARMUPS=5 \
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
CARGO_PROFILE_TEST_LTO=false \
CARGO_PROFILE_TEST_CODEGEN_UNITS=64 \
CARGO_BUILD_JOBS=1 \
cargo test --release --locked --offline benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --nocapture --test-threads=1
```

For the dense-label/focus variant, also set:

```sh
ARCH_NOTEBOOK_CHART_RENDER_BENCH_SHOW_ALL_LABELS=1
ARCH_NOTEBOOK_CHART_RENDER_BENCH_FOCUS_MODE=all-entities-group
```

`cargo fmt --all -- --check` and `git diff --check` passed after the menu batching change. The full suite passed on the same candidate source.

## Limits

These are headless CPU timings. They do not measure GPU execution, native compositor/presentation work, hardware input-to-display latency, or FPS. Culling-on and culling-off emitted identical shape and mesh counts for these neutral-pan runs, so this result characterizes the workload but does not establish a culling speedup. The synthetic data is not the Clinton mailbox and makes no claim about real corpus processing.
