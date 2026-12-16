# SCC-preserving compression and edge-backbone reachability — 2026-12-16

**Task / owner:** Preserve directed reachability through strict screen-node contraction and overview edge reduction / Codex
**Baseline:** `703c34018b3d4ae6dcfe6381c744e6e9d88674d4`  
**Implementation commit:** `54415672a1898ea17ef42e6d5e26e20b8d5c9fc7`
**Scope:** Preserve reachability through strict node contraction and through a sparse directed edge backbone, including when the detail table shows only a page.

## Invariant

With **Preserve SCCs** enabled, the screen compressor may contract adjacent vertices only when their directed SCC labels match. On a complete bounded quotient, the dense cyclic edge backbone keeps outward and inward spanning arborescences inside each SCC and a transitive reduction of the SCC condensation DAG. Thus paths inside an SCC and paths between SCCs remain represented. The contraction itself also retains every ordered pair's reachability after vertices are remapped to their compressed nodes.

The full graph backbone is computed from worker-built hierarchy summaries before the 240-edge detail page is selected. If the graph has more than 16,384 screen nodes, more than 250,000 directed arcs, or incomplete summaries, the exact full-graph reducer declines. A dense DAG detail page can still use a page-local transitive reduction; incomplete cyclic pages and oversized graphs use the forest fallback, with no full-graph reachability claim. This is not a distance, shortest-path, centrality, or all-cycles preserving sparsifier.

## Verification

| Command / check | Result |
|---|---|
| `cargo fmt --all` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::quotient_strong_components_match_mutual_reachability_for_all_graphs_through_four_vertices -- --exact --nocapture` | **PASS**, 1 test passed; exhaustively compared SCC labels and all-pairs reachability through 4 vertices |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::directed_scc_screen_compression_condenses_one_way_100k_node_band -- --ignored --exact --nocapture --test-threads=1` | **PASS**, debug stress: 100,000 vertices / 1,000,000 arcs; bounded mode → 4 screen nodes in 9,822.230 ms; SCC-preserving mode → 100,000 nodes in 2,803.937 ms |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::strict_cyclic_overview_uses_scc_condensation_reachability_backbone -- --exact --nocapture` | **PASS**, complete cyclic graph keeps all-pairs reachability in strict mode; bounded and incomplete-page paths do not claim the guarantee |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::production_cyclic_scc_overview_preserves_reachability_with_sparse_backbone -- --exact --nocapture` | **PASS**, production overview retained exact reachability across 5 visible nodes with fewer edges |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::production_paged_cyclic_scc_overview_keeps_full_graph_backbone_separate_from_detail_page -- --exact --nocapture` | **PASS**, headless chart painted the global cyclic backbone; analyst switched to 240-tie detail page, paged to 60 ties, then returned to backbone. Full quotient has 25 nodes / 300 ties; selected cyclic backbone is fewer than 240 edges |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::scc_condensation_reachability_backbone_reduces_a_10k_node_strong_component -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 10,000 nodes / 100,000 directed arcs → 19,000 selected edges; reduced graph remained one SCC; 123.864 ms in debug |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::production_quotient_overview_condenses_one_way_sccs_and_discloses_mixed_groups -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 10,000 nodes / 100,000 arcs; bounded mode → 4 nodes with all pairs/records conserved; strict mode → 9,999-edge full-graph backbone from 100,000 source ties plus a separate 240-edge detail page; strict overview build 819.762 ms debug; complete debug canvas-frame peak 40.538 ms, overview phase 0.807 ms |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_ -- --test-threads=1` | **PASS**, 47 passed, 0 failed, 4 opt-in stresses ignored |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` | **PASS**, exit 0; existing dead-code warnings |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::production_paged_cyclic_scc_overview_keeps_full_graph_backbone_separate_from_detail_page -- --exact --nocapture` | **BLOCKED**, Cargo printed `Compiling arch-notebook` but its session lost the process before producing a binary; no release test result (or pass) is claimed |

The exhaustive test enumerates 4,166 directed simple graphs with self-loops excluded (1, 1, 4, 64, and 4,096 graphs for 0 through 4 vertices). For every graph, it computes the original transitive closure, applies the production SCC-preserving screen compressor, contracts and remaps the arcs, runs the SCC-condensation backbone reducer, and compares reachability for every original ordered pair. Existing modularity and conductance guards remain active in the compression pass.

The full-summary test confirms the backbone is built before the detail page is cut to 240 ties. The strict 10k-node DAG selects 9,999 edges from 100,000 complete source ties; its all-ties action still opens the bounded page, while the default overview can paint the graph-wide selected backbone. The headless chart test also pages through the 300-tie cyclic detail list and resets to page zero when the analyst restores the full backbone.

**Status:** **PASS** for the exhaustive composed reachability oracle, strict cyclic reduction, summary-before-pagination integration, the headless chart page/backbone flow, the 10k-node / 100k-arc production DAG backbone, and the 10k-node strongly connected scale stress. All reported new timings are debug-build measurements; optimized release performance is **BLOCKED** by the disappearing compiler process, and native visual/GPU acceptance remains open. Clinton-corpus QA is not run because the corpus and research share are unavailable in this host session.

**Changed paths:** `src/main.rs`, this report, and `README.md`.
