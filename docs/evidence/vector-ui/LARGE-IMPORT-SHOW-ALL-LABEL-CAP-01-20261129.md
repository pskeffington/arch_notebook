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
| Previous optimized 10k/100k overview | **PASS, superseded by hybrid sampler result** | Earlier release-profile run: median frame construction 83.2 ms / 82.8 ms and tessellation 1.24 ms / 1.20 ms. The later hybrid sampler result below is the current candidate evidence. |
| Previous optimized Clinton case | **PASS, superseded by hybrid sampler result; aggregate only** | Earlier release-profile run: median frame construction 18.2 ms / 18.9 ms and tessellation 0.88 ms / 1.26 ms. The later hybrid sampler result below is current. |
| Current hybrid sampler 10k/100k overview | **PASS, measured** | Source commit `ce4d469cf6b34c7d44d410526706332db3bad8ba`; release harness, 2 warmups + 5 samples per culling mode: median frame construction 71.3 ms / 71.1 ms and CPU tessellation 1.12 ms / 1.11 ms. Both produce 20,350 shapes, 94,350 vertices, and 152,895 indices. The 24-route pick probe median is 3.44 μs (30 scans). See [hybrid sampler report](DENSE-ROUTE-SAMPLE-ALIAS-01-20261129.md) and [aggregate artifact](artifacts/LARGE-IMPORT-SHOW-ALL-LABEL-CAP-01-20261129.json). |
| Current hybrid sampler Clinton case | **PASS, measured; aggregate only** | 2,813 entities / 6,173 records; release harness, 2 warmups + 5 samples: median frame construction 17.0 ms / 17.1 ms and CPU tessellation 0.87 ms / 0.87 ms. Both variants produce 5,982 shapes, 36,216 vertices, and 65,097 indices. The 24-route pick probe median is 2.83 μs (30 scans). Only the case hash and aggregate metrics are retained. |
| Current hybrid sampler Clinton topology regressions | **PASS** | 2 tests passed: 48 sampled groups, 47 contact pairs, 1,315 represented records, crossing count 23→3. Production-pane frame medians: 16.1 ms with the topology map displayed and 15.7 ms hidden; CPU tessellation medians 0.44 ms / 0.33 ms. 20 samples per mode. |
| Retained Clinton topology regressions | **PASS** | `clinton_case_topology` with the local case path: 2 passed. The production analysis pane represents 1,315 records across 48 groups / 47 contact pairs; sampled crossings fall 23→3. Its 20-sample median frame is 99.4 ms with the topology view shown and 91.8 ms without it. |
| Full Rust suite on hybrid sampler source | **PASS** | `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target cargo test --locked --offline`, exit 0: 124 passed, 0 failed, 3 ignored. |
| Locked offline application check | **PASS** | `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target cargo check --workspace --locked --offline`, exit 0. |
| Rust formatting and whitespace | **PASS** | `cargo fmt --all` and `git diff --check`, exit 0. |
| Dense route picking regression | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_route_picking_is_limited_to_rendered_sample_and_keeps_selected_link -- --nocapture`, exit 0. |
| Current hybrid sampler release-profile benchmark build | **PASS, supersedes earlier build timeouts** | Both 10k/100k and Clinton release-profile harnesses compiled and ran on source commit `ce4d469cf6b34c7d44d410526706332db3bad8ba`; optimized application SHA-256 `4df439b1ddcdd68ab4c392626f7ce6acdc0839e70cfe87d9d825dee928376f61` matches the installed launcher. See [launcher acceptance](../deployment/LOCAL-INSTALL-21-hybrid-sampler-refresh-20261129.md). |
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

The large-chart all-label request no longer forces 100,000 full route and label shapes into one frame. On the current hybrid sampler source, the 10k/100k overview frame median is about 71 ms; this does **not** establish smooth interaction or a frame-rate guarantee. Native screenshot and input review remain blocked: Wayland access is denied, X11 cannot open `:0`, and Spectacle aborts in this execution context. The old saved screenshot is from a prior render and is not current-candidate evidence. Exact candidate benchmarks, topology tests, installer acceptance, and aggregate sampler comparisons are linked above; repeat native interaction review when a capture/input path is available.
