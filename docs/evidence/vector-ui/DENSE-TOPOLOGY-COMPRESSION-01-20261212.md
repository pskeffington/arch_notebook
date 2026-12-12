# Dense chart topology compression — 2026-12-12

## Topology-first layout follow-up

- **Source commit:** `bec6483e44ab4d2208217a570a11327c4af0174d`.
- **Changed paths:** `src/main.rs`, `src/layout.rs`, `README.md`, this report.
- **What changed:** when dense view has a completed community analysis and quotient layout, it paints communities as graph vertices and aggregated inter-community interactions as weighted, directed edges. It no longer paints spatial entity bins or source-record route samples in that view. A deterministic force layout runs in the existing analysis worker, uses logarithmically scaled relationship-record weights, and stores normalized positions separately from saved entity coordinates. Vertex size reflects member count; an amber ring indicates a community that contains proxy entities; clicking a vertex focuses its exact members.
- **Compression interpretation:** the 32 px bins still support the pre-analysis dense overview and focused-group rendering. After detection, compression uses the graph quotient: each detected community collapses to one vertex, and all cross-community records for a community pair aggregate to one interaction edge. Edge direction and record multiplicity remain represented. The detector is exploratory; the quotient layout does not claim that communities are verified real-world groups or that proxy rings equal formal betweenness centrality.
- **Visibility limit:** the chart paints at most 240 rank-ordered interaction edges per page, with **← Ties** and **More ties →** controls for paging through the full interaction list. The page is ordered by relationship-record count. Edges with an endpoint outside the current viewport are still culled; zoom or pan to their vertices. Exact source records remain inspectable in Analysis/Connections.
- **Validation:** `cargo fmt --all` passed; `cargo check --locked --offline --tests` passed; focused `dense_chart_paints_community_quotient_edges_instead_of_sampled_routes` passed; `community_` tests passed except that first run exposed the stale chart-title assertion, corrected fixture/title regression then passed individually. `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --release --locked --offline --tests` passed. `git diff --check` passed.
- **Full debug suite:** **FAIL**, exit 101 — 215 passed, 1 failed, 19 ignored. `graphml_ui_rejects_large_truncated_import_without_mutating_active_chart` exceeded its strict frame budget at 26.525 ms. Isolated repeat also failed at 37.957 ms. This is the existing GraphML failure path, not topology rendering; prior run evidence describes it as machine-sensitive. The failure is retained as a failure rather than waived.
- **Large-scale paint validation:** **BLOCKED**. The opt-in release test binary build stopped producing output and had no active cargo/rustc process; interrupt returned 130. The release-profile type-check succeeded, but it does not establish runtime frame performance. Re-run `dense_community_quotient_overview_bounds_100k_nodes_and_million_links` in a functioning release test build before accepting a 16.7 ms budget claim for this topology-first renderer.
- **Native/GPU and Clinton corpus validation:** **BLOCKED / NOT RUN**. No native rendering/GPU evidence or Clinton mailbox is available in this run.
- **Edge paging follow-up, source commit:** `aef3283529ca70ce371458716a0f24f5a0925323`.
- **Edge paging change:** added ranked Previous/More controls to the chart topology toolbar. Community pairs are paged in 240 interaction slices; viewport culling still applies within each page. The full edge inventory remains visible in the Analysis pane.
- **Edge paging validation:** `cargo fmt --all -- --check`, `git diff --check`, `cargo check --locked --offline --tests`, `dense_quotient_edges_keep_direction_and_bound_visible_interactions`, and `dense_chart_paints_community_quotient_edges_instead_of_sampled_routes` all passed. The page-selection test checks the next slice retains the records beyond the initial 240.
- **Next action:** complete the 100k/1m topology paint stress on this source; inspect node drill-down and edge paging on a native display and Clinton-scale corpus.

## Task and source

- **Task / owner:** Large-scale chart Q/A and topology-aware node compression; implementation session.
- **Repository / branch:** `arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline commit:** `99f36d29f6a69ce4d145387bf3deb24e243cad4d`.
- **Scope:** Explain and extend dense chart node compression; add chart-level entry to community detection and regression coverage.
- **Build output:** `/tmp/arch-notebook-target`.

## How compression works

Before this change, dense node compression binned visible entities into fixed 32-pixel screen cells. A cell rendered as a count-scaled mark; links were sampled in a separate pass. The chart did not use detected graph structure.

The chart now exposes **Detect communities** beside a dense chart. Community detection remains an explicit worker action. Once available, visible entities in each screen cell are partitioned by the existing exploratory community assignment. Up to four marks are drawn per cell; when more communities occupy a cell, the three largest remain distinct and the rest are combined into a mixed mark. Mark color represents the community, marker size/count represents the entities, and amber rings mark proxy entities that contact multiple detected communities. Individually selected entities remain individually painted. The community summary and exact interactions remain in Analysis.

The current detector is a heuristic partition of recorded links. These colors and proxy rings do not assert real-world affiliation or betweenness centrality. **This is not yet a quotient graph:** the dense chart still samples original relationship routes separately and does not render aggregated edges between compressed groups. That is the next graph-theoretic integration step; the UI currently reports cross-community link totals while Analysis provides exact interaction details.

## Changes

- Added a dense-chart community detection action and compact status summary.
- Kept detection asynchronous and existing worker invalidation clears stale dense summaries when community results arrive.
- Extended cell marks to retain community counts, proxy counts, and bounded mixed-group behavior.
- Added regression coverage for community/proxy encoding, the per-cell cap, and chart-level action visibility.
- Documented semantics and the quotient-graph limitation in `README.md`.

## Validation

Commands run from the source tree, before committing these changes:

```sh
cargo fmt --all
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline --tests
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_entity_ -- --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline large_entity_only_chart_condenses_overview_and_reveals_selected_entity -- --nocapture
```

- `cargo fmt --all`: **PASS**, exit 0.
- `cargo check --locked --offline --tests`: **PASS**, exit 0.
- Dense entity tests: **PASS**, 6 passed, 0 failed. Includes 100k-entity worker churn; observed 951 marks for 100,000 visible entities after selection/focus changes.
- Large entity-only chart action test: **PASS**, 1 passed, 0 failed; confirms the dense chart exposes the community action and does not draw all 10,000 entity labels.
- Optimized release repetition: **BLOCKED / NOT RUN TO COMPLETION**. The command session stopped reporting and its cargo/rustc process was no longer present; it was interrupted with exit 130. Do not treat this as a release-profile pass.
- Native display/GPU review: **BLOCKED**; no successful native app launch or visual inspection was completed in this session.

## Handoff

- **Outcome:** Debug build and focused headless UX checks pass. Quotient-graph aggregation and native graph visual review remain open.
- **Risk:** This change improves structural encoding of compressed nodes but does not yet solve the user's concern that the large chart reads as a matrix. Aggregated inter-group ties, edge weights, and a hierarchical/coarsenable graph layout are still needed to make topology drive the overview.
- **Next action:** Render quotient vertices as a dedicated layout instead of adding edges over the spatial summary; test on the Clinton-scale graph and inspect on a native display before claiming topology visualization readiness.

## Quotient-edge integration follow-up

This follow-up uses the existing community interaction table as a graph quotient. Visible community vertices are anchored at the screen-space centroid of their currently visible members. The chart draws at most 240 highest-volume visible interactions, ordered by the detector's existing record-count ranking. Edge width and opacity scale with relationship-record count; arrowheads preserve each direction count, while hover text exposes total records, distinct endpoint pairs, and forward/reverse/undirected record counts. In this mode, sampled individual routes are suppressed so the overview does not mix incompatible levels of aggregation. Original links remain available in Analysis/Connections.

The chart still overlays a spatial entity summary with community-centroid edges. This creates a topology-readable overview but is not yet a clean multilevel layout: centroid vertices may not align with the cell marks, edge crossings can remain dense, and the 240-edge cap can omit lower-volume connections. The next refinement should give quotient vertices their own bounded/coarsenable layout and preserve access to omitted edges through interaction/zoom.

Focused tests added for visible-community centroid placement and bounded quotient-edge selection preserving record, direction, and distinct-pair counts. The optimized validation and current source commit are recorded below.

### Optimized large-chart validation

- **Baseline/source branch:** `codex/ui-00-chart-nested-conditions`, based on `68e80ef0062e487c7ee0c91b2f67cc1651efdde2`.
- **Changed paths:** `src/main.rs`, `README.md`, this evidence note, `artifacts/DENSE-TOPOLOGY-COMPRESSION-100K-20261212.log`.
- **Commands:** `cargo fmt --all -- --check`; `git diff --check`; `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline --tests`; `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline`.
- **Final full optimized suite:** **PASS**, exit 0 — 215 passed, 0 failed, 19 ignored, 17.13 s. The GraphML UI rejection test passed in this final run. A preceding full release run had one transient CSV inspection-cancel status assertion failure; that test passed alone, and the full suite passed on repeat.
- **Focused headless UX checks:** chart paints the community quotient edge instead of sampled source routes; marker annotation rules omit singleton “1” labels; quotient-edge hit testing picks the nearest segment; weighted interaction sampling preserves direction/record/pair counts. These focused tests passed. The 1,500-entity render test verifies the community-graph status and the painted weighted edge.
- **Large synthetic quotient stress:** opt-in release test `dense_community_quotient_overview_bounds_100k_nodes_and_million_links`, repeated four times on the final source. Each run rendered 100,000 entities, 1,000,000 source links, 10,000 synthetic communities, 3,968 visible community centroids, and the full 240-interaction edge budget (240 edge strokes, 240 arrow paths, plus community endpoint circles). Preparation maxima: **13.442–13.881 ms**. Warmed update plus tessellation maxima: **9.022–10.634 ms**. The test enforces the 16.7 ms cap for both phases; all four runs passed. See the [raw stress run log](artifacts/DENSE-TOPOLOGY-COMPRESSION-100K-20261212.log).
- **Responsiveness refinement:** chart-position and dense-overview workers yield periodically while mapping entities. Singleton communities no longer paint redundant count labels. Arrowheads are one path each, and quotient vertices combine fill/outline in one shape. Before shape consolidation, a repeat reached 17.909 ms warmed; after consolidation, the final four strict-gate repeats stayed below budget.
- **Synthetic-fixture boundary:** the 100k/1m stress case uses the repository's generated graph for entity/link scale and a generated 10k-community ring for quotient-edge paint load. Its interaction list is injected for rendering stress; this run does **not** claim that community detection produced those 10k groups from one million links. The existing 100k-entity/100k-record asynchronous community-analysis test passed separately in the full suite.
- **Debug-suite note:** an earlier full debug run (before the final worker/marker refinements) had one strict timing failure in `graphml_ui_rejects_large_truncated_import_without_mutating_active_chart` (44.303 ms during the suite; 25.717 ms on isolated rerun). This path is outside dense chart rendering. The optimized final suite passed the GraphML test. A final full debug-suite rerun was not performed.
- **Native visual/GPU and Clinton-corpus validation:** **BLOCKED / NOT RUN** in this session. All chart visuals and frame numbers above are headless CPU measurements using synthetic graphs.

### Final handoff

- **Outcome:** The dense overview renders community centroids as quotient vertices and bounded cross-community weighted edges with direction arrows. Exact interaction records remain available in Analysis. The release stress target passed four times on the final candidate.
- **Remaining graph-design work:** the quotient graph currently uses the geometric centroid of visible members rather than a dedicated topology layout. Edge selection favors high-volume interactions; lower-volume interactions are omitted from the 240-edge view until the analyst changes viewport/zoom. Native review and Clinton-corpus comparison are still outstanding.
- **Next action:** Validate on the Clinton-scale case when mounted, then implement a topology-first multilevel layout with zoom/drill-down for omitted quotient edges and evaluate crossings/analyst navigation on a native display.


## Screen-space graph coarsening follow-up

- **Source:** current candidate on `codex/ui-00-chart-nested-conditions`; source commit is recorded in the Git commit that contains this section.
- **Graph-theory integration:** detected communities form the first-level quotient vertices. The detector is the repository's deterministic, single-level greedy modularity local-move heuristic (undirected, unweighted unique pairs, gamma 1.0); it is not Louvain/Leiden, and link direction/type/date/confidence do not affect that partition. The quotient graph keeps each community pair's record, endpoint-pair, and directional counts. Its deterministic force layout uses weighted quotient interactions and does not rewrite saved entity coordinates.
- **Visual compression:** at a given zoom, quotient vertices landing in the same 40 px screen-space cell coalesce into a display node. The display node retains its member communities, total entities, proxy-entity count, and the interaction/record counts that become internal to it. Cross-cell interactions aggregate into weighted directed edges. Clicking a single-community node focuses its members; clicking a merged node zooms toward it so the analyst can resolve the next level. The UI labels tie totals as page-scoped because it renders only the current 240 ranked interaction slice; Previous/More controls navigate the ranked interaction list. Exact record data remains available through Analysis/Connections.
- **Large-scale validation:** `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --nocapture` — **PASS**, exit 0. Generated fixture: 100,000 entities, 1,000,000 links, 10,000 synthetic quotient communities. Current run coarsened to **56 visible nodes**; the ranked page retains **240 quotient interactions** (viewport culling and aggregation yield 5 counted edge-related paint shapes in this synthetic layout), maximum preparation frame **11.130 ms**, maximum warmed update+tessellation **3.441 ms** (16.7 ms caps). Synthetic graph and injected quotient; it does not claim the detector generated those 10,000 groups from the million links.
- **Full optimized suite:** `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline` — **PASS**, exit 0; **217 passed, 0 failed, 19 ignored**, 16.07 s. The ignored set includes retained-corpus tests and separate opt-in import/desktop scale checks.
- **Regression addressed:** the first full-suite run found `dense_chart_paints_community_quotient_edges_instead_of_sampled_routes` waiting for a source-space geometry worker even though topology mode bypasses that geometry. Removing the irrelevant helper wait made the test exercise the topology render path directly; the focused test then passed, as did the full suite.
- **Other checks:** `cargo fmt --all -- --check`, `git diff --check`, and `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline --tests` — **PASS**, exit 0.
- **Unverified:** native display/interaction and GPU timing; real Clinton mailbox corpus run in this session. This stress uses headless CPU rendering and synthetic input.
- **Next:** inspect node coarsening/zoom and page navigation on a native display and run the retained Clinton chart case when mounted; compare whether the graph structure remains legible at its observed density.

## Structural edge-weight refinement — 2026-12-12

The quotient force layout now weights community-to-community attraction by the number of **distinct unordered entity endpoint pairs**, rather than the number of relationship records. Relationship-record count remains independently preserved for edge styling, direction totals, ranked interaction pages, and record drill-through. Consequently, repeated evidence on an already represented entity pair does not change the quotient layout by itself, while ties supported by more distinct pairs exert proportionally more attraction. The community detector remains unweighted; this change applies to layout after partitioning.

- **Regression:** `community_quotient_layout_uses_distinct_pairs_not_repeated_record_volume` adds 100 duplicate records to an existing cross-community pair and confirms community membership and quotient positions remain unchanged while record counts exceed pair counts. **PASS**.
- **Determinism regression:** `community_quotient_layout_is_deterministic_and_uses_graph_coordinates`. **PASS**.
- **Compile check:** `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline --tests`. **PASS**.
- **Formatting and whitespace:** `cargo fmt --all` and `git diff --check`. **PASS**.
- **Scope boundary:** distinct endpoint pairs are currently counted without a weighting by confidence, date, or relationship type. Community detection remains the existing undirected, unweighted greedy-modularity heuristic. The 100k/1m relationship-filter stress remains a separate **FAIL** at 21.956 ms against a 16.667 ms headless frame budget; quotient-layout performance was not remeasured by this refinement.

## Large relationship-filter stress follow-up — 2026-12-12

- **Fixture:** synthetic 100,000-entity, 1,000,000-record chart with 105 relationship-type options at `/tmp/arch-notebook-menu-100k-1m-105types.case.json` (SHA-256 `88447eadfa138ee2eb6f28f3a06d22492ba26563ea89edb2840440c6af777051`).
- **Command:** `ARCH_NOTEBOOK_RELATIONSHIP_FILTER_STRESS_CASE=/tmp/arch-notebook-menu-100k-1m-105types.case.json CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline benchmark_dense_relationship_filter_opening_latency -- --ignored --nocapture`.
- **Result:** **FAIL**, exit 101. Maximum measured frame was **21.956 ms** against the test's **16.667 ms** threshold. The peak was scan frame 207 of 245; app update measured 15.965 ms, tessellation 6.537 ms. The captured app-phase sample showed central-panel work at 12.175 ms and background-worker polling at 3.440 ms. This run does not establish which component is responsible for the entire over-budget frame.
- **Full-suite attempts at that stage:** release and debug runs were manually interrupted with exit 130 after output paused. A process listing from a separate isolated command environment did not establish that the test sessions had ended. These attempts are **INCOMPLETE**, not passes or test failures. Later full optimized-suite results are recorded below.
- **Next action:** isolate central-panel and worker-poll costs in the same peak-frame scenario, repair the 1m-record cold Chart/menu path, then rerun the stress case and complete a full suite on the resulting source.

### Phase diagnosis follow-up

An additional optimized-binary run with chart diagnostics enabled reported **28.569 ms** at scan frame 163. Because per-frame diagnostic file output was enabled, this is an instrumented diagnostic sample and is not comparable to the 21.956 ms acceptance run above. Its sampled phases were 21.384 ms total app update, 15.466 ms central panel, and 5.896 ms background-worker polling; the maximum is outside the 64-sample chart-diagnostic cap. In those captured first 64 frames, relationship-type batches peaked at 0.894 ms and chart-canvas submission peaked at 8.111 ms. This points away from label deduplication as the main source of the peak but does not identify the exact late-frame chart cost. The stress harness now records chart-canvas submission duration in its per-frame peak snapshot; this additional instrumentation compiles and is covered by the test-target check, but a current-source release stress rerun could not be completed because its cargo/rustc process disappeared during code generation. **Next step remains a release stress rerun with phase capture, followed by a measured repair.**

## Dense chart frame-budget follow-up — 2026-12-12

The repeated cold-chart stress showed the chart-canvas and ranking snapshot could overlap while filter options were scanned. Two changes address that interaction:

- Relationship-type construction now pauses any pending/active large “Most Connected” ranking snapshot and worker; ranking resumes after the option cache is ready. This avoids copying the million-link relationship set for ranking while the menu is already scanning it.
- Spatial overview marks use 32 px cells below 50,000 chart entities and 256 px cells at or above that scale. Small-count labels are suppressed below 8 entities unless a mark carries focus, mixed-community, or proxy information. Hover still reports the exact aggregate entity count and any focus/community/proxy counts. Clinton-scale inputs (2,813 entities) stay at 32 px; the 100k stress case uses the coarser overview and remains zoomable.

**Current-source verification:**

- Focused regressions for marker LOD/hover counts, paused ranking snapshots, and subsequent ranking completion: **PASS**.
- `cargo check --locked --offline --tests`, `cargo fmt --all -- --check`, and `git diff --check`: **PASS**.
- Optimized 100k-entity/1m-record/105-option relationship-filter stress, repeated twice without diagnostic file output: **PASS** at **16.147 ms** (frame 82) and **16.467 ms** (frame 191), against **16.667 ms**. Both runs prepared all 105 options in 245 bounded scan frames. The margin is small; these are headless CPU timings, not native input-to-display or GPU measurements.
- Full optimized suite: `CARGO_BUILD_JOBS=1 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` — **PASS**, exit 0, 220 passed, 0 failed, 19 ignored, 25.21 seconds.
- Native visual/GPU review and the retained Clinton mailbox run remain **NOT VERIFIED**. Synthetic Clinton-scale topology fixtures pass in the suite; they are not the real corpus.

## Distinct-pair edge prioritization follow-up

The graph quotient now uses distinct unordered entity endpoint pairs at both layout and display-prioritization stages. Community-to-community ties are ordered by distinct pair count first, then relationship-record count, then stable community IDs. This causes a tie spanning more unique entity pairs to appear before a duplicate-heavy tie when an analyst pages through the bounded 240-interaction view. Record volume and direction remain unchanged as separate edge attributes and hover evidence. Proxy summaries continue to expose distinct neighbor entities and distinct community contacts.

- **Regression:** `community_interaction_pages_rank_distinct_pairs_before_record_volume` verifies that a six-pair/12-record tie ranks ahead of a one-pair/10,000-record tie.
- **Regression:** `dense_quotient_edges_keep_direction_and_bound_visible_interactions` continues to verify direction, record totals, pair totals, and page bounds.
- **Graph-theory limits:** node importance is not yet a formal centrality score; proxy status means an entity contacts multiple detected communities. The partition remains undirected/unweighted greedy modularity, and distinct-pair priority currently treats all unique pairs equally without temporal, confidence, or relationship-type weighting.

## Coarsened-node self-loop preservation — 2026-12-12

The second compression stage groups quotient vertices that land in the same 40 px screen-space cell. An edge between two communities merged into one display node becomes a self-loop in the coarse graph. The coarse node now retains that loop's number of source community ties, distinct entity endpoint pairs, relationship records, and directed versus undirected record totals. The node hover text exposes these counts so coarsening does not erase the difference between broad contact and repeated records.

- **Graph-theory interpretation:** these are aggregate self-loop weights in the displayed quotient graph; they are not additional graph edges and are counted only once at this visual level. Exact records remain in Analysis/Connections.
- **Regression:** `dense_quotient_graph_coarsens_nodes_and_aggregates_intercommunity_edges` — **PASS**, exit 0; verifies a merged pair preserves 5 endpoint pairs, 5 records, 3 directed records, and 2 undirected records, while the remaining external quotient edge still aggregates its pair, record, and direction totals.
- **Checks:** `cargo fmt --all` and `git diff --check` — **PASS**. Focused command: `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_quotient_graph_coarsens_nodes_and_aggregates_intercommunity_edges -- --nocapture` — **PASS**, exit 0.
- **Remaining integration:** the first quotient partition still uses single-level undirected/unweighted greedy modularity, and the second-stage merge criterion is screen-space proximity. Next graph-theory step: build a real multilevel quotient hierarchy from aggregated distinct endpoint-pair weights, preserve direction/record metadata at each level, and let zoom navigate hierarchy levels; compare its group stability and legibility with the current geometric coarsening on the retained corpus.
- **Validation:** `cargo fmt --all -- --check` and `git diff --check` — **PASS**. `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline community_ -- --test-threads=1` — **PASS**, 13 passed, 0 failed, 1 ignored (10.90 s). The new distinct-pair ordering regression and existing bounded-page/direction regression also passed individually.
- **Debug suite attempt:** manually interrupted with exit 130 after output paused at `connections_overview_virtualizes_pairs_and_opens_pair_records`. The process listing used to diagnose it ran in a separate isolated command environment and could not establish that the test process had ended. This attempt is **INCOMPLETE**, not a test failure or pass.
- **Current-source follow-up:** full optimized suite and both large-scale stress checks are recorded in [latest committed-source validation](#latest-committed-source-validation). The earlier 22.982 ms menu failure remains historical evidence for the prior candidate.

## Latest committed-source validation

- **Production baseline:** commit `c478369c5a1fa27b53f89f11af8b4ef29649d1e8`, branch `codex/ui-00-chart-nested-conditions`; this follow-up also updates the synthetic stress fixture to include the precomputed proxy-count vector present in production analyses.
- **Release stress profile:** `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=256 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target`; the first full optimized test build completed successfully after 9m22s.
- **100k entity / 1m record relationship-filter stress:** `ARCH_NOTEBOOK_RELATIONSHIP_FILTER_STRESS_CASE=/tmp/arch-notebook-menu-100k-1m-105types.case.json ... cargo test --release --locked --offline benchmark_dense_relationship_filter_opening_latency -- --ignored --nocapture` — **PASS**, exit 0. Maximum full frame **15.003 ms** (frame 59 of 269), below 16.667 ms; update 13.755 ms, tessellation 1.834 ms; all 105 relationship options prepared. Headless CPU result.
- **100k entity / 1m link quotient render:** `... cargo test --release --locked --offline dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --nocapture`. The stress fixture now supplies the exact zero-valued `proxy_counts_by_community` vector that production analysis precomputes, avoiding the compatibility fallback that rescanned all 100,000 members. Three optimized repeats with this production-shaped fixture **PASS** at 15.377, 13.676, and 14.117 ms preparation; warmed frames were 3.168, 2.894, and 3.081 ms. Each rendered 100,000 entities, 1,000,000 links, 10,000 injected synthetic communities, 56 visible graph nodes, and a 240-interaction page. Before the fixture correction, one of four repeats reached 17.842 ms while two passed at 14.665 and 13.812 ms; that miss measured the fallback path absent from production analysis and is retained as diagnostic evidence.
- **Full optimized suite after fixture correction:** `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=256 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` — **PASS**, exit 0; 221 passed, 0 failed, 19 ignored, 26.13 s.
- **Source/format checks:** the current source has the focused graph and community tests recorded above; `cargo fmt --all -- --check`, `git diff --check`, and test-target `cargo check --locked --offline --tests` passed before commit `c478369`.
- **Still unverified:** real Clinton mailbox case, native visual interaction, and GPU/compositor timing. The quotient stress uses a synthetic injected community structure, not the detector finding 10,000 groups from the million source links.

## Current-head latency recheck — 2026-12-12

Source under test is checkout commit `1523261b165ee7b4e30d52712ec7f70fad6e7771` plus uncommitted test-only phase timers and the quotient-page wording correction. The 2,048-record UI relationship-option batch was committed in `1523261`. This update separates direct quotient paint results from relationship-filter cold-chart latency; neither substitutes for the other.

- **Direct quotient-render stress:** `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=256 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --nocapture` — **PASS**, exit 0. Fixture: 100,000 entities, 1,000,000 links, 10,000 injected communities. Latest output: 56 visible graph nodes, 240 visible quotient ties, 5 edge/arrow shapes, 14.340 ms maximum preparation frame, and 2.718 ms maximum warmed frame. The test bounds graph LOD and shape output; the injected communities do not prove that community detection itself returns 10,000 groups on this corpus.
- **Full optimized suite:** `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=256 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline` — **PASS**, exit 0, 221 passed, 0 failed, 19 ignored, 15.45 s.
- **Relationship-filter stress:** fixture `/tmp/arch-notebook-menu-100k-1m-105types.case.json`, 100,000 entities, 1,000,000 relationships, 105 options, 16.667 ms target. Nine recent samples: **PASS** 15.681 ms; **FAIL** 17.981 ms; **FAIL** 21.650 ms; **FAIL** 26.488 ms; **PASS** 14.869 ms; **FAIL** 18.923 ms; **FAIL** 17.188 ms; **PASS** 16.058 ms; **FAIL** 21.137 ms. Thus 3/9 passed and 6/9 failed. New phase instrumentation measured relationship-option batch work independently: 2.100 ms in one near-budget pass, 0.531 ms in the 21.137 ms failure. That failure also measured 0.223 ms left panel, 0.782 ms analysis panel, 7.146 ms canvas update, 2.554 ms tessellation, and 19.481 ms overall app update. The left and analysis panels were below 0.8 ms; this sample's overrun was not caused by menu batching or those panels alone. These are headless app-update plus tessellation timings; the 16.667 ms gate is not reliably met.
- **Change under test:** UI relationship-option scans use 2,048 records per frame while the separate 4,096 threshold remains for synchronous small-chart handling. The stress prepares all 105 options incrementally (491–583 scan frames in observed samples). The bounded work change has not made total-frame latency reliable; further repair must target canvas/update and presentation-work variability without reducing the 100k/1m workload.
- **Graph semantics/UX correction:** the topology page label now says it is ranked by distinct endpoint pairs, matching the actual order (distinct pairs first; record multiplicity as tie-breaker). `dense_chart_paints_community_quotient_edges_instead_of_sampled_routes` asserts the visible label and passed in the optimized suite.
- **Canvas phase follow-up:** a tenth relationship-filter sample failed at 22.904 ms. It measured 16.360 ms in canvas update, 3.318 ms tessellation, 19.363 ms central-panel update, 0.245 ms left panel, 2.353 ms analysis panel, 0.079 ms chart tab/toolbar, and 0 ms in the relationship batch. The canvas paint subphases reported 3.598 ms scene setup, 1.147 ms relationship paint, 0.055 ms entity paint, and 0.027 ms quotient overview; the remainder of canvas processing is not yet isolated. Full optimized suite on this exact source — **PASS**, exit 0, 221 passed, 0 failed, 19 ignored, 15.39 s. This result confirms that the filter-frame miss is reproducible under load but does not yet identify a single safe rendering optimization; native/GPU presentation is not measured.
- **Canvas/analysis follow-up:** the eleventh menu-stress sample **PASS**ed at 14.191 ms. Its largest measured scan frame included 2.113 ms for the relationship batch, 8.467 ms chart render, 0.813 ms analysis panel, 0.238 ms Most Connected panel, 2.192 ms scene setup, and 2.061 ms tessellation. This shows the earlier 10.768 ms analysis-panel peak was intermittent; the stable repeated hotspot is not yet isolated to one canvas subphase. The direct quotient stress then **PASS**ed at 14.340 ms preparation and 2.718 ms warmed frame. Exact-source optimized suite — **PASS**, exit 0, 221 passed, 0 failed, 19 ignored, 15.97 s.

## Quotient navigator integration — 2026-12-12

The mini navigator now switches to the same quotient graph used by the main chart when `topology_quotient_mode` is active. It maps communities to bounded screen cells, aggregates the current page of cross-community interactions, paints direction arrows and proxy-bearing node rings, and labels the navigator as a quotient graph. It no longer draws a sample of original entities whose source-coordinate layout did not match the main quotient view. The normalized viewport overlay and click/drag pan calculations stay in the same coordinate space as the quotient layout.

- **Focused regression:** `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_chart_paints_community_quotient_edges_instead_of_sampled_routes -- --exact` — **PASS**, exit 0. It checks the quotient navigator label, clicks the map to pan, drags the map to pan, and verifies the main quotient edges and direction markers.
- **Full optimized suite:** `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=256 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline` — **PASS**, exit 0, 221 passed, 0 failed, 19 ignored, 15.79 s.
- **100k / 1m quotient stress:** `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=256 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --nocapture` — **PASS**, exit 0. The generated fixture has 100,000 entities, 1,000,000 links, and 10,000 injected communities; it displays 56 main-view nodes and 240 ties. Latest measured preparation frame was 12.095 ms, warmed frame 3.569 ms. These injected groups stress rendering; they do not establish detection quality on this edge set.
- **Remaining:** the distinct 100k/1m relationship-filter cold-chart gate remains variable (4/11 recent samples met 16.667 ms), and this navigator refinement does not fix it. Native rendering/GPU acceptance and the real Clinton mailbox remain unverified.
- **Assessment:** quotient compression/rendering is bounded and the direct warmed frame is within budget. Relationship-filter interaction under concurrent 100k/1m chart activity is **FAIL / NOT STABLE** against the 16.667 ms target. Native UI, GPU/compositor, and real Clinton mailbox validation remain outstanding.
