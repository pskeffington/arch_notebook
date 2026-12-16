# SCC-aware screen compression — 2026-12-16

**Task / owner:** Integrate directed reachability structure into topology screen compression / Codex  
**Baseline:** `b08d814df46d9a5d83b58c8384c4f19a4bfe2dd3`  
**Candidate:** `2ffbfb8040a3070dfac48ca636d24a4f90a2efac`  
**Scope:** Keep strongly connected component (SCC) boundaries explicit during screen-space contraction of the active hierarchy quotient.

## Change

The topology overview already computes SCC labels from the complete directed quotient arc set. Screen compression now receives those labels and permits a merge only when both vertices belong to the same SCC. Eligible merges must still share a screen cell, avoid protected vertices and cut ties, have positive directed modularity gain, and pass the existing non-worsening conductance check. Exact aggregate directional edge weights continue to be updated after each merge.

This makes the SCC computation an active compression constraint instead of only a hover diagnostic. Distinct SCCs therefore remain separate at the selected hierarchy level, so one-way reachability is not visually presented as mutual reachability. The on-canvas hint and compression help describe the rule.

The same source commit also includes the pending cancellable GraphML/KML import work: cancellation checks are threaded through parsing/materialization, the File menu exposes a cancel action, and a 100k-item UI regression verifies that cancellation leaves the active case unchanged.

## Verification

| Command / check | Result |
|---|---|
| `cargo fmt --all` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::directed_screen_compression_keeps_distinct_sccs_separate -- --exact` | **PASS**, 1 passed; a one-way edge across SCCs stays separate while reciprocal vertices within one SCC can merge |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::directed_screen_compression_uses_aggregated_cross_arcs_after_merge -- --exact` | **PASS**, 1 passed |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::topology_compression_help_explains_graph_invariants_and_summary_limits -- --exact` | **PASS**, 1 passed |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` | **PASS**, 296 passed, 0 failed, 22 ignored; test run 33.23 s |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 1 passed; 100k entities / 1m links, 10k communities, 112 visible screen nodes, maximum preparation frame 5.329 ms; 10k-cycle fold conserved 99,970 folded and 30 visible distinct pairs, and 49,989,999 folded / 15,001 visible records |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` (first run) | **PASS**, 1 passed; 112 visible nodes, maximum preparation frame 5.416 ms |

## Limits / next action

The 100k/1m stress fixture is strongly connected, so it confirms the SCC guard does not regress that dense case but does not measure compression quality on a large quotient with many SCCs. A mostly one-way graph may retain more screen nodes because merging across SCC boundaries is prohibited; that is a deliberate reachability-fidelity tradeoff and needs its own scale gate. The retained Clinton corpus is unavailable on this host, and native visual/GPU review remains open. Next validate SCC-heavy and one-way large graph fixtures for both condensation ratio and frame time, then re-run the topology QA on the real corpus when mounted.

**Changed paths:** `src/main.rs`  
**Status:** **PASS** for SCC boundary enforcement, directed modularity/conductance regressions, full release suite, and strongly-connected 100k/1m frame gate. **OPEN** for SCC-fragmented scale, real corpus, and native rendering.
