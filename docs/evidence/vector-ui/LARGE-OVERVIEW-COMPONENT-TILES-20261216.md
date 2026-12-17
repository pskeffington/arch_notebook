# Large topology overview component tiles — 2026-12-16

**Task / owner:** Condense sparse large overviews while preserving disconnected-component boundaries / Codex
**Initial implementation commit:** `79e8099b7a792cd3f8f1384968b1dfd8ba60e7ba`
**Current iteration:** tile count badges, badge viewport clamping, and a native-sized headless collision check.
**Scope:** Extend large bounded topology LOD from isolate-only marks to centroid-cell summaries of complete small weak components; disclose internal hierarchy pairs separately from screen-folded ties.

## Behavior

When an unfocused overview has more than 500 quotient groups and **Preserve SCCs** is off, each fully visible weak component of at most four quotient vertices can be represented by a component tile at its screen-cell centroid. Tiles sharing a cell summarize multiple disconnected components. Directional ties inside each component remain in the tile's interaction and record counts; no cross-component edge is created. The hover identifies the component tile, reports represented quotient vertices and weak components, and distinguishes internal tie totals from screen-folded ties. Component summaries are disabled in **Preserve SCCs** mode.

This is a coarse overview LOD. It deliberately hides the internal shape of a small component at that zoom; clicking the tile remains the path to inspect its members. Components with hidden members are left ungrouped so the overview does not lose off-screen vertices.

## Synthetic 1,300-group acceptance

The production overview test constructs 1,300 quotient vertices at a deterministic 36-column spatial grid. It contains 98 disconnected directed pairs and 1,104 isolates (1,202 weak components), for 98 directed ties total. On a 1,440 × 900 canvas:

| Mode | Rendered nodes | External edges | Represented vertices | Weak components | Internal ties |
|---|---:|---:|---:|---:|---:|
| Bounded component tiles | 270 | 0 | 1,300 | 1,202 | 98 |
| Preserve SCCs | 1,300 | 98 | 1,300 | 1,202 source weak components | 0 |

The bounded result condenses 79.2% of the input quotient marks while conserving every vertex and tie. It adds no inter-component ties. The strict result keeps disconnected vertices separate and retains the 98 directed pair edges.

Exact test:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::large_topology_overview_summarizes_small_components_without_cross_ties -- --exact --nocapture
```

Observed result: **PASS**, 1 passed, 0 failed; `SMALL_COMPONENT_SUMMARY vertices=1300 disconnected_components=1202 internal_ties=98 screen_nodes=270 external_edges=0`.

## Native capture

![Arch Notebook native sparse-component overview](artifacts/LARGE-OVERVIEW-COMPONENT-TILES-NATIVE-1300-20261216.png)

SHA-256: `ba5fc2bc708d0b95e517da73718838202120dc5fcf8b3b5fbd04a5556d3fff94`

This first native release capture predates component-count badges and shows the unlabelled baseline. The badge iteration capture below was opened on the same deterministic 1,300-entity / 98-relationship fixture before the final viewport clamp. The view reports 1,202 topology communities, 57 on-screen nodes, zero external edges, zero screen-folded ties, and 98 group-internal pairs. This demonstrates the new grouping and disclosure in the app. **Visual readability FAIL:** the canvas remains mostly unlabelled marks and the screenshot shows viewport clipping; this is not yet an analyst-ready overview. No hover/click interaction review was completed.

## Component badge and viewport iteration

Component tiles now display a compact `Nc` badge, where `N` is the number of represented disconnected weak components. The topology compression help and canvas legend explain the badge; hover details retain represented vertex and internal tie totals. Tile badges are clamped inside the graph viewport. A 920 × 738 production chart-frame test verifies the legend and at least one badge are painted, and that the legend fits its clipped canvas. The same test verifies all 270 badge rectangles remain inside the canvas and do not overlap. Output: `NATIVE_VIEWPORT_COMPONENT_TILES nodes=270 badges=270 overlaps=false`. Frame tests first exposed a clipped tile legend and then a clipped combined Graph LOD line at this window size. The tile legend is shortened, and the Graph LOD, tie totals, and edge-reduction status now render on separate lines. A production DAG UI regression also renders at 920 × 738 and checks that the reduction label fits its clip.

A native badge screenshot was captured before the final clamp, when a near-edge badge collision prompted the clamp. It is retained only as iteration evidence, not proof of final native layout:

![Native component-count badge iteration before viewport clamp](artifacts/COMPONENT-TILE-BADGES-NATIVE-PRE-CLAMP-20261216.png)

SHA-256: `73f498be4a8add439bc77a6f1bbb014edba6ffe37540caacc5252448397f1da2`

The 920 × 738 headless graph fixture has 270 nodes and 270 non-overlapping, in-bounds badges, while the earlier app capture reports 57. The test constructs the quotient directly with deterministic grid positions; the app capture uses runtime community detection and force-layout positions. These counts are not a same-input rendering comparison. The latest native recapture was blocked because `XOpenDisplay(:0)` failed after the earlier capture.

## Verification and acceptance status

- **PASS:** Focused production overview and UI-frame tests verify conservation of all 1,300 quotient vertices, 1,202 weak components, and 98 internal ties; no invented cross-component edge; badge painting; tile viewport bounds and non-overlap; and fit of the Graph LOD, tie-count, badge-legend, and DAG-reduction labels at 920 × 738.
- **PASS:** Current full offline Rust suite: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` exited 0; 318 passed, 0 failed, 26 ignored, finished in 102.32 s.
- **PASS:** `cargo fmt --all -- --check`, `git diff --check`, `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline`, and debug build exited 0. Compile check emits 16 existing dead-code warnings.
- **PASS, bounded stress only:** Existing optimized 100k-entity / 1m-link hierarchy stress completed successfully with 100,000 entities, 1,000,000 links, an 8-node / 19-edge top quotient, 10.867 ms cold and 3.507 ms warm quotient frames, and 1,415,220 KiB peak RSS. Run on 2026-12-17 after the Graph LOD line split and before the final shorter backbone-status text: 1 passed, 0 failed, 25.35 s. The only subsequent production-code difference for this metric is that status string; hierarchy and layout code did not change. Command: `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1`. This coarse 8-node parent quotient does not exercise tile-badge collision layout or role-pair reduction; the single timing is diagnostic, not a performance guarantee.
- **PASS:** Offline release build of the latest app source exited 0 with 16 existing dead-code warnings. Binary SHA-256: `3fd33cc054d6bea44cee9c127de6e24d814fe1e35798248bc94f6ff7a20633e7`.
- **PASS, native functional evidence (pre-clamp):** The app showed the component badges and legend; the screenshot reveals a sparse layout with readable component counts but also a near-edge badge collision.
- **PARTIAL:** Current headless checks verify badge text, viewport bounds, and non-overlap at 920 × 738. The corresponding current-source native screenshot is **BLOCKED** because the X display is unavailable. Native hover/click inspection remains undone.
- **FAIL, analyst-readability acceptance:** The app capture still presents the synthetic case as mostly isolated component tiles, without visible contact patterns. This is expected for its 98 disconnected ties and does not validate the densely connected Clinton case.
- **NOT PROVEN:** The deterministic fixture is not the original 10k screenshot fixture. The prior 821-node graph structure was not reproduced, so no direct before/after claim is available.
- **BLOCKED:** Clinton-corpus validation. The corpus was not available in this run.

**Next action:** Restore a usable native display, recapture the clamped badges, and inspect the graph on the original 821-node fixture. Then exercise the mounted Clinton corpus and continue community/proxy grouping refinements against its real contact topology. Do not present this as analyst-readability acceptance until those checks pass.
