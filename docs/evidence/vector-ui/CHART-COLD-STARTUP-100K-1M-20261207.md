# CHART-COLD-STARTUP-100K-1M-01 — Dense chart startup responsiveness

## Handoff

- **Task / owner:** Large-scale chart UI responsiveness and QA / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline:** `627dcf494fc16b79d91e2d259526f809e8a593fb`.
- **Scope:** Coordinate the dense sidebar-order and “Most connected” snapshot work so chart startup stays within a headless 60 Hz CPU update budget while retaining both analysis tools.
- **Fixture:** deterministic synthetic case, **100,000 entities / 1,000,000 relationship records**, one label; SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`.
- **Measurement:** full `eframe::App::update` at 1440×900 and egui CPU tessellation. No GPU, compositor, native presentation, or input-to-display timing claim.

## Finding and repair

The first Chart-page update began two independent large-data snapshots at once: sidebar entity ordering and “Most connected” analysis. Each used bounded work, but their combined first-frame cost pushed the 100k/1m chart above the 16.7 ms CPU update target. A 65,536-item ranking batch produced 18.14–19.52 ms cold updates in initial measurements. Reducing the batch alone to 16,384 or 8,192 did not consistently clear the target and would delay analysis unnecessarily.

Ranking snapshot preparation now waits while the chart sidebar is snapshotting or sorting. Once sidebar preparation finishes, the ranking snapshot advances at 32,768 records per frame. The panel continues to show its pending state during that work; the chart and sidebar remain available.

The benchmark now waits for the entity-order cache as well as the ranking and geometry workers before collecting steady-state samples. This prevents startup-state transitions from invalidating the steady-state shape-count check. The retained runs use 10 and 5 warm-up frames, respectively.

## Acceptance

| Check | Result | Evidence |
| --- | --- | --- |
| Sidebar snapshot and ranking snapshot do not overlap at startup | **PASS** | `very_dense_chart_sidebar_snapshot_is_batched_across_frames`; 32,769 entities / 70,000 links; first update keeps ranking snapshot deferred while sidebar snapshot is active |
| Smaller ranking batches without coordination | **FAIL** | Standalone 32,768 and 8,192 batch runs still measured 18.108 ms and 17.337 ms first updates. The issue was overlapping startup work, so the final fix coordinates the workers rather than slowing analysis with tiny batches. See the [32,768 trial](artifacts/CHART-100K-1M-COLD-POST-32768-20261207.log) and [8,192 trial](artifacts/CHART-100K-1M-COLD-POST-8192-20261207.log). |
| First 100k/1m Chart-page update | **PASS** | Two repeated runs, 12.16–14.13 ms across route culling enabled and disabled; all four observations below 16.7 ms |
| Warmed Chart-page frame build | **PASS** | Two runs of three measured samples: medians 7.50–8.94 ms; p95 7.88–9.85 ms |
| CPU tessellation | **PASS** | Two runs of three samples: medians 0.82–0.95 ms |
| Ranking snapshot and worker completion | **PASS** | Benchmark waits for the complete Most connected cache before finishing; full synthetic 100k/1m case |
| Full optimized Rust suite | **PASS** | `cargo test --release --locked --offline`: 192 passed, 0 failed, 7 ignored; 13.55 s. Release check passed in 6.06 s. Raw output: [`chart-startup-full-release-20261207.log`](artifacts/chart-startup-full-release-20261207.log). |
| Native display/GPU/compositor presentation | **NOT MEASURED** | Headless app update and tessellation only |

## Reproduction

```sh
ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=3 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_WARMUPS=10 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_DATASET_LABEL='synthetic 100k entities / 1m relationships ranking deferred behind sidebar preparation' \
ARCH_NOTEBOOK_CHART_DIAGNOSTICS=docs/evidence/vector-ui/artifacts/CHART-100K-1M-COLD-FINAL-20261207.jsonl \
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
cargo test --release --locked --offline benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --nocapture
```

Raw benchmark: [`CHART-100K-1M-COLD-FINAL-20261207.log`](artifacts/CHART-100K-1M-COLD-FINAL-20261207.log). Repeat: [`CHART-100K-1M-COLD-REPEAT-20261207.log`](artifacts/CHART-100K-1M-COLD-REPEAT-20261207.log). CPU timing samples: [first run](artifacts/CHART-100K-1M-COLD-FINAL-20261207.jsonl) and [repeat](artifacts/CHART-100K-1M-COLD-REPEAT-20261207.jsonl). Both runs use the same generated fixture hash and remove their temporary case after the test.

## Next action

Repeat native pointer and visual review when a compositor session is available. Continue large-case import and chart QA; this evidence does not establish GPU or displayed frame rate.
