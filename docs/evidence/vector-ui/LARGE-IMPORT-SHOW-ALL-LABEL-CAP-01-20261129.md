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

The opt-in headless benchmark gained a show-all switch and a zero-warmup-safe sample counter so this branch can be stressed and reproduced. These controls exist only in the test build.

## Acceptance

| Check | Result | Evidence |
| --- | --- | --- |
| 10k/100k explicit all-label request before repair | **FAIL reproduced** | Both culling variants: 956,918 shapes, 22,235,038 vertices, 69,009,807 indices; frame build 3.626 s / 3.731 s and CPU tessellation 2.594 s / 2.426 s. Single observation per variant. |
| 10k/100k explicit all-label request after repair | **PASS, bounded overview** | One debug-profile frame per culling variant: 20,354 shapes, 94,773 vertices, 154,629 indices; frame update 768.4 ms / 776.3 ms and CPU tessellation 8.9 ms / 6.2 ms. The two route-culling variants draw identical output because the dense sample is chosen before that toggle. |
| Retained Clinton case with explicit all-label request | **PASS, bounded overview** | 2,813 entities / 6,173 relationships; both variants render 5,982 shapes, 36,162 vertices and 64,881 indices. Single debug-profile sample per variant: frame update 148.0 ms / 131.0 ms and CPU tessellation 2.8 ms / 2.9 ms. The report stores only aggregate counts/timings and the case SHA-256; no case content is included. |
| Retained Clinton topology regressions | **PASS** | `clinton_case_topology` with the local case path: 2 passed. The production analysis pane represents 1,315 records across 48 groups / 47 contact pairs; sampled crossings fall 23→3. Its 20-sample median frame is 85.8 ms with the topology view shown and 81.7 ms without it. |
| Full Rust suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`, exit 0: 122 passed, 0 failed, 3 ignored. |
| Locked offline application check | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline`, exit 0. |
| Rust formatting and whitespace | **PASS** | `cargo fmt --all` and `git diff --check`, exit 0. |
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

Raw before/after and Clinton aggregate measurements: [`LARGE-IMPORT-SHOW-ALL-LABEL-CAP-01-20261129.json`](artifacts/LARGE-IMPORT-SHOW-ALL-LABEL-CAP-01-20261129.json), SHA-256 `1575f7c2bad6ee37dfa983844e370f83202b29815a9ba6bd83c02ed327be68cd`.

## Result and next action

The large-chart all-label request no longer forces 100,000 full route and label shapes into one frame. The repaired headless result remains CPU-bound at roughly 0.77 s for frame construction on this 10k-entity fixture, so it does **not** establish smooth interactive rendering or a frame-rate guarantee. Current-source native visual/input review remains blocked until a usable compositor/input capture is available. Re-run the suite, benchmark, and native review on the final candidate commit.
