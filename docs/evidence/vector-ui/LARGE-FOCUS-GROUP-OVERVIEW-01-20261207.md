# LARGE-FOCUS-GROUP-OVERVIEW-01 — 100k entity / 1m link chart QA

## Handoff

- **Task / owner:** Stress and repair dense focused-chart overview rendering / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline source:** `1638eabb1a8fc78ccf89a944053ca014e3fdc46a`.
- **Candidate source:** `6cf457affeba699bda11046b8dc42a09c19445a7`.
- **Changed product path:** `src/main.rs`.
- **Fixture:** deterministic fictional 100,000 entities / 1,000,000 links; generated and removed by the benchmark itself; 455,593,839 bytes; SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`. No real or Clinton case content is included.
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
7. Stores focus-group coverage once when focus changes and uses a revision number for focused-route cache reuse, avoiding repeated 100k-member HashSet equality scans on chart frames.
8. Makes the benchmark generate its deterministic scale fixture and enforces a <16.7 ms cold first-update target for the production route-culling path.

## Acceptance results

| Gate | Result | Evidence |
| --- | --- | --- |
| Full Rust suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`: exit 0; 182 passed, 0 failed, 4 ignored; 63.44 s on source `6cf457a`. |
| Release workspace check | **PASS** | `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target cargo check --release --locked --offline`: exit 0 on source `6cf457a`. |
| Formatting and whitespace | **PASS** | `cargo fmt --all`, `cargo fmt --all -- --check`, and `git diff --check`: exit 0. |
| 100k/1m all-entity focus benchmark | **PASS for production culling path; comparison path over target** | Self-contained release benchmark at 1440×900, zoom 2, all labels on, 5 measured / 3 warmup frames. Two final assertion-enabled runs: first update with production route culling was 14.084 ms and 16.165 ms (target <16.7 ms); with route culling deliberately disabled for comparison it was 20.241 ms and 21.640 ms. Production-culling warm medians were 7.952/7.555 ms; disabled-culling warm medians 7.300/7.336 ms. The opt-in test fails if the production-culling cold frame reaches 16.7 ms. |
| Visible output size | **PASS, bounded overview** | Both culling variants emitted 4,663 clipped shapes, 13 tessellated primitives, 86,185 mesh vertices and 284,046 mesh indices; benchmark JSON is retained in the follow-up artifact. |
| Route picking probe | **PASS** | 96 route candidates / 30 samples; median 10.712 µs, p95 11.856 µs, maximum 68.332 µs. |
| Follow-up diagnostics | **PASS, CPU scope** | [Primary benchmark JSON](artifacts/LARGE-FOCUS-GROUP-OVERVIEW-02-repeat-20261207.json), SHA-256 `5c7f3772ce123aec036c7d9f679cfe70b99a754816c2b38dcd8bb0963e5bc9fe`; [repeat JSON](artifacts/LARGE-FOCUS-GROUP-OVERVIEW-02-20261207.json), SHA-256 `ede0afaad73bd40689bc343e0f52724a71b3ec1828cdb380ae93ef83de009851`; [phase trace](artifacts/LARGE-FOCUS-GROUP-OVERVIEW-02-20261207.jsonl), SHA-256 `75288592fc08c70531b591296782eb218916024c124e61f71d392acf8930bcca`. Focused-route index preparation is 0.001 ms on the first chart update after caching the coverage result. |
| Native display and GPU/compositor | **BLOCKED / NOT MEASURED** | Headless results cannot validate actual window interaction, GPU use, compositor presentation, or physical frame pacing. |

## Reproduction

The benchmark generates the deterministic fictional fixture in an isolated temporary directory and removes it after the run. Alternatively, set `ARCH_NOTEBOOK_CHART_RENDER_BENCH_CASE` to a compatible fictional case file. Release suite and check:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --release --locked --offline
```

Opt-in 100k/1m benchmark:

```sh
ARCH_NOTEBOOK_CHART_RENDER_BENCH_DATASET_LABEL='deterministic synthetic 100k entities / 1m links' \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=5 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_WARMUPS=3 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_FOCUS_MODE=all-entities-group \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_SHOW_ALL_LABELS=1 \
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
cargo test --release --locked --offline benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --nocapture
```

## Handoff status

Large-focus warmed update, bounded overview and cold first update with production route culling: **PASS** in headless CPU scope across two assertion-enabled runs; the slower run has 0.535 ms of margin. Deliberately disabling route culling for comparison exceeds 16.7 ms and is not the production setting. Native interaction/GPU/compositor acceptance: **BLOCKED / NOT MEASURED**. The initial pathological 100k individual-selection experiment failed to settle; the focused summary behavior resolves that workload for the production-like group-focus case, but selection UX on a physically rendered window still needs native review.
