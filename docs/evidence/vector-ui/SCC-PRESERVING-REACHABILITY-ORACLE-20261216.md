# SCC-preserving compression reachability oracle — 2026-12-16

**Task / owner:** Verify graph reachability through strict screen-node contraction / Codex  
**Baseline:** `703c34018b3d4ae6dcfe6381c744e6e9d88674d4`  
**Scope:** Compose the production SCC classifier and screen compressor, then compare all-pairs directed reachability before and after compression on every directed simple graph through four vertices.

## Invariant

With **Preserve SCCs** enabled, the screen compressor may contract adjacent vertices only when their directed SCC labels match. The graph-theory invariant tested here is stronger than “no screen node contains multiple SCCs”: after contracting eligible same-SCC vertices and remapping all original arcs to the resulting quotient, every original ordered vertex pair must retain exactly the same reachability result. This includes reachability within a contracted node (represented by reflexive quotient reachability) and between distinct SCCs.

This check isolates the node contraction stage. It does not establish that the cyclic maximum-spanning-forest edge overview preserves directed paths, nor that any compression preserves shortest paths, centrality, or all cycles.

## Verification

| Command / check | Result |
|---|---|
| `cargo fmt --all` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::quotient_strong_components_match_mutual_reachability_for_all_graphs_through_four_vertices -- --exact --nocapture` | **PASS**, 1 test passed; exhaustively compared SCC labels and all-pairs reachability through 4 vertices |

The test enumerates 4,166 directed simple graphs with self-loops excluded (1, 1, 4, 64, and 4,096 graphs for 0 through 4 vertices). For every graph, it computes the original transitive closure, applies the production SCC-preserving screen compressor, contracts and remaps the arcs, computes the quotient transitive closure, and compares reachability for every original ordered pair. Existing modularity and conductance guards remain active in the compression pass.

**Status:** **PASS** for this exhaustive small-graph reachability invariant. Large-scale performance, native visual/GPU acceptance, and Clinton-corpus QA remain separate gates. The standard graph-edge overview can still omit directed paths in cyclic mode; use the full-ties view or drill into groups when path-level analysis is needed.

**Changed paths:** `src/main.rs`, this report, and `README.md`.
