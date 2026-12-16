# Two-edge quotient cuts in screen-space compression — 2026-12-16

**Task / owner:** Integrate graph-cut structure into dense topology compression / Codex  
**Baseline:** `48afb424e9d3b80be403a91d151355f46d1f377b` on `codex/ui-00-chart-nested-conditions`
**Scope:** Detect exact two-edge cuts in each bridge-connected hierarchy quotient block and carry their signals into merge eligibility, edge ranking, styling, and hover descriptions.

## Behavior

The current pipeline has two reductions. The community detector builds quotient vertices from entity communities; higher hierarchy levels group those communities. The viewport reducer then contracts nearby quotient vertices when a positive directed-modularity merge also passes the conductance guard. It aggregates internal ties on the resulting screen node and retains external ties as displayed edges.

Previously, individual quotient bridges, articulation vertices, proxy anchors, low-relative-strength ties, and negative/zero merge gains could constrain viewport contraction. This missed a common dense-group pattern: two dense communities connected by two independent ties. Neither tie is individually a bridge, though removing the pair disconnects the groups.

For each hierarchy level, production code first finds single-edge bridges and decomposes the simple undirected quotient into bridge-connected blocks. It runs the DFS-based GK-2E-S classifier on each block to find every edge participating in any two-edge cut, independent of relative-strength ranking. The classifier also counts each edge's cut-pair partners. Sparse cut pairs where each edge has exactly one partner constrain screen-space contraction; broad cut classes such as a simple cycle remain visible as certified violet interaction metadata without freezing every vertex. This distinction was driven by the 10,000-community ring stress: treating all cut members as hard barriers left 10,000 nodes, while unique-partner barriers allow the ring to condense and retain cut membership counts on the resulting screen nodes. Interaction ranking brings all cut members forward; edge hover explains joint-cut meaning; violet distinguishes cut members from amber single-edge bridges and pink low-strength ties.

The classifier is iterative to avoid recursion depth limits and has no per-block vertex, edge, or candidate caps. It returns a partial-algorithm-invariant status if an expected bridgeless-block invariant fails; it does not silently label an incomplete scan as a negative finding. This is an exact two-edge-cut classifier on a simple undirected quotient, not a general all-pairs minimum-cut solver. It does not prove arbitrary k-edge-connectivity or preserve every shortest path/centrality under visual contraction. The rendered graph remains an aggregate overview; source records remain available in Analysis and Connections.

This is a graph-theoretic guard on a readability-driven quotient, not a formal graph sparsifier with guarantees for distances, arbitrary cuts, or centrality. Every detected cut edge remains accounted for after folding as a visible edge or an internal cut-member count on its screen node. Unique-partner cut pairs are the strong merge barriers; broad classes are disclosed and remain inspectable at source level. The classifier does not prove preservation of other graph properties.

Each interaction summary carries whether all bridge-connected blocks satisfied the classifier invariants. Focused induced quotients calculate their own status and replace the parent-level status in the focused view. Hover distinguishes complete cut classification from an invariant failure; violet cut-pair styling is presented as certified only on complete results.

## Verification

| Check | Result |
|---|---|
| `cargo fmt --all` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| Historical bounded-scanner focused tests (prior implementation) | **PASS**, including candidate caps, per-block caps, edge aggregation, and hover wording; these cases are superseded by GK-2E-S and are not current-source evidence |
| Focused classifier suite, `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline quotient_two_edge_cut -- --nocapture` | **PASS**, 3 passed; exact cut-edge set and unique-partner set match pair-deletion oracle for every simple graph through six vertices and 500 seeded graphs on 7–10 vertices; includes cycle and K143 no-cut regressions |
| Debug `dense_community_quotient_overview_bounds_100k_nodes_and_million_links` | **PASS**, 100k entities / 1m links / 10k ring communities condense to 3 nodes / 3 edges; all pairs and records conserved. Diagnostic cold frame 28.776 ms (over 16.7 ms), warmed frame 8.154 ms. |
| Final-source optimized `dense_community_quotient_overview_bounds_100k_nodes_and_million_links` | **PASS**, 100k entities / 1m links / 10k ring communities forced into a shared screen cell condense to 3 nodes / 3 edges; 99,970 endpoint pairs and 49,989,999 records folded, 30 pairs and 15,001 records stay on visible boundary edges; all 10,000 cut-member ties remain accounted (9,997 internal, 3 visible). Max preparation frame **5.543 ms**, warmed max **1.737 ms**. |
| Final-source optimized full suite, `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` | **PASS**, 288 passed, 0 failed, 22 ignored; 36.36 s |
| Final-source optimized 100k/1m hierarchy worker | **PASS**, 100k entities / 1m links; 50,000 base groups → 8 parents; 4,938 focused groups / 9,876 entities / 36,394 boundary ties / 43,460 pairs and records; cold/warm quotient frames **11.395 / 3.837 ms**; analysis-to-focus 15.481 s; peak RSS 1,414,584 KiB |
| Final-source optimized production topology worker and bounded map, `ARCH_NOTEBOOK_TOPOLOGY_100K_1M_FRAME_BUDGET=1 ... million_link_topology_analysis_runs_in_worker_and_renders_bounded_map` | **PASS**, worker 3.483 s; topology poll max 4.147 ms; complete frame max 6.669 ms; all 100k entities reachable, 88,959 groups / 866,169 interactions / 100k proxies retained; first map draws 48 groups / 48 interactions with sampling disclosed |
| Earlier full-suite and 100k/1m performance rows in this note | **Historical only**; those binaries predate GK-2E-S and must not be attributed to current source |

The earlier bounded-scan measurements above are historical and do not describe the current source. The cut-pair classifier intentionally separates complete cut membership from contraction guards: a pair is a hard screen barrier when each edge has exactly one cut-pair partner. Broad classes such as rings remain exact and disclosed but can fold. Optimized 100k/1m CPU stress checks pass; their frame measurements are headless and do not substitute for native display/GPU/input latency checks. No fresh Clinton corpus or native GPU/pointer visual review ran in this task.

## Current-source release recheck

Source revision under test: baseline `66b8af1575d67cd8a056f42b0a3b0592311dbfcc` plus the source changes committed with this evidence. Final-source debug oracle checks, optimized full suite, forced 10k-ring compression, hierarchy stress, and production topology worker stress **PASS**.

## Graph-theory basis and limits

The implementation ports the GK-2E-S DFS classification for bridgeless simple graphs, applying it independently after bridge decomposition. The implementation is checked against an independent pair-deletion oracle on exhaustive and seeded small graphs. The cited paper reports linear-time behavior and experiments up to million-vertex graphs; those are literature results, not this application's measurements. [Georgiadis, Giannis, Italiano, and Kosinas, “Computing Vertex-Edge Cut-Pairs and 2-Edge Cuts in Practice,” SEA 2021](https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.SEA.2021.20).

## Handoff

- **Changed paths:** `src/main.rs`, new `src/edge_connectivity.rs`, `README.md`, this evidence note.
- **Status:** GK classifier and unique-partner oracle, final-source optimized full suite, dense ring compression and cut-member accounting, 100k/1m hierarchy, production topology worker/map, formatting, and whitespace checks **PASS**. Independent review was not performed. Named Clinton corpus and native desktop visual/GPU review remain open.
- **Next action:** inspect folded cut-member disclosure in the native UI and rerun the classifier against the Clinton case when the retained source is available; continue the larger UX stress goal.
