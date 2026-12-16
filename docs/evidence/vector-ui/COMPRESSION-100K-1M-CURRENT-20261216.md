# Current-source graph compression stress — 2026-12-16

**Task / owner:** Large-scale graph compression QA / Codex  
**Source commit:** `70ac65370b7f65a5f7ee90d2f9c9c2352a3abdc2` (`codex/ui-00-chart-nested-conditions`)  
**Scope:** Re-run the optimized quotient compression and dense overview gate at current source. The fixture is generated and synthetic; it contains no Clinton corpus data.

## Result

**PASS** — release test passed for a 100,000-entity / 1,000,000-link synthetic graph. The detected quotient had 10,000 communities. The overview rendered 112 screen nodes and 111 of 183 aggregate edges in backbone mode; the all-ties path exposed all 183. Maximum dense overview preparation was 5.182 ms, with a 0.750 ms maximum warmed frame.

A second 10,000-group ring fixture forced screen compression to three nodes and three edges. It accounted for 99,970 folded endpoint pairs and 49,989,999 folded records; 30 pairs and 15,001 records remained visible across the three aggregate edges. All 9,997 members of certified two-edge-cut pairs were reported as folded, with three visible cut members. This is count and cut-signal conservation for this fixture, not preservation of all paths, reachability, or centrality.

The current-source release quotient regression set also passed: 32 passed, 0 failed, 1 opt-in stress test ignored. It includes iterative SCC classification, directed in/out-core oracles, articulation and cut-pair preservation oracles, and a generated Clinton-scale fixture (2,813 entities / 6,173 records) that compressed to 30 rendered nodes with eight protected proxies and seven preserved bridges. The Clinton-scale fixture is generated data, not the retained email corpus.

The full optimized release suite passed on the same Rust source: **294 passed, 0 failed, 22 ignored**, in 32.63 seconds. The ignored set includes opt-in stress tests and tests requiring the retained Clinton case; those gates are reported separately below.

The production community hierarchy worker also passed at 100k entities / 1m links. It generated 50,000 base communities → 8 parent communities, preserving all 100,000 entities. The focused parent exposed 4,938 communities / 9,876 entities / 36,394 boundary ties / 43,460 boundary pairs. The 8-node / 19-edge overview frame measured 11.315 ms cold and 3.571 ms warm. Peak process RSS was 1,415,004 KiB. The exact dirty fingerprint took 1,581.682 ms, while the cached dirty hint took 0.102 μs and UI action guards took 0.038 ms; large-case file actions must continue to use the confirmation path before exact comparison.

## Reproduction

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1
```

Exit code: **0**. Test result: **1 passed, 0 failed, 0 ignored, 315 filtered**, in 3.05 seconds.

The quotient regression command also exited **0**:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline quotient_ -- --nocapture --test-threads=1
```

Observed result: **32 passed, 0 failed, 1 ignored, 283 filtered**, in 1.54 seconds. The emitted generated Clinton-scale diagnostic was `vertices=2813 records=6173 compressed_nodes=39 protected_proxies=8 preserved_bridges=7`; the production quotient diagnostic was `entities=2813 records=6173 detected_base_communities=1251 quotient_vertices=1251 rendered_nodes=30 proxies=2091 visible_bridges=4`.

Full release-suite command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1
```

Exit code: **0**; 294 passed, 0 failed, 22 ignored, 0 filtered, in 32.63 seconds.

Production hierarchy stress command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1
```

Exit code: **0**; 1 passed, 0 failed, 0 ignored, 315 filtered, in 22.67 seconds.

Captured diagnostics:

```text
DENSE_QUOTIENT_BACKBONE_100K entities=100000 links=1000000 communities=10000 screen_nodes=112 page_edges=183 backbone_edges=111 backbone_painted=111 all_ties_painted=183
DENSE_QUOTIENT_SCREEN_FOLD_10K groups=10000 nodes=3 edges=3 folded_pairs=99970 visible_pairs=30 folded_records=49989999 visible_records=15001 folded_cut_members=9997 visible_cut_members=3
DENSE_QUOTIENT_PREP_DIAGNOSTIC max_frame_ms=5.182 dense_overview_ms=0.210 chart_prepare_ms=0.001 scene_setup_ms=0.210 canvas_render_ms=1.662 canvas_panel_ms=1.708 total_update_ms=3.889
DENSE_QUOTIENT_100K entities=100000 links=1000000 communities=10000 visible_nodes=112 source_ties_on_page=240 post_ring_painted_edge_segments=0 max_prepare_frame_ms=5.182 prepare_dense_overview_ms=0.210 max_warmed_frame_ms=0.750 warmed_dense_overview_ms=0.057
DENSE_QUOTIENT_PHASES cold_chart_prepare_ms=0.001 cold_scene_setup_ms=0.210 cold_canvas_pre_scene_ms=0.008 cold_relationship_paint_ms=0.005 cold_entity_paint_ms=0.000 cold_canvas_render_ms=1.662 cold_canvas_panel_ms=1.708 cold_total_update_ms=3.889 warm_chart_prepare_ms=0.001 warm_scene_setup_ms=0.058 warm_canvas_pre_scene_ms=0.005 warm_relationship_paint_ms=0.000 warm_entity_paint_ms=0.000 warm_canvas_render_ms=0.095 warm_canvas_panel_ms=0.119 warm_total_update_ms=0.538
```

## Limits and next step

This is a headless CPU test, not native GPU, compositor, or analyst interaction evidence. The documented retained case `/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json` was absent in this environment, and no NFS/CIFS share was mounted. I invoked the two Clinton-specific ignored tests with the expected path: both exited at the initial file read with `No such file or directory` (cargo exit 101, 0 assertions executed). This is **BLOCKED** by the missing corpus input, not a product assertion failure. Native Wayland display discovery was denied by the sandbox (`failed to create display: Operation not permitted`). The 100k/1m synthetic gate passes; corpus-specific and native visual acceptance remain blocked on their missing inputs/session access.

**Changed paths:** this evidence note and `README.md`.  
**Next action:** rerun the same quotient and hover checks against the retained Clinton case, then review the release binary in the native desktop session.
