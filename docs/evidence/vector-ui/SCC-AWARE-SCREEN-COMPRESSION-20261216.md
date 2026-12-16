# SCC-aware screen compression — 2026-12-16

**Task / owner:** Integrate directed reachability structure into topology screen compression / Codex
**Baseline:** `5eeb2ce67f0049ca10c035b7e20122ffe5732a1c`
**Candidate:** `787a31c7df7fc1e450993dbf7c0723109ca1b6f0`
**Scope:** Use strongly connected component (SCC) membership to prioritize screen-space merges while retaining large-graph condensation and disclosing reachability aggregation.

## Change

The topology overview computes SCC labels from the complete directed quotient arc set. The screen compressor now sorts same-SCC merge candidates ahead of cross-SCC candidates, then applies its existing positive directed modularity gain, conductance, protected-vertex, weak-tie, bridge, and two-edge-cut rules. Cross-SCC merges remain possible when needed to condense a bounded overview. A compressed node spanning multiple SCCs reports that reachability may be overstated; the on-canvas hint and compression help explain the behavior.

A strict SCC boundary rule was tried first. It preserved reachability boundaries but failed the scale objective on a 100k-vertex / 1m-arc forward DAG: all 100k nodes remained separate. That rule was replaced with SCC-prioritized merging, keeping the fidelity cue while allowing the graph to condense.

The same source commit also includes cancellable GraphML/KML import: cancellation checks run through parsing/materialization, the File menu exposes a cancel action, and a 100k-item UI regression verifies that cancellation leaves the active case unchanged.

## Verification

| Command / check | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::directed_screen_compression_uses_sccs_as_a_merge_priority -- --exact` | **PASS**, 1 passed; directed cross-SCC condensation remains eligible and same-SCC ties are handled |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::topology_compression_help_explains_graph_invariants_and_summary_limits -- --exact` | **PASS**, 1 passed |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` | **PASS**, 296 passed, 0 failed, 24 ignored; test run 35.21 s |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::directed_scc_screen_compression_condenses_one_way_100k_node_band -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 1 passed; 100k vertices, 1m forward arcs, 100k SCCs condensed to 4 screen groups (25,000:1); SCC labeling plus compression took 1,040.942 ms |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::production_quotient_overview_condenses_one_way_sccs_and_discloses_mixed_groups -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 3 consecutive runs; production overview condensed 10k one-way SCCs / 100k arcs to 4 screen nodes, maximum 5k SCCs per node, and the hover disclosed reachability risk. All 100k endpoint pairs, relationship records, and directed-record totals were conserved (99,835 folded + 165 visible). The canvas painted all 3 selected aggregate edges. Direct overview computation was 95.964–112.995 ms; maximum full UI frames were 7.158–9.879 ms and dense-overview frame phases were 0.185–0.253 ms. This confirms rendering and warning behavior, not reachability preservation: the four-node summary intentionally spans SCC boundaries. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 1 passed; 100k entities / 1m reciprocal links retained the 112-node overview; maximum preparation frame 7.084 ms. The 10k-cycle fold conserved 99,970 folded and 30 visible distinct pairs plus 49,989,999 folded and 15,001 visible records |
| Current-source complete optimized suite after adding directional conservation and painted-edge assertions | **PASS**, 299 passed, 0 failed, 25 ignored, 33.38 s |

## Limits / next action

These are generated headless CPU cases. The forward-band and production-overview fixtures are synthetic and force quotient positions into one screen cell to isolate screen compression; they do not run the community hierarchy builder or model real-world proxy distribution. The one-way production fixture does not include edge-cut classification across its generated arcs. SCC-aware modularity and conductance merges preserve graph statistics and disclose mixed SCC membership, but they do **not** preserve reachability when SCCs are merged; use the all-ties detail view or drill down for directed structure. Clinton-corpus QA remains unavailable on this host, and native visual/GPU review remains open. Next run the actual imported corpus through the current hierarchy and SCC-prioritized overview, then inspect multi-SCC hover warnings and cut visibility in a native session.

**Changed paths:** `src/main.rs`, `README.md`, and this evidence note
**Status:** **PASS** for the SCC-priority implementation, full optimized suite, 100k/1m forward-DAG helper stress, production 10k/100k one-way quotient overview with count conservation, and reciprocal 100k/1m overview frame gate. **OPEN** for real-corpus and native rendering acceptance.
