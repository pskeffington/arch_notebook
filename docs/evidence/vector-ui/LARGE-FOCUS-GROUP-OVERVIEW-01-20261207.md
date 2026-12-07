# LARGE-FOCUS-GROUP-OVERVIEW-01 — 100k entity / 1m link chart QA

## Handoff

- **Task / owner:** Stress and repair dense focused-chart overview rendering / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline source:** `1638eabb1a8fc78ccf89a944053ca014e3fdc46a`.
- **Candidate source:** `571b91dbe95c0517472755de618023fef98a4f6c`.
- **Changed product path:** `src/main.rs`.
- **Fixture:** deterministic fictional 100,000 entities / 1,000,000 links; generated at `/home/sysadmin/tmp/arch-notebook-ui-stress-100k-1m-20261207.case.json`; 440,882,408 bytes; SHA-256 `44bfbfae2ee9dedb765e30c73f575f41f08b3c15bfcab74fb183d51768f365ed`. No real or Clinton case content is included.
- **Presentation boundary:** headless app updates and CPU tessellation only; no physical display, GPU, compositor, or input-latency measurement.

## Reproduced behavior and repairs

The previous all-entity focus case rendered tens of thousands of chart shapes and repeatedly walked or copied million-link route collections. A deliberately unrealistic attempt to select all 100,000 focused members also caused the worker benchmark not to settle within 30 seconds; the timed-out test eventually failed after about 93 seconds. The production-like case exposed that large group focus must remain a summary rather than expanding every member into the individual-selection set.

The candidate now:

1. Collapses large focused groups into screen-space markers, carrying total and focused-member counts while preserving individual rendering for the selected or hovered entity.
2. Clears individual multi-selection when switching into a large group focus, preventing an arbitrary representative from filling the detail pane and avoiding a 100,000-entity selection workload.
3. Invalidates the cached overview when focus changes.
4. Skips the expensive focused-route discovery for whole-chart group focus and uses the bounded deterministic base route sample; focused routes remain highlighted through group membership checks.
5. Binary-searches the sorted valid route-index tail when sampling a million-link focus rather than copying the full index list.
6. Moves visible-entity paint-index preparation to the geometry worker and returns those indices with computed positions.

## Acceptance results

| Gate | Result | Evidence |
| --- | --- | --- |
| Full optimized Rust suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline`: exit 0; 179 passed, 0 failed, 3 ignored; tests completed in 6.37 s. Includes the file-open/loading and focused marker/cache/selection/route-sampling regressions. |
| Release workspace check | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --release --locked --offline`: exit 0 on the candidate source. |
| Formatting and whitespace | **PASS** | `cargo fmt --all`, `cargo fmt --all -- --check`, and `git diff --check`: exit 0. |
| 100k/1m all-entity focus benchmark | **PASS for warmed CPU work; cold-start target FAIL** | Exact command below; exit 0, 1 ignored benchmark passed, 9.70 s. At 1440×900, zoom 2, with all labels enabled: warm app-update median 9.783 ms, mean 9.868 ms, p95/max 10.143 ms; CPU tessellation median 0.804 ms, p95 0.998 ms. Cold first app update 28.948 ms. With overview culling disabled, warm app update median 9.615 ms, p95/max 10.257 ms; tessellation median 0.829 ms, p95 0.987 ms; cold first update 26.733 ms. The first update misses the 16.7 ms CPU target in both modes. |
| Visible output size | **PASS, bounded overview** | Culling on/off emitted 4,453 / 4,512 shapes, respectively, versus roughly 43.8k at the pre-change baseline; mesh size was 68,592 vertices / 213,078 indices in both modes. |
| Route picking probe | **PASS** | 96 route candidates / 30 samples; median 15.665 µs, p95 17.373 µs, maximum 66.597 µs. |
| Before/after warmed update | **PASS, material improvement** | Baseline same-scale group-focus warm medians were about 18.305 / 18.936 ms, with 43,812 / 43,857 shapes and cold update about 98–100 ms. Candidate warmed median is 9.615–9.783 ms, about 46–49% lower; shape count is about 89.8% lower. Benchmark runs are headless CPU comparisons, not GPU frame rates. |
| Native display and GPU/compositor | **BLOCKED / NOT MEASURED** | Headless results cannot validate actual window interaction, GPU use, compositor presentation, or physical frame pacing. |

## Reproduction

The fixture must be generated at the path above using the deterministic stress-case generator. Verify its SHA-256 before comparing results. Release suite and check:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --release --locked --offline
```

Opt-in 100k/1m benchmark:

```sh
ARCH_NOTEBOOK_CHART_RENDER_BENCH_CASE=/home/sysadmin/tmp/arch-notebook-ui-stress-100k-1m-20261207.case.json \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_DATASET_LABEL='deterministic fictional 100k-entity/1m-link scale stress final candidate' \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=5 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_WARMUPS=3 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_FOCUS_MODE=all-entities-group \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_SHOW_ALL_LABELS=1 \
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
cargo test --release --locked --offline benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --nocapture
```

## Handoff status

Large-focus warmed update and bounded overview: **PASS** within the headless CPU scope. Cold first update: **FAIL** against the 16.7 ms target and remains open for further optimization. Native interaction/GPU/compositor acceptance: **BLOCKED / NOT MEASURED**. The initial pathological 100k individual-selection experiment failed to settle; the focused summary behavior resolves that workload for the production-like group-focus case, but selection UX on a physically rendered window still needs native review.
