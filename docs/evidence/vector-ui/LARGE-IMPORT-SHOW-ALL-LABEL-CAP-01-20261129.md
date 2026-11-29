# Large import all-label override cap — 2026-11-29

## Handoff

- **Task / owner:** large-scale chart UI QA and repair / Codex implementation session.
- **Repository:** `arch-notebook`, branch `codex/ui-00-chart-nested-conditions`.
- **Baseline commit:** `4774d2f31367c3e432fc19fb4c4f97e47443bbc9`.
- **Scope:** 10k-entity / 100k-relationship chart with **View → Show all relationship labels** enabled; dense route rendering and label-callout bounds.
- **Fixture:** fictional `/tmp/arch-notebook-dense-10k.case.json`, SHA-256 `8f7127eee91ab5ea912e0865755202f3b05b35d0347012774c056ddd948318a8`.
- **Risk:** an explicit all-label request bypassed dense route sampling and stalled the frame loop while producing nearly one million clipped shapes.

## Reproduction and repair

The first probe exposed a zero-warmup bookkeeping bug in the opt-in benchmark, which was corrected before collecting the baseline. The completed before-fix debug-profile run produced 956,918 clipped shapes, 22,235,038 tessellated vertices, and 69,009,807 indices in both route-culling variants. Frame construction was 3.626 s / 3.731 s and egui CPU tessellation was 2.594 s / 2.426 s. Those costs are sufficient to make the desktop appear frozen. Each is a single sample with no warmup, not a stable benchmark estimate.

The production fix keeps the explicit label override on every route only for cases with at most 2,000 relationships. Above that existing dense-chart threshold, the renderer keeps its bounded zoom-dependent route sample and applies the override to labels on those sampled routes. A canvas notice explains the cap, the View menu tooltip describes the behavior, the status line no longer claims that every visible relationship label was rendered, and label geometry no longer reserves capacity for all 100,000 links. Exact records remain available in Connections.

A second stress pass found that whole-chart group focus bypassed the same sampler, emitting 956,919 shapes and taking 4.35–4.61 s for frame construction plus 3.10–4.15 s tessellation. The route cap now applies to large path, source, and group focuses too. It fills the zoom-sized budget from focused relationships first, adds overview sample routes when budget remains, and keeps the selected relationship in the sample. Dense nodes remain compact while focus colors remain visible. A canvas notice identifies a focused route sample.

The opt-in headless benchmark gained a show-all switch and a zero-warmup-safe sample counter so this branch can be stressed and reproduced. These controls exist only in the test build.

The dense overview also used to scan all 100,000 relationship records for route click cycling and nearest-route picking, including routes omitted from the rendered sample. Both interactions now receive the rendered route indices and scan only those routes. A 10k/100k probe confirmed that the pointer resolves to the test route, returns only sampled routes, and returns two nearby candidates from a 24-route sample. Thirty debug-profile scans had a 114.9 μs median. A focused regression with 2,001 parallel links confirms that the selected link remains in the render and pick sample.

## Acceptance

| Check | Result | Evidence |
| --- | --- | --- |
| 10k/100k explicit all-label request before repair | **FAIL reproduced** | Both culling variants: 956,918 shapes, 22,235,038 vertices, 69,009,807 indices; frame build 3.626 s / 3.731 s and CPU tessellation 2.594 s / 2.426 s. Single observation per variant. |
| 10k/100k explicit all-label request after repair | **PASS, bounded overview** | One debug-profile frame per culling variant: 20,354 shapes, 94,773 vertices, 154,629 indices; frame update 779.2 ms / 753.5 ms and CPU tessellation 6.8 ms / 6.0 ms. The two route-culling variants draw identical output because the dense sample is chosen before that toggle. |
| Retained Clinton case with explicit all-label request | **PASS, bounded overview** | 2,813 entities / 6,173 relationships; both variants render 5,982 shapes, 36,162 vertices and 64,881 indices. Single debug-profile sample per variant: frame update 131.3 ms / 122.3 ms and CPU tessellation 3.1 ms / 2.9 ms. The report stores only aggregate counts/timings and the case SHA-256; no case content is included. |
| 10k/100k whole-chart group focus before repair | **FAIL reproduced** | Both culling variants: 956,919 shapes and 22,235,354 vertices; frame build 4.615 s / 4.351 s and CPU tessellation 4.148 s / 3.102 s. Single sample per variant. |
| 10k/100k whole-chart group focus after repair | **PASS, focused routes bounded** | Both variants render 20,459 shapes, 94,934 vertices and 154,965 indices; frame build 800.3 ms / 824.0 ms and CPU tessellation 9.2 ms / 6.0 ms. Focused and selected routes are sampled within the 24-route 1× budget. |
| 10k/100k route click cycling and nearest-route picking | **PASS, sampled routes only** | 24 route candidates; 30 repeated pick probes resolved the test route and returned only rendered routes. Median scan 114.9 μs, p95 129.7 μs. The 2,001-parallel-link selected-route regression passes. |
| Current-source optimized 10k/100k overview | **PASS, measured** | Release-profile harness, 2 warmups + 5 samples per culling mode: median frame construction 83.2 ms / 82.8 ms; median CPU tessellation 1.24 ms / 1.20 ms. Both produce 20,354 shapes, 94,753 vertices, and 154,599 indices. The 24-route pick probe median is 4.84 μs (30 scans). This headless CPU benchmark excludes presentation and input latency. |
| Current-source optimized Clinton case | **PASS, measured; aggregate only** | 2,813 entities / 6,173 records; release-profile harness, 2 warmups + 5 samples: median frame construction 18.2 ms / 18.9 ms and CPU tessellation 0.88 ms / 1.26 ms. Both variants produce 5,982 shapes, 36,162 vertices, and 64,881 indices. 24-route pick probe median 6.13 μs. Only the local case hash and aggregate metrics are retained. |
| Current-source optimized Clinton topology regressions | **PASS** | 2 tests passed: 48 sampled groups, 47 contact pairs, 1,315 represented records, crossing count 23→3. Production-pane frame medians: 18.3 ms with the topology map displayed and 17.9 ms hidden; CPU tessellation medians 0.46 ms / 0.35 ms. 20 samples per mode. |
| Retained Clinton topology regressions | **PASS** | `clinton_case_topology` with the local case path: 2 passed. The production analysis pane represents 1,315 records across 48 groups / 47 contact pairs; sampled crossings fall 23→3. Its 20-sample median frame is 99.4 ms with the topology view shown and 91.8 ms without it. |
| Full Rust suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`, exit 0: 122 passed, 0 failed, 3 ignored. |
| Locked offline application check | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline`, exit 0. |
| Rust formatting and whitespace | **PASS** | `cargo fmt --all` and `git diff --check`, exit 0. |
| Dense route picking regression | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_route_picking_is_limited_to_rendered_sample_and_keeps_selected_link -- --nocapture`, exit 0. |
| Current-source optimized release test build | **BLOCKED** | Two release-profile benchmark rebuild attempts timed out at 120 s and 180 s during test-binary compilation, before running the benchmark. No optimized binary was produced for this source change. |
| GPU, compositor, input-to-display latency, native chart interaction | **NOT MEASURED / BLOCKED** | Headless egui CPU benchmark only; no current-source native interaction trace or GPU presentation metric. |

Benchmark command:

```sh
ARCH_NOTEBOOK_CHART_RENDER_BENCH_CASE=/tmp/arch-notebook-dense-10k.case.json \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=1 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_WARMUPS=0 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_SHOW_ALL_LABELS=1 \
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
  cargo test --locked --offline \
  benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --nocapture
```

The retained Clinton case probe used the same command and flags with `ARCH_NOTEBOOK_CHART_RENDER_BENCH_CASE=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json` and `ARCH_NOTEBOOK_CHART_RENDER_BENCH_DATASET_LABEL='Clinton corpus-derived local case; aggregate metrics only'`. It exited 0; no email content was saved to Git.

The retained Clinton topology regressions were run with:

```sh
ARCH_NOTEBOOK_CLINTON_CASE_PATH=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json \
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
  cargo test --locked --offline clinton_case_topology -- --ignored --nocapture
```

Whole-chart group focus used the synthetic 10k/100k fixture with:

```sh
ARCH_NOTEBOOK_CHART_RENDER_BENCH_CASE=/tmp/arch-notebook-dense-10k.case.json \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_DATASET_LABEL='synthetic 10k/100k stress case; group focus' \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=1 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_WARMUPS=0 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_FOCUS_MODE=all-entities-group \
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
  cargo test --locked --offline \
  benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --nocapture
```

The current-source optimized overview and route-picking benchmark used 5 measured iterations and 2 warmups:

```sh
ARCH_NOTEBOOK_CHART_RENDER_BENCH_CASE=/tmp/arch-notebook-dense-10k.case.json \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_DATASET_LABEL='synthetic 10k/100k current release QA' \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=5 \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_WARMUPS=2 \
CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target \
  cargo test --release --locked --offline \
  benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --nocapture
```

The retained Clinton case used the same release-profile benchmark, all-label switch, 5 iterations, and 2 warmups. The output excludes email content and records only aggregate counts, timings, and the case SHA-256. Its production topology checks used:

```sh
ARCH_NOTEBOOK_CLINTON_CASE_PATH=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json \
CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target \
  cargo test --release --locked --offline clinton_case_topology -- --ignored --nocapture
```

Raw before/after, synthetic and Clinton release benchmarks, group-focus and topology results, and debug/release dense-picking measurements: [`LARGE-IMPORT-SHOW-ALL-LABEL-CAP-01-20261129.json`](artifacts/LARGE-IMPORT-SHOW-ALL-LABEL-CAP-01-20261129.json), SHA-256 `0872c9aac9497ba3052413e0ba4f02865695ef4afc5e1da63608056a5924e806`.

## Result and next action

The large-chart all-label request no longer forces 100,000 full route and label shapes into one frame. The repaired headless result remains CPU-bound at roughly 0.77 s for frame construction on this 10k-entity fixture, so it does **not** establish smooth interactive rendering or a frame-rate guarantee. Current-source native visual/input review remains blocked until a usable compositor/input capture is available. Re-run the suite, benchmark, and native review on the final candidate commit.
