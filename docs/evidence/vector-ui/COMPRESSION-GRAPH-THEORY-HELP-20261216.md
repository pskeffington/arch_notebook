# Topology compression graph-theory help — 2026-12-16

**Task / owner:** Integrate graph-theoretic diagnostics into analyst topology compression / Codex
**Baseline:** `125574c64709a9fe3f00dc66011379620cd00079`
**Scope:** Explain topology reductions and report directed strongly connected component (SCC) membership count in compressed node summaries.

The help describes the two reductions in the displayed graph: the directed-modularity community hierarchy and screen-space merges that require positive directed modularity gain without worsening conductance. It lists bridge, articulation, non-trivial k-core, weak-tie, and uniquely paired two-edge-cut constraints. It explains that folded tie and record counts remain inspectable in node details. It also identifies the dense overview backbone as an undirected maximum spanning forest with certified two-edge-cut ties restored, and explicitly says this does not preserve directed reachability, all cycles, shortest paths, or every centrality value. The final instruction directs analysts to zoom or click for finer structure.

The overview now computes directed SCC labels from the complete active hierarchy quotient arc set before screen compression. Each compressed node reports the number of SCCs it spans at that hierarchy level; when the count exceeds one, its hover warns that the visual contraction may overstate reachability. The SCC diagnostic is computed before tie paging, so switching detail pages leaves the node summary stable. Legacy and hand-built quotient snapshots that have distinct endpoint-pair counts but lack directional arc counts are treated as reciprocal, matching existing directed-core fallback behavior rather than disappearing from SCC accounting. This is a diagnostic rather than an SCC-preserving merge rule, so it keeps the existing visual condensation behavior while making directional distortion visible. SCC classification uses iterative Kosaraju passes to avoid recursion on deep cases.

## Verification

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::quotient_strong_components_follow_direction_and_keep_isolates -- --exact` | **PASS**, 1 passed, 0 failed, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::quotient_strong_components_match_mutual_reachability_for_all_graphs_through_four_vertices -- --exact` | **PASS**, 1 passed, exit 0; compares component equivalence with a transitive-closure oracle for every directed graph through four vertices |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::quotient_strong_components_handle_a_hundred_thousand_vertex_chain_iteratively -- --exact` | **PASS**, 1 passed, exit 0; 100,000 vertices, no recursion |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_quotient_graph_coarsens_nodes_and_aggregates_intercommunity_edges -- --exact` | **PASS**, 1 passed, 0 failed, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_screen_compression_maps_base_ties_to_selected_hierarchy_level -- --exact` | **PASS**, 1 passed, exit 0; a missing-direction legacy tie is visible as a reciprocal tie and its quotient endpoints share one SCC |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_screen_compression_conserves_aggregate_counts_across_edge_pages -- --exact` | **PASS**, 1 passed, exit 0; asserts each compressed node's SCC count is identical on the first and second tie pages |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline quotient_ -- --nocapture` | **PASS**, 32 passed, 0 failed, 1 ignored; includes the synthetic 2,813-entity/6,173-record quotient; exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline compression -- --nocapture` | **PASS**, 16 passed, 0 failed, exit 0 |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 1 passed, exit 0; 100k entities / 1m links produced 112 screen nodes, 111/183 backbone ties, 183/183 all ties, maximum preparation frame 6.549 ms; 10k-cycle fold reported 99,970 folded pairs and 49,989,999 folded records |

An earlier help-text-only test from the previous revision passed 1/1; the current SCC test also verifies cycle membership, one-way separation, isolate handling, and the hover warning for a mixed-SCC mark.

**Changed paths:** `src/main.rs`, `README.md`, and this evidence note.
**Status:** PASS for SCC classification, hierarchy fallback, paging invariance, quotient UI regressions, and optimized 100k/1m quotient overview stress. Native desktop review and fresh named-corpus analysis remain unverified.
**Next action:** Continue topology QA on a large real case and verify the display in a native session when available.
