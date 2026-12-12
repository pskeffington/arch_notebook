# Large chart UI acceptance — 2026-12-12

## Scope and source

- **Task:** Continue large-scale chart/UI Q/A after topology graph coarsening.
- **Owner:** implementation session.
- **Source commit:** `9bcc9d7755bf28ae394e518f2e1bfd1fb61500a0` (`codex/ui-00-chart-nested-conditions`).
- **Changed paths in the tested source:** none during these runs; evidence and README update follows.
- **Fixtures:** generated synthetic 100,000-entity / 1,000,000-link case. This is scale/workflow evidence, not Clinton-corpus evidence.
- **Build profile:** optimized release tests, offline and locked; LTO disabled and codegen-units set to 8 for the test harness.
- **Target directory:** `/tmp/arch-notebook-target`.

## Results

| Acceptance path | Result | Observed evidence |
|---|---|---|
| Production community analysis and bounded topology panel | **PASS**, exit 0 | Analysis completed in 4,489.384 ms; 100,000 reachable entities, 88,959 communities, 866,169 community interactions, 100,000 proxy candidates; UI sample bounded to 48 groups and 48 interactions. Maximum complete frame 16.029 ms, just under the 16.7 ms target. |
| Pointer pan/zoom, entity selection, drag, and neighbor expansion | **PASS**, exit 0 | Max action frames: pan press 3.327 ms, release 3.795 ms, zoom 3.707 ms, select press 2.956 ms, release 3.422 ms, settle 3.878 ms. Entity drag update 1.730 ms. Expanding 20 neighbors across 1m links took 26.771 ms over 7 progress frames; max progress frame 2.757 ms. |
| File → Open, load and first complete chart frame | **PASS**, exit 0 | Generated file 455,593,839 bytes, SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`; loaded 100,000 entities and 1,000,000 links in 2,177 ms. Loading UI used 416 frames, max 0.632 ms; first complete chart frame 5.359 ms. |

## Exact commands

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline million_link_topology_analysis_runs_in_worker_and_renders_bounded_map -- --ignored --nocapture
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline large_chart_pointer_pan_zoom_and_selection_remain_responsive -- --ignored --nocapture
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline file_menu_opens_and_renders_100k_entity_1m_link_case -- --ignored --nocapture
```

All three focused opt-in tests passed. The topology frame result is a pass with little headroom; rerun on a native display and a Clinton-scale loaded case before treating that margin as stable. The generated 456 MB File → Open case is removed by the test cleanup; its digest is retained above for reproducibility, but the data itself is synthetic.

## Limitations / next action

- Headless CPU only; GPU, compositor, native pointer behavior, and visual contrast were not tested.
- Clinton mailbox PDF/database/case processing and Qwen inference were not exercised here.
- This validates the generated 100k/1m chart workflow and does not establish semantic completeness for real correspondence.
- Next: run the same load, analysis, and interaction checks on the retained Clinton case when its mount is available; inspect the UI natively and profile the 16.029 ms topology frame to create more margin.

## Import and repeatability follow-up

Additional optimized release runs on the same source commit:

| Acceptance path | Result | Observed evidence |
|---|---|---|
| Cancel File → Open while loading 100k/1m case, then replace it | **PASS**, exit 0 | Cancellation returned in 0 ms at worker stage 3; the replacement loaded with 8 entities and 8 links. The generated source fixture was 455,593,839 bytes. |
| GraphML import of 100k items without blocking the UI | **PASS**, exit 0 | 10,000 nodes + 90,000 edges; 5,066,856 input bytes; elapsed 5,936 ms over 2,421 UI frames; max UI frame 9.369 ms. |
| Reject a 100k-item truncated GraphML import without changing active chart | **PASS**, exit 0 | 5,066,855 input bytes; failure returned in 211 ms over 78 UI frames; max UI frame 3.857 ms; active chart remained 5 entities / 5 links. |
| Repeat production 100k/1m topology analysis | **PASS**, exit 0 | 100,000 reachable; 88,959 groups; 866,169 interactions; 48 sampled groups/interactions; analysis 3,980.172 ms; max complete frame 7.338 ms. Earlier run max was 16.029 ms, both below 16.7 ms. |

Exact commands:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline file_menu_cancels_100k_entity_1m_link_case_load -- --ignored --nocapture
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline graphml_import_applies_100k_items_without_blocking_the_ui -- --ignored --nocapture
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline graphml_ui_rejects_large_truncated_import_without_mutating_active_chart -- --nocapture
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline million_link_topology_analysis_runs_in_worker_and_renders_bounded_map -- --ignored --nocapture
```

The repeated topology frame spread (7.338–16.029 ms) passes but shows limited worst-case headroom. The GraphML import suite covers XML parsing/import on the synthetic fixture; it does not validate external producer interoperability. Real-corpus and native/GPU work remains open.

## Delimited-import acceptance

- **Result:** **PASS**, exit 0 — `desktop_delimited_import_applies_50k_entities_and_500k_links_from_worker`.
- **Observed:** 29,427,833-byte generated input; 50,000 entities and 500,000 links applied in 2,122 ms including worker and application; maximum progress-poll frame 10.191 ms.
- **Command:**

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline desktop_delimited_import_applies_50k_entities_and_500k_links_from_worker -- --ignored --nocapture
```

This remains generated-data desktop import evidence; it does not validate a specific real-world CSV schema or corpus content.

## Retained-corpus availability check

The expected local inputs were checked without opening their contents:

- `/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json`: **missing**.
- `/home/sysadmin/Research.Databases/TRANSCRIBE/hillary-clinton-emails-august-31-release.pdf`: **missing**.
- `findmnt -t nfs,nfs4,cifs`: no matching mount in this runtime.

Therefore current-head Clinton-case chart testing is **BLOCKED / NOT RUN**; older Clinton acceptance reports remain historical evidence only. Resume the real-corpus test once the TRANSCRIBE share is mounted in this runtime.

## Native startup probe

- Generated a fictional 10,000-entity / 30,000-link sparse case at `/tmp/arch-notebook-native-10k.case.json` (SHA-256 `be06fe7d72b1df3704e26a9b3cf0e792aa3de39e5b36066c7175b66f49fbebbe`).
- Launching with Wayland failed: `WinitEventLoop ... WaylandError(Connection(NoCompositor))`.
- Launching through X11 fallback with temporary `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_CACHE_HOME`, and `XDG_STATE_HOME` succeeded; `xwininfo` observed an `Arch Notebook · Link Analysis` 1440×900 window.
- **Visual review: BLOCKED / NOT PASS.** `spectacle` aborted and ImageMagick/FFmpeg could not capture the X display. The app instance was closed after the probe; no screenshot or visual rendering claim is made.

## Per-panel topology frame diagnostics

A current-source release stress repeat with `ARCH_NOTEBOOK_CHART_DIAGNOSTICS` enabled passed: analysis elapsed 3,872.770 ms, maximum complete frame 8.412 ms, 88,959 groups and 866,169 interactions from the synthetic million-link case, with 48 sampled groups/interactions. Across 64 diagnostic samples, maximum UI CPU submit times were 7.407 ms for chart canvas, 2.182 ms for Analysis, 2.022 ms for Most Connected, and 1.696 ms for the left panel. Largest complete app-update diagnostic was 12.250 ms; maximum complete frame measured by the test was 8.412 ms (the diagnostic stream includes pre-stress setup frames and is not the same sample window). The one-time `most_connected_worker_snapshot` value of 18.135 ms is accumulated CPU across batched snapshot preparation, not one frame; maximum individual batch was 1.889 ms. These measurements do not include GPU/compositor presentation. Aggregated metrics and raw JSONL SHA-256 are in [`LARGE-CHART-UI-PANEL-DIAGNOSTICS-20261212.json`](artifacts/LARGE-CHART-UI-PANEL-DIAGNOSTICS-20261212.json); raw diagnostic data remained under `/tmp`.

## High-detail chart and timeline stress

- **Result:** **PASS**, exit 0 — `benchmark_headless_chart_ui_and_tessellation_cpu` on the generated 100k-entity/1m-link fixture.
- **Scenario:** all relationship labels enabled, timeline visible, 2× zoom, 1440×900 viewport; 5 warmups and 20 measured samples per culling configuration.
- **Observed:** 96 visible route candidates, 4,004 clipped shapes, 87,417 mesh vertices. Culling-enabled max first-frame update was 10.138 ms, warmed update median/p95/max 3.476/3.785/4.125 ms, and tessellation median/p95/max 1.117/1.336/1.494 ms. Culling-disabled control max first-frame update was 12.296 ms, warmed update max 4.381 ms, tessellation max 1.373 ms. No speedup claim is made from these results; this run tests bounded all-label behavior alongside the timeline.
- **Evidence:** [`LARGE-CHART-HIGH-DETAIL-20261212.json`](artifacts/LARGE-CHART-HIGH-DETAIL-20261212.json), fixture SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`.
- **Boundary:** this is the dense source-chart detail path without detected quotient graph state, headless CPU timing only. It does not replace topology-view, native visual, or real-corpus acceptance.

## Full-chart focus with high detail

- **Result:** **PASS**, exit 0 — `benchmark_headless_chart_ui_and_tessellation_cpu` with the entire 100,000-entity group focused, all relationship labels enabled, timeline visible, at 2× zoom.
- **Observed:** 96 visible route candidates, 4,676 clipped shapes, and 88,313 mesh vertices. With route culling, first-frame update was 9.624 ms; over 20 warm samples update median/p95/max was 4.633/5.018/5.446 ms, and tessellation median/p95/max was 1.695/2.481/2.547 ms. The no-culling control first frame was 12.595 ms, with 5.631 ms max warm update and 2.508 ms max tessellation. No culling speedup is inferred from this run.
- **Evidence:** [`LARGE-CHART-FULL-FOCUS-20261212.json`](artifacts/LARGE-CHART-FULL-FOCUS-20261212.json), using the same generated fixture digest as the high-detail test.
- **Boundary:** headless CPU source-chart detail path without detected quotient graph state; no GPU, compositor, visual quality, or Clinton-corpus claim.

## Repeated high-zoom refresh

- **Result:** **PASS**, exit 0 — `large_chart_zoom_refresh_frames_remain_responsive` on generated 100k-entity/1m-link data.
- **Observed:** 20 zoom steps to 3×; max interaction frame 6.050 ms (median 3.695 ms, p95 5.809 ms); final geometry was ready in 9.525 ms; 34,998 entities were visible at final zoom, with 4,169 rendered shapes.
- **Evidence:** [`LARGE-CHART-ZOOM-REFRESH-20261212.json`](artifacts/LARGE-CHART-ZOOM-REFRESH-20261212.json).
- **Boundary:** headless CPU refresh evidence only; GPU/presentation, native visual review, and Clinton corpus remain open.
