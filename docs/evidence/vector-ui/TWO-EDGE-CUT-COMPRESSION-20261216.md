# Two-edge quotient cuts in screen-space compression — 2026-12-16

**Task / owner:** Integrate graph-cut structure into dense topology compression / Codex  
**Baseline:** `48afb424e9d3b80be403a91d151355f46d1f377b` on `codex/ui-00-chart-nested-conditions`
**Scope:** Detect bounded exact two-edge cuts in the hierarchy quotient and carry their signals into merge eligibility, edge ranking, styling, and hover descriptions.

## Behavior

The current pipeline has two reductions. The community detector builds quotient vertices from entity communities; higher hierarchy levels group those communities. The viewport reducer then contracts nearby quotient vertices when a positive directed-modularity merge also passes the conductance guard. It aggregates internal ties on the resulting screen node and retains external ties as displayed edges.

Previously, individual quotient bridges, articulation vertices, proxy anchors, low-relative-strength ties, and negative/zero merge gains could constrain viewport contraction. This missed a common dense-group pattern: two dense communities connected by two independent ties. Neither tie is individually a bridge, though removing the pair disconnects the groups.

For each hierarchy level, the scan takes low-relative-strength candidate edges and, for each candidate, removes it from the simple undirected quotient then recomputes bridges. Newly formed bridges are exact partner edges. The candidate and partner are both marked as a two-edge cut pair. These flags flow through focused induced-quotient recalculation and complete hierarchy summaries. Screen-space candidates touching either flagged edge are not merged; the interaction ranking brings them forward; edge hover explains their joint-cut meaning; violet distinguishes these ties from amber single-edge bridges and pink low-strength screening ties.

The scan first finds single-edge bridges and splits the quotient into bridge-connected blocks. It scans each block independently, bounded to 2,048 vertices, 10,000 undirected edges, and 512 low-strength candidate edges. Oversized blocks are skipped while smaller blocks are still analyzed; the level status becomes partial and hover says violet marks are incomplete. This allows a whole graph to exceed the per-block limits while preserving exact pair detection in its smaller dense silos. Detection remains limited to pairs with at least one low-relative-strength candidate. It is not a general all-pairs minimum-cut solver and does not prove arbitrary k-edge-connectivity or preserve every shortest path/centrality under visual contraction. The rendered graph remains an aggregate overview; source records remain available in Analysis and Connections.

This is an incremental graph-theoretic guard on a readability-driven quotient, not a formal graph sparsifier with guarantees for distances, cuts, or centrality. The next algorithmic step is a linear-time all-two-edge-cuts algorithm per bridge-connected block, removing candidate sampling and repeated bridge recomputation. Until then, a giant block that exceeds any cap is intentionally disclosed as partially analyzed.

Each interaction summary now carries whether every eligible bridge-connected block completed the bounded scan. Focused induced quotients calculate their own status and replace the parent-level status in the focused view. Edge hover names which bound caused one or more blocks to be skipped (vertex, edge, or candidate cap), and says violet markings are incomplete. When the scan completes, hover clarifies that it only starts from low-strength candidates, so an unmarked edge is not proof that no cut pair contains it. This avoids presenting missing analysis as a negative finding.

## Verification

| Check | Result |
|---|---|
| `cargo fmt --all` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline quotient_two_edge_cut -- --nocapture` | **PASS**, 1 passed; confirms both members are found and candidate cap is enforced |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline large_dense_quotient_compression_preserves_non_bridge_multi_edge_cuts -- --nocapture` | **PASS**, 1 passed; 250 dense modules retain 498 paired cut ties while all 1,000 vertices remain represented |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::quotient_two_edge_cut_scan_requires_low_strength_candidate_and_respects_bounds -- --exact --nocapture` | **PASS**, 1 passed; checks complete status, all three bounds, skipped status propagation through edge aggregation, and hover wording |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::quotient_two_edge_cut_scan_handles_many_small_edge_connected_blocks -- --exact --nocapture` | **PASS**, 1 passed; 4,800 vertices and 600 candidates exceed whole-graph limits, but all 600 eight-vertex blocks are scanned and all 1,200 paired cut edges are found |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::focused_parent_recomputes_relative_strength_in_its_induced_graph -- --exact --nocapture` | **PASS**, 1 passed; confirms focused induced graph receives its own complete scan status and visible edges preserve it |
| Same two focused commands with `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline ... -- --exact --nocapture` | **PASS**, both tests pass in the optimized build; current source includes the edge-aggregation assertions |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::quotient_two_edge_cut_detection_matches_pair_deletion_oracle_through_six_vertices -- --exact --nocapture` | **PASS**, exhaustive all-pairs deletion oracle matches detected edge-pair set for every simple graph through six vertices; exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | **PASS**, 288 passed, 0 failed, 22 ignored; 100.28 s; exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline` | **BLOCKED**, release compiler process disappeared without emitting an error or producing a test binary; session was interrupted after confirming no cargo/rustc process remained. Prior optimized suite (before the latest test-only oracle addition) passed 287/0/22 ignored. Current-source release verification is still required. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1` | **PASS on prior production source**, 100k entities / 1m links; 50,000 base communities → 8 parents; parent focus 4,938 communities / 9,876 entities / 36,394 boundary ties / 43,460 endpoint pairs and records; 13.018 ms cold and 4.857 ms warm quotient frame; 14.920 s analysis-to-focus; peak RSS 1,434,888 KiB. The base quotient exceeds two-edge scan bounds, so this validates bounded fallback performance rather than exact pair-cut detection at this scale. |

The block decomposition regression is synthetic and headless. It shows coverage beyond per-block limits when the quotient splits into small bridge-connected blocks, but one large dense block still uses the bounded fallback. No fresh Clinton corpus or native GPU/pointer visual review ran in this task. Worst-case repeated bridge traversals near the per-block caps can still be notable; release timing should be measured on target analyst hardware.

## Current-source release recheck

Current-source debug verification: `src/main.rs` SHA-256 `b7143a2f96bbee91883fa62267fac08c40b2fb0e465605c94de5694cbb653b61`; `src/community.rs` SHA-256 `1b6369b214ece68645b09a1f660eeaf69b74bb409af191f9e1982e81483d6a5c`. The current release suite did not produce an executable; no current-source release SHA is available.

## Handoff

- **Changed paths:** `src/main.rs`, `README.md`, this evidence note.
- **Status:** Implementation and debug unit-suite verification **PASS**. Current-source release verification **BLOCKED** after the compiler process disappeared. Independent review was not performed. Named-corpus validation and native desktop visual review remain **BLOCKED** by previously recorded source/display availability issues.
- **Next action:** inspect the violet pair behavior in the native graph UI and run the same checks on the retained Clinton case when its share is available; then collect release-mode timing for quotients near the scan limits.
