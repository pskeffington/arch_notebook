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
