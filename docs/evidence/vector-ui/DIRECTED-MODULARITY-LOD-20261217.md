# Directed modularity score by hierarchy level — 2026-12-17

**Task / owner:** Connect topology LOD to its graph-theory objective / Codex  
**Baseline:** `8e404a340dffc8e007321f3f5bd94c5214e7439a` on `codex/ui-00-chart-nested-conditions`
**Scope:** Directed modularity calculation for emitted hierarchy levels and parent-focused induced graphs, chart disclosure, known-value tests, and 100k/1m worker/frame stress.

## Change

The hierarchy now computes directed Leicht–Newman modularity for every emitted partition. For a level with (M) distinct directed arcs, the score is

`Q = Σ_c (L_c / M - Kout_c × Kin_c / M²)`

where `L_c` is the arc weight internal to group `c`; `Kout_c` and `Kin_c` are that group's outgoing and incoming arc strengths. Undirected records contribute one arc each way. Repeated records do not inflate this structural score. Coarser-level scores use the exact weighted quotient arcs, which preserve the source arc totals.

The chart labels the value **HIERARCHY MODULARITY** and shows three decimals beside the source-to-screen LOD counts. At the source overview, Q is calculated on the complete source graph. After a parent is selected, Q is recomputed from the parent's induced graph (internal arcs plus arcs between selected hierarchy vertices); it is labeled “focused graph.” It remains pending until the asynchronous focus worker has complete data, and the score is suppressed when the selected vertices do not cover the selected base communities exactly. A regression checks that two reciprocal pairs score Q=-0.250 together while one selected pair scores Q=-0.500 in its own induced graph. No score is shown for graphs with no structural arcs. Help text describes Q as fit to the directed configuration null model and warns that it is not a confidence score or affiliation claim; modularity has resolution limits. Q does not score viewport folds or claim that screen compression preserves shortest paths or centrality.

## Verification

All commands ran in `/tmp/arch-notebook-remote-candidate`; build artifacts used `/tmp/arch-notebook-target`.

| Check | Result |
|---|---|
| `community::tests::directed_modularity_matches_disconnected_reciprocal_pairs` | **PASS**; two isolated reciprocal pairs score Q=0.5, one merged group Q=0, and an edgeless graph has no score |
| `community::tests::directed_hierarchy_reports_modularity_from_distinct_arcs` | **PASS**; the hierarchy reports Q=0.5 for the fixture and duplicate records leave both partition and score unchanged |
| `tests::large_topology_overview_summarizes_small_components_without_cross_ties` | **PASS**; the 920 × 738 production frame paints the hierarchy score and fits the score, LOD, tie, and tile labels |
| `tests::focused_hierarchy_modularity_uses_induced_arcs_and_labels_scope` | **PASS**; the source and parent-induced scores differ as expected, and the chart scope label follows the selected graph |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline focused_hierarchy_modularity_uses_induced_arcs_and_labels_scope -- --nocapture` | **PASS**, 1 passed, 0 failed |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | **PASS**, 321 passed, 0 failed, 26 ignored, 104.21 s; rerun on final pushed source `f0c21c0fefac18ebea910036f29540a3651234c4` |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, source `7ce5d540f765777ed265fda58d214af3b003ea8f`; 100k entities / 1m links, two levels (50,000 → 8 groups), 8 quotient nodes / 19 edges; 7.606 ms cold / 3.272 ms warm quotient frame; 1,415,100 KiB peak RSS |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 100k entities / 1m-link fixture / 10k hierarchy groups; 46 visible nodes, all 47 of 47 selected quotient edges painted; peak preparation frame 6.559 ms, warmed frame 0.979 ms. The forced single-cell 10k-group contraction retained exact totals for all 100,000 endpoint pairs, records, and cycle cut-pair members while rendering 2 nodes / 1 edge. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::hub_skew_and_parallel_records_preserve_structural_topology_at_scale -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 100k entities / 1m records / 100k unique pairs; 100 hubs, 100 proxies and all 100 articulation entities remain explicit; 100 quotient nodes / 100 edges; 8.478 ms cold / 2.652 ms warm; peak RSS 801,600 KiB. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::production_quotient_overview_condenses_one_way_sccs_and_discloses_mixed_groups -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 10k source SCCs / 100k directed arcs; bounded mode renders 4 nodes with up to 5k SCCs per node, strict mode retains 10k nodes and emits a 9,999-edge reachability backbone; release canvas frame 10.107 ms. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::directed_scc_screen_compression_condenses_one_way_100k_node_band -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 100k singleton SCCs / 1m one-way arcs; bounded contraction compresses to 4 screen nodes (25,000:1) in 1,057.996 ms, while strict SCC mode retains 100k nodes in 720.167 ms. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::file_menu_opens_and_renders_100k_entity_1m_link_case -- --ignored --exact --nocapture --test-threads=1` | **PASS**, File → Open → first complete graph frame for a generated 100k-entity / 1m-link JSON case (455,593,839 bytes; SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`). Load and analysis took 20.821 s and 17.131 s respectively while 709 loading frames remained responsive; slowest loading update 0.856 ms; first complete frame 4.776 ms after 32 ms geometry wait; topology frame 2.039 ms. Temporary fixture directory was removed by test cleanup. |

The debug version of the hierarchy-worker 100k/1m test passed at the prior source commit; its frame timing was 39.139 ms cold / 12.767 ms warm, which is not used as a release performance gate. The first isolated-target rerun after parent-focused modularity was added was blocked before test execution when recompiling dependencies exhausted `/tmp` (exit 101); that temporary target was removed. Reusing the existing release target succeeded. The initial 10k-community overview and one-way SCC stress attempts exposed two stale test parsers: each selected the second arrow in the expanded `GRAPH LOD` label (entities → base groups → selected-level groups → rendered nodes) and tried to parse “base groups” as the node count. Both tests now parse the final arrow segment. The optimized reruns passed; these were test expectation defects, and no product compression defect was found.

## Acceptance and remaining work

- **PASS:** score calculation matches known directed modularity values and is invariant to duplicate records.
- **PASS:** the selected hierarchy score appears in the production chart, with a narrow-window fit regression.
- **PASS:** optimized 100k/1m analysis and quotient rendering complete below the 16.7 ms frame target with the focused-score follow-up.
- **PARTIAL:** scale data is synthetic. The real Clinton mailbox corpus and native desktop display remain unavailable, so analyst readability on those inputs is unverified.
- **OPEN:** continue dense-import readability and topology review against the actual Clinton case when available; do not interpret Q as evidence of real-world affiliation.
