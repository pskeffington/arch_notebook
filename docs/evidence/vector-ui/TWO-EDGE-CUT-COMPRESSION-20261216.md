# Two-edge quotient cuts in screen-space compression — 2026-12-16

**Task / owner:** Integrate graph-cut structure into dense topology compression / Codex  
**Baseline:** `9dc7442373c7bdbfa09c11bcb9f51cf8a2757363` on `codex/ui-00-chart-nested-conditions`  
**Scope:** Detect bounded exact two-edge cuts in the hierarchy quotient and carry their signals into merge eligibility, edge ranking, styling, and hover descriptions.

## Behavior

The current pipeline has two reductions. The community detector builds quotient vertices from entity communities; higher hierarchy levels group those communities. The viewport reducer then contracts nearby quotient vertices when a positive directed-modularity merge also passes the conductance guard. It aggregates internal ties on the resulting screen node and retains external ties as displayed edges.

Previously, individual quotient bridges, articulation vertices, proxy anchors, low-relative-strength ties, and negative/zero merge gains could constrain viewport contraction. This missed a common dense-group pattern: two dense communities connected by two independent ties. Neither tie is individually a bridge, though removing the pair disconnects the groups.

For each hierarchy level the new scan takes low-relative-strength candidate edges and, for each candidate, removes it from the simple undirected quotient then recomputes bridges. Newly formed bridges are exact partner edges. The candidate and partner are both marked as a two-edge cut pair. These flags flow through focused induced-quotient recalculation and complete hierarchy summaries. Screen-space candidates touching either flagged edge are not merged; the interaction ranking brings them forward; edge hover explains their joint-cut meaning; violet distinguishes these ties from amber single-edge bridges and pink low-strength screening ties.

The scan is deliberately bounded: at most 2,048 quotient vertices, 10,000 undirected edges, and 512 low-strength candidates. Above any bound it returns no two-edge-cut flags; bridge, articulation, low-strength, positive-modularity and conductance logic remains. Detection is exact within those bounds for pairs that include a low-relative-strength candidate. It is not a general all-pairs minimum-cut solver and does not prove arbitrary k-edge-connectivity or preserve every shortest path/centrality under visual contraction. The rendered graph remains an aggregate overview; source records remain available in Analysis and Connections.

Each interaction summary now carries whether its hierarchy level completed the bounded scan. Focused induced quotients calculate their own status and replace the parent-level status in the focused view. Edge hover names the exact reason a scan was skipped (vertex, edge, or candidate cap), and says violet markings are incomplete. When a scan completes, hover clarifies that the algorithm only starts from low-strength candidates, so an unmarked edge is not proof that no cut pair contains it. This avoids presenting missing analysis as a negative finding.

## Verification

| Check | Result |
|---|---|
| `cargo fmt --all` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline quotient_two_edge_cut -- --nocapture` | **PASS**, 1 passed; confirms both members are found and candidate cap is enforced |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline large_dense_quotient_compression_preserves_non_bridge_multi_edge_cuts -- --nocapture` | **PASS**, 1 passed; 250 dense modules retain 498 paired cut ties while all 1,000 vertices remain represented |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::quotient_two_edge_cut_scan_requires_low_strength_candidate_and_respects_bounds -- --exact --nocapture` | **PASS**, 1 passed; checks complete status, all three bounds, skipped status propagation through edge aggregation, and hover wording |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::focused_parent_recomputes_relative_strength_in_its_induced_graph -- --exact --nocapture` | **PASS**, 1 passed; confirms focused induced graph receives its own complete scan status and visible edges preserve it |
| Same two focused commands with `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline ... -- --exact --nocapture` | **PASS**, both tests pass in the optimized build; current source includes the edge-aggregation assertions |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | **PASS**, 286 passed, 0 failed, 22 ignored; 90.41 s; exit 0 |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` | **PASS**, 286 passed, 0 failed, 22 ignored; 34.60 s; exit 0 |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 100k entities / 1m links; 50,000 base communities → 8 parents; parent focus 4,938 communities / 9,876 entities / 36,394 boundary ties / 43,460 endpoint pairs and records; 10.110 ms cold and 3.919 ms warm quotient frame; 14.724 s analysis-to-focus; peak RSS 1,409,864 KiB. The base quotient exceeds two-edge scan bounds, so this validates bounded fallback performance rather than exact pair-cut detection at this scale. |

The large regression is synthetic and headless. No fresh Clinton corpus or native GPU/pointer visual review ran in this task. The scan bounds cap repeated bridge traversals for predictable graph sizes; worst-case work at the caps can still be notable, so release timing should be measured on target analyst hardware.

## Current-source release recheck

After the full suite and large stress completed, source was commit `202ab177bd2f0f90cb0ce27aed9727bde11e572c`. Release test executable SHA-256: `8402cea4f49917b705d721aafa7167bc9aacce952dcf335d4a24980ee073d6ab`. Source SHA-256: `src/main.rs` `b49d1ac1fcf7f249e912bc7c14325087e9c216a1e8051c6bb67397de0b0117a7`; `src/community.rs` `1b6369b214ece68645b09a1f660eeaf69b74bb409af191f9e1982e81483d6a5c`.

The follow-up disclosure implementation and focused assertions are on top of that recheck. Current working source SHA-256: `src/main.rs` `33d32c25368bd057d12bd6b60b7db5c5ecc0240237a9c3cc9280e6d613917aac`; optimized test executable SHA-256: `ddc041a3f89c78308c5ecfdeb088115067915673bf70fc4869d63f34ae27fea7`. Both the full debug/release suites had passed after the production status disclosure was added; the two focused tests were rerun against this exact executable after the final test-only assertions were added.

## Handoff

- **Changed paths:** `src/main.rs`, `README.md`, this evidence note.
- **Status:** Implementation and unit-suite verification **PASS**. Independent review was not performed. Named-corpus validation and native desktop visual review remain **BLOCKED** by previously recorded source/display availability issues.
- **Next action:** inspect the violet pair behavior in the native graph UI and run the same checks on the retained Clinton case when its share is available; then collect release-mode timing for quotients near the scan limits.
