# Directed screen-compression volume oracle — 2026-12-16

**Task / owner:** Validate directed graph volume accounting through screen contraction / Codex
**Baseline:** `fbe9f18ceef17139e8c2d908498b87e0eca2d582` (volume oracle); `45fd3ce0a8a558cf593c30d6acddde02f31dfd55` (bridge oracle); current-source recheck `0315be91e933e74c3722cb0180e58281d20a9f79`
**Scope:** Compare incremental component/internal volumes and bridge preservation under screen contraction with independent graph-theory oracles on exhaustive small graphs.

## Oracle

The regression enumerates all 4,096 subsets of the 12 possible non-self directed arcs on four vertices. For every graph, it runs screen compression, canonicalizes the resulting component roots, and recomputes expected quantities directly from the original arcs:

- component volume is the sum of source-arc in-strength and out-strength for all member vertices;
- internal volume is twice the directed arc weight whose endpoints contract to the same component;
- total component volume equals total source graph degree volume.

The oracle asserts each live root's component and internal volume, requires absorbed non-root entries to be zero, and verifies total volume conservation. This exercises the quantities used by directed modularity and symmetrized conductance, beyond the existing large fixture's endpoint-pair and record-count conservation checks.

A second oracle enumerates all 1,100 undirected simple graphs with zero through five vertices. It recomputes connected-component counts by traversal after removing each source edge; the resulting bridge set must equal the production low-link classifier. It then supplies those bridge labels to screen compression and asserts that no certified bridge's endpoints collapse into one screen node.

## Verification

| Command / check | Result |
|---|---|
| `cargo fmt --all` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::directed_screen_compression_matches_volume_oracle_for_all_four_vertex_digraphs -- --exact --nocapture --test-threads=1` | **PASS**, 1 passed, 0 failed; all 4,096 digraphs checked (0.08 s on first run; 0.03 s on warm rerun) |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::quotient_bridges_match_edge_removal_oracle_and_survive_screen_compression -- --exact --nocapture --test-threads=1` | **PASS**, 1 passed, 0 failed; bridge classification and endpoint protection checked on all 1,100 undirected graphs through five vertices (0.01 s) |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` | **PASS**, full 326-test suite: 301 passed, 0 failed, 25 ignored, 32.85 s |
| Current-source `tests::production_quotient_overview_condenses_one_way_sccs_and_discloses_mixed_groups` release stress | **PASS**, 10,000 DAG vertices / 100,000 arcs → 4 screen nodes; 10,000 SCCs represented, max 5,000 SCCs per node; all 100,000 pairs/records conserved (99,835 folded, 165 visible); maximum UI frame 7.006 ms |
| Current-source `tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links` release stress | **PASS**, 100,000 entities / 1,000,000 links → 112 nodes; 113/113 selected quotient edges matched rendered segments; 6.128 ms maximum preparation frame and 1.107 ms maximum warmed frame; 10k-cycle fold conserved 100,000 pairs and 50,005,000 records |

These are synthetic graph checks. They prove internal graph-volume accounting for the tested directed simple graphs; they do not establish node-compression reachability preservation across SCC boundaries, native GPU rendering, or behavior on the Clinton email corpus.

## Status

**PASS** for exhaustive four-vertex directed volume accounting, exhaustive five-vertex bridge classification and compression protection, and the complete optimized test suite. **OPEN** for large named-corpus validation and native visual/GPU acceptance.

**Changed paths:** `src/main.rs`, `README.md`, this report.
