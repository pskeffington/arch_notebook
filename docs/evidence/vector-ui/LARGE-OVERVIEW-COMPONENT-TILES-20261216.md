# Large topology overview component tiles — 2026-12-16

**Task / owner:** Condense sparse large overviews while preserving disconnected-component boundaries / Codex
**Source commit:** `bffd18ac4dc646f5c3d05f9a4e5a16ae95d07f8e`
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

The native release build opened this deterministic 1,300-entity / 98-relationship case. The view reports 1,202 topology communities, 57 on-screen nodes, zero external edges, zero screen-folded ties, and 98 group-internal pairs. This demonstrates the new grouping and disclosure in the app. **Visual readability FAIL:** the canvas remains mostly unlabelled marks and the screenshot shows viewport clipping; this is not yet an analyst-ready overview. No hover/click interaction review was completed.

## Verification and acceptance status

- **PASS:** Focused production overview test: 1 passed, 0 failed. It conserves all 1,300 quotient vertices, 1,202 weak components, and 98 internal ties; it creates no cross-component edge.
- **PASS:** Current full offline Rust suite: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` exited 0; 317 passed, 0 failed, 26 ignored, finished in 101.38 s.
- **PASS:** `cargo fmt --all -- --check`, `git diff --check`, and `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` exited 0. Compile check emits 16 existing dead-code warnings.
- **PASS, bounded stress only:** Existing optimized 100k-entity / 1m-link hierarchy stress completed successfully with 100,000 entities, 1,000,000 links, an 8-node / 19-edge top quotient, 12.227 ms cold and 3.213 ms warm quotient frames, and 1,441,036 KiB peak RSS. This coarse parent quotient does not measure the component-tile or role-equivalence path; the single timing is diagnostic, not a performance guarantee.
- **PASS, native functional evidence:** Release app opened the synthetic sparse fixture and displayed the counts above. Screenshot artifact hash is recorded above.
- **FAIL:** Native readability acceptance; screenshot still appears sparse/unlabelled and clipped. Native hover/click inspection has not been done.
- **NOT PROVEN:** The deterministic fixture is not the original 10k screenshot fixture. The prior 821-node graph structure was not reproduced, so no direct before/after claim is available.
- **BLOCKED:** Clinton-corpus validation. The corpus was not available in this run.

**Next action:** Improve the actual viewport/layout and meaningful labels for sparse summaries; then conduct native hover/click review on the original 821-node case and run the Clinton corpus when mounted. Do not present this as analyst-readability acceptance until those checks pass.
