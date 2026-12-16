# Two-edge quotient cuts in screen-space compression — 2026-12-16

**Task / owner:** Integrate graph-cut structure into dense topology compression / Codex  
**Baseline:** `48afb424e9d3b80be403a91d151355f46d1f377b` on `codex/ui-00-chart-nested-conditions`
**Scope:** Detect exact two-edge cuts in each bridge-connected hierarchy quotient block and carry their signals into merge eligibility, edge ranking, styling, and hover descriptions.

## Behavior

The current pipeline has two reductions. The community detector builds quotient vertices from entity communities; higher hierarchy levels group those communities. The viewport reducer then contracts nearby quotient vertices when a positive directed-modularity merge also passes the conductance guard. It aggregates internal ties on the resulting screen node and retains external ties as displayed edges.

Previously, individual quotient bridges, articulation vertices, proxy anchors, low-relative-strength ties, and negative/zero merge gains could constrain viewport contraction. This missed a common dense-group pattern: two dense communities connected by two independent ties. Neither tie is individually a bridge, though removing the pair disconnects the groups.

For each hierarchy level, production code first finds single-edge bridges and decomposes the simple undirected quotient into bridge-connected blocks. It runs the DFS-based GK-2E-S classifier on each block to find every edge participating in any two-edge cut, independent of relative-strength ranking. The classified cut edges flow through focused induced-quotient recalculation and hierarchy summaries. Screen-space candidates touching a classified edge are not merged; interaction ranking brings them forward; edge hover explains their joint-cut meaning; violet distinguishes these ties from amber single-edge bridges and pink low-strength ties.

The classifier is iterative to avoid recursion depth limits and has no per-block vertex, edge, or candidate caps. It returns a partial-algorithm-invariant status if an expected bridgeless-block invariant fails; it does not silently label an incomplete scan as a negative finding. This is an exact two-edge-cut classifier on a simple undirected quotient, not a general all-pairs minimum-cut solver. It does not prove arbitrary k-edge-connectivity or preserve every shortest path/centrality under visual contraction. The rendered graph remains an aggregate overview; source records remain available in Analysis and Connections.

This is a graph-theoretic guard on a readability-driven quotient, not a formal graph sparsifier with guarantees for distances, arbitrary cuts, or centrality. Each detected cut edge remains represented in the displayed quotient; the classifier does not itself prove preservation of all other graph properties.

Each interaction summary carries whether all bridge-connected blocks satisfied the classifier invariants. Focused induced quotients calculate their own status and replace the parent-level status in the focused view. Hover distinguishes complete cut classification from an invariant failure; violet cut-pair styling is presented as certified only on complete results.

## Verification

| Check | Result |
|---|---|
| `cargo fmt --all` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| Historical bounded-scanner focused tests (prior implementation) | **PASS**, including candidate caps, per-block caps, edge aggregation, and hover wording; these cases are superseded by GK-2E-S and are not current-source evidence |
| Focused classifier test suite, `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline quotient_two_edge_cut -- --nocapture` | **PASS**, exhaustive pair-deletion oracle for every simple graph through six vertices, plus 500 seeded graphs on 7–10 vertices; includes cycle and K143 no-cut regressions |
| Earlier full-suite and 100k/1m performance rows in this note | **Historical only**; those binaries predate GK-2E-S and must not be attributed to current source |

The earlier bounded-scan measurements above are historical and do not describe the current source. Current debug suite and focused oracle tests passed after replacing that scanner. A clean optimized rebuild using `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-gk-target cargo test --release --locked --offline -- --test-threads=1` reached `Compiling arch-notebook v0.1.0` but produced no output for several minutes; it was interrupted (exit 130) and is **BLOCKED**, not a release pass. Existing 100k/1m measurements predate the new classifier and cannot establish its current runtime; a current-source scale recheck was not run. No fresh Clinton corpus or native GPU/pointer visual review ran in this task.

## Current-source release recheck

Source revision under test: baseline `0667d6a46242f1cbf0cd17157ea073d44c908679` plus changes to `src/main.rs` and new `src/edge_connectivity.rs`. Current-source optimized full-suite result: **BLOCKED**, build interrupted at the app crate after a prolonged silent compile. No current-source scale result is available; historic binaries are not evidence for this classifier.

## Graph-theory basis and limits

The implementation ports the GK-2E-S DFS classification for bridgeless simple graphs, applying it independently after bridge decomposition. The implementation is checked against an independent pair-deletion oracle on exhaustive and seeded small graphs. The cited paper reports linear-time behavior and experiments up to million-vertex graphs; those are literature results, not this application's measurements. [Georgiadis, Giannis, Italiano, and Kosinas, “Computing Vertex-Edge Cut-Pairs and 2-Edge Cuts in Practice,” SEA 2021](https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.SEA.2021.20).

## Handoff

- **Changed paths:** `src/main.rs`, new `src/edge_connectivity.rs`, `README.md`, this evidence note.
- **Status:** Algorithm implementation, exhaustive/seeded oracle tests, current-source debug suite, formatting, and whitespace checks **PASS**. Current-source optimized build and 100k/1m scale verification **BLOCKED**. Independent review was not performed. Named-corpus validation and native desktop visual review remain **BLOCKED** by previously recorded source/display availability issues.
- **Next action:** inspect build-resource constraints and rerun optimized suite, then run current-source 100k/1m hierarchy and topology stress before claiming release performance; inspect violet cut-pair rendering and Clinton corpus when available.
