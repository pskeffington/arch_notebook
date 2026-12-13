# Topology parent focus evidence — 2026-12-13

## Scope

Fix the large-chart interaction where clicking a compressed quotient node advanced the hierarchy globally and expanded all base communities. A clicked node now scopes the next hierarchy level to the base communities represented by that node. Its descendant vertex list and internal/boundary interaction index are built on a background worker, then cached for rendering. The focused graph counts ties that cross the selected parent boundary and shows an explicit `Show full graph` control.

This connects visual compression to graph semantics: community hierarchy supplies the quotient vertices; quotient edges aggregate source interactions and distinct endpoint pairs; screen coarsening only merges adjacent quotient vertices in the same cell; bridge edges and proxy/articulation-bearing communities remain separately visible. One deterministic representative from the maximum non-trivial k-core per occupied cell remains as a dense-backbone anchor, while its connected peers can still compress. Parent focus then follows the selected vertex's descendants while accounting for cut ties leaving that subgraph.

The chart legend and edge hover now explain the graph semantics directly: an amber quotient bridge is a single edge whose removal disconnects that hierarchy-level component, while edge weight is the number of distinct entity pairs represented by its source community-pair ties. Relationship-record volume remains a separate hover count and does not inflate structural edge weight.

## Acceptance

- Focused hierarchy excludes vertices outside the selected parent descendant set: PASS (headless regression asserts unrelated communities map to no visible node).
- Focused rendering worklist traversals are limited to indexed descendants for protection, adjacency, and cell grouping: PASS (targeted dense graph tests and full suite).
- Internal ties in the focused subgraph remain represented: PASS (headless regression).
- Parent boundary ties and source-record volume are counted: PASS (headless regression: 2 boundary interactions, 7 records).
- Large fixture parent scope excludes unrelated base communities and accounts exactly for selected parent entities: PASS (production hierarchy test on 100k entities / 1m records).
- Rendered quotient node click enters parent focus, starts the background index, and displays the focused detail state: PASS (headless egui press/release regression).
- Dense chart legend discloses distinct-pair weighting and the quotient-bridge cut property: PASS (`dense_chart_paints_community_quotient_edges_instead_of_sampled_routes`).
- Large fixture native parent click no longer expands every base community: BLOCKED (native pointer input was unavailable in this desktop session).
- Native GPU/compositor timing and real Clinton corpus: NOT RUN / unavailable in this workspace.

## Verification

- `cargo fmt --all`: PASS.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --workspace --locked`: PASS; pre-existing dead-code warnings remain.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked dense_ -- --nocapture`: PASS (32 passed, 0 failed, 3 ignored; quotient, bridge, screen-coarsening and dense-chart regressions).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked clicking_rendered_parent_node_starts_scoped_topology_drilldown -- --nocapture`: PASS (headless pointer press/release on a painted parent node; background index publishes and parent-detail label renders).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked topology_parent_focus_index_is_prepared_on_worker_and_reused_for_rendering -- --nocapture`: PASS (cached index preserves local ties and boundary totals).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked dense_quotient_graph_coarsens_nodes_and_aggregates_intercommunity_edges -- --nocapture`: PASS (1 passed).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --nocapture`: PASS (1 passed; 82.26 s total, 51.800 s worker, 50,000 base communities → 8 parents, 4 quotient edges, 100,000 source entities accounted for, peak RSS 1,113,036 → 1,592,848 KiB).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked`: PASS (237 passed, 0 failed, 20 ignored; 80.04 s).
- `git diff --check`: PASS.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-focus-20261213 cargo build --release --locked`: PASS (optimized application build after focused traversal optimization; 3m24s; binary SHA-256 `9d3d130209a6243285085c7894961bf6f5ba9d24383bbdfa5fbf8eb3745f496c`).
- `git diff --check`: PASS.
- Native process start: PASS (the release process remained live). Native visual review and pointer interaction: BLOCKED; screenshot capture aborted and `xwininfo` could not open the display. GPU/compositor timing was not measured.

## Graph-theory integration and current limits

Node compression has two stages. First, a weighted community hierarchy forms quotient graphs: communities are vertices, distinct entity pairs weight intercommunity ties, and aggregated source records/pair counts/direction remain attached to quotient edges. Parent levels retain graph coordinates with child layouts nested around parent anchors. Second, viewport coarsening groups only same-cell quotient vertices that are connected by a non-bridge quotient edge; disconnected vertices never become a fabricated connection. Quotient bridge edges and vertices containing proxy or articulation entities are preserved as separate marks. A displayed merged mark aggregates underlying community and entity counts, while ties whose endpoints land in one mark are represented as internal ties. Parent focus follows descendants and reports boundary interactions, endpoint pairs, and records.

This optimization changes focused-view protection, adjacency, and grouping traversals to visit only indexed descendant vertices. It still allocates full-level position/cell/protection/union-find and base-community mapping arrays. A separate release-profile synthetic quotient-render stress now covers 10,000 communities, with its measurements below. Native GPU behavior and the Clinton corpus remain unverified. Additional graph-theoretic integration still needed for analytical strength includes flow-based proxy ranking, weighted/directed partition sensitivity, and uncertainty/context disclosure; proxy, articulation, k-core, and betweenness marks are structural candidates, not proof of brokerage or affiliation.

## K-core-aware screen compression follow-up

Source baseline: `7f44c8529a75ac6d3552d50aec57fb270527b776` on `codex/ui-00-chart-nested-conditions`.

Each quotient hierarchy level now caches its standard unweighted vertex core numbers on the analysis worker. During viewport coarsening, one deterministic vertex from the maximum k-core per occupied cell is protected when that core number is at least 2. This retains a dense-backbone anchor that a connected same-cell merge could otherwise collapse, while connected core peers and sparse peripheral vertices remain eligible for compression. Parent focus chooses its maximum core within the selected descendants. Existing bridge, proxy, and articulation protections still apply independently. The frame path reads cached values and does not recompute core decomposition.

- `dense_screen_compression_preserves_quotient_bridge_cuts`: PASS (the triangle-with-tail quotient has core numbers `[2, 2, 2, 1]`; two connected triangle vertices condense, one 2-core anchor and the bridge tail remain separate, and all four ties remain accounted for through visible and internal edge counts).
- `cargo fmt --all`: PASS.
- `git diff --check`: PASS.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-focus-20261213 cargo test --release --locked --offline dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --nocapture`: PASS (10,000 quotient communities, 100,000 entities, 1,000,000 links; 56 visible nodes / 240 edges; 11.594 ms maximum cold frame, 3.639 ms maximum warmed frame; cold scene setup including overview 2.146 ms).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-focus-20261213 cargo test --release --locked --offline hub_skew_and_parallel_records_preserve_structural_topology_at_scale -- --ignored --nocapture`: 3 of 4 final-code samples PASS (11.787, 15.173, 15.378 ms cold; 2.290–3.174 ms warm). One cold sample exceeded the 16.7 ms gate at 19.357 ms; host timing is variable and the single-sample gate remains sensitive to cold-frame jitter. Every run represented 100 hubs, 100,000 unique pairs, and 900,000 duplicate records with 100 quotient nodes / 100 quotient edges.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-focus-20261213 cargo test --locked --offline`: PASS after final representative-per-cell refinement (239 passed, 0 failed, 21 ignored; 78.92 s).
- `cargo fmt --all -- --check` and `git diff --check`: PASS.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-focus-20261213 cargo build --release --locked --offline`: PASS (2m34s; optimized binary SHA-256 `41334d0c7c181058d59e8385e66c0451a8063db5d2ec22598e186b4284b02882`). Existing dead-code warnings remain.

## 10k-community quotient render stress

- `CARGO_TARGET_DIR=/tmp/arch-notebook-focus-20261213 cargo test --release --locked --offline dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --nocapture`: PASS (1 passed; synthetic 100k entities / 1m links / 10k quotient communities; 56 on-screen nodes, 240 logical visible edges; maximum cold frame 12.817 ms, maximum warmed render+tessellation frame 3.388 ms; 1.86 s test runtime). The opt-in test enforces a 16.7 ms gate in release mode. Cold `chart_scene_setup` (including quotient overview preparation) was 2.392 ms; cold `chart_canvas_render` 3.597 ms; total app update 11.175 ms. Warm `chart_scene_setup` was 0.962 ms; total app update 3.169 ms. Timing varies with host load.
- Earlier release stress runs varied from 12.202 to 15.438 ms cold and 3.388 to 3.961 ms warmed. Debug timing is diagnostic only (latest profiled debug run: 90.727 ms cold, 32.894 ms warmed).
- This fixture measures synthetic quotient rendering, not the Clinton dataset or native GPU/compositor presentation.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked`: PASS on the edge-encoding and timing-instrumentation changes (239 passed, 0 failed, 20 ignored; 80.60 s).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-focus-20261213 cargo build --release --locked --offline`: PASS (optimized app; 2m32s; SHA-256 `07512ec7f6ba1167cc52d3f0ad11d9bc0c16080ed037aa380f785f9e5539fc8e`).
- `git diff --check`: PASS.

## Structural edge encoding refinement

Quotient layout, hierarchy edge ranking, and visible edge thickness/opacity now use distinct endpoint-pair counts. Relationship record volume remains separately visible in edge hover text, with forward/reverse/undirected record counts unchanged. This prevents repeated records on one entity pair from visually outweighing ties supported by more distinct entity pairs. `dense_quotient_edge_visual_strength_uses_distinct_pairs_not_record_volume` verifies a one-pair edge repeated 10,000 times renders weaker than an eight-pair edge with two records, and that adding one million repeated records leaves the eight-pair stroke unchanged. The dense topology legend states the mapping explicitly.

## Dense quotient tie paging regression

The Analysis pane UI regression now reuses a 1,001-entity dense-chart fixture with 300 ranked cross-community ties. It scrolls the actual left panel to the topology toolbar, verifies the first page is `1–240 / 300`, activates `More ties →`, verifies `241–300 / 300`, and returns with `← Ties`. This covers the visible paging controls and offset state on a chart that satisfies production topology-mode thresholds; the earlier small fixture was ineligible for the toolbar and correctly did not render it.

- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked headless_ui_drives_geodesic_and_detected_community_actions -- --nocapture`: PASS (headless UI covers proxy focus plus forward/backward paging of a 300-tie dense topology).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked`: PASS (241 passed, 0 failed, 21 ignored; 79.84 s).
- `cargo fmt --all -- --check` and `git diff --check`: PASS.
- This is UI paging evidence, not a Clinton-corpus import or native GPU/compositor result.

## Hierarchy-cut-aware dense tie ranking

Dense topology pages now prioritize every base community tie that realizes a bridge edge at any quotient hierarchy level. Within the cut-edge class and the remaining ties, ordering stays deterministic by distinct endpoint-pair count, then relationship-record count, then community IDs. This brings sparse graph cuts into early pages even when intra-region ties have much higher volume. The Analysis pane and graph pager disclose this ordering. It uses the existing undirected quotient bridge calculation; it does not infer directed flow or actor intent.

- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --manifest-path /tmp/arch-notebook-remote-candidate/Cargo.toml --locked community_interaction_pages_prioritize_cut_ties_from_coarser_levels -- --nocapture`: PASS (two low-volume cross-parent ties lead despite six higher-volume intra-parent ties; cut ties sort by distinct-pair count; reversing input interaction order preserves the final order).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --manifest-path /tmp/arch-notebook-remote-candidate/Cargo.toml --locked dense_chart_paints_community_quotient_edges_instead_of_sampled_routes -- --nocapture`: PASS (dense topology UI renders and discloses the ordering).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --manifest-path /tmp/arch-notebook-remote-candidate/Cargo.toml --locked headless_ui_drives_geodesic_and_detected_community_actions -- --nocapture`: PASS (Analysis pane controls and tie paging remain interactive).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --manifest-path /tmp/arch-notebook-remote-candidate/Cargo.toml --locked detected_community_proxy_counts_only_other_communities -- --nocapture`: PASS.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --manifest-path /tmp/arch-notebook-remote-candidate/Cargo.toml --locked analysis_packet_reports_detected_communities_and_cross_group_records -- --nocapture`: PASS.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --manifest-path /tmp/arch-notebook-remote-candidate/Cargo.toml --locked`: PASS (242 passed, 0 failed, 21 ignored; 79.51 s).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-focus-20261213 cargo test --manifest-path /tmp/arch-notebook-remote-candidate/Cargo.toml --release --locked --offline community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --nocapture`: PASS (100,000 entities / 1,000,000 records; 50,000 base communities → 8 parent communities; 8.960 s elapsed; peak RSS 1,105,828 → 1,551,216 KiB; cold/warm quotient frames 13.044 / 3.965 ms, within the 16.7 ms gate).
- `cargo fmt --manifest-path /tmp/arch-notebook-remote-candidate/Cargo.toml --all -- --check` and `git -C /tmp/arch-notebook-remote-candidate diff --check`: PASS.

## Screen-compression count conservation across pages

`dense_screen_compression_conserves_aggregate_counts_across_edge_pages` creates a complete 25-community quotient with 300 ties in one screen cell, so all communities condense into one visible mark. It checks the 240 / 60 page split, no fabricated external edge, and exact conservation across both pages for tie count, relationship-record volume, distinct endpoint pairs, and directed record counts. This checks that paging does not silently discard internal topology when many communities compress together.

- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --manifest-path /tmp/arch-notebook-remote-candidate/Cargo.toml --locked dense_screen_compression_conserves_aggregate_counts_across_edge_pages -- --nocapture`: PASS.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --manifest-path /tmp/arch-notebook-remote-candidate/Cargo.toml --locked`: PASS (243 passed, 0 failed, 21 ignored; 79.63 s).
- `cargo fmt --manifest-path /tmp/arch-notebook-remote-candidate/Cargo.toml --all -- --check` and `git -C /tmp/arch-notebook-remote-candidate diff --check`: PASS.

## Quotient bridge edge visibility

The dense topology renderer now carries the selected hierarchy level's bridge status onto the screen-aggregated edge. Quotient bridge edges and their direction arrows render amber; ordinary weighted ties retain their blue style. Edge hover identifies a `QUOTIENT BRIDGE CUT`, and the chart legend explains the color. This makes cut structure visible alongside the existing rule that prevents screen coarsening from merging across bridge edges.

- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --manifest-path /tmp/arch-notebook-remote-candidate/Cargo.toml --locked dense_screen_compression_preserves_quotient_bridge_cuts -- --nocapture`: PASS (exactly the tail bridge is tagged and receives the bridge color; triangle ties remain ordinary).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --manifest-path /tmp/arch-notebook-remote-candidate/Cargo.toml --locked dense_chart_paints_community_quotient_edges_instead_of_sampled_routes -- --nocapture`: PASS (production dense-chart UI paints an amber bridge and discloses it in the legend).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --manifest-path /tmp/arch-notebook-remote-candidate/Cargo.toml --locked`: PASS (243 passed, 0 failed, 21 ignored; 79.68 s).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-focus-20261213 cargo test --manifest-path /tmp/arch-notebook-remote-candidate/Cargo.toml --release --locked --offline dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --nocapture`: PASS (100,000 entities / 1,000,000 links / 10,000 communities; 56 visible nodes / 240 edges; cold frame 13.458 ms, warmed maximum 5.088 ms, both under 16.7 ms; dense-overview prep 2.339 ms cold / 1.711 ms warm).
- `cargo fmt --manifest-path /tmp/arch-notebook-remote-candidate/Cargo.toml --all -- --check` and `git -C /tmp/arch-notebook-remote-candidate diff --check`: PASS.

## Integrated 100k/1m analysis-to-topology render

The opt-in `community_hierarchy_worker_handles_100k_entities_and_1m_links` test sends the actual production community-analysis result through the chart canvas and tessellates the quotient view. In the optimized run, 100,000 entities and 1,000,000 records produced 50,000 base communities, then 8 parent quotient nodes and 4 quotient edges. The displayed parent quotient accounts for all source entities, proxy entities, and articulation entities. The test clicked a painted parent node, waited for the focused-index worker, and rendered `PARENT DETAIL`: the selected parent contained 4,938 base communities / 9,876 entities, and its boundary summary counted 36,394 ties, 43,460 distinct endpoint pairs, and 43,460 source records. No communities outside the selected parent appeared in the detail mapping. Cold frame was 11.263 ms and the maximum over ten warmed frames was 3.928 ms, under the 16.7 ms gate. The analysis-to-render test completed in 7.29 s; measured analysis elapsed time was 5.273 s and peak RSS grew from 1,105,688 to 1,531,296 KiB. This fixture is synthetic and does not establish Clinton-corpus or native GPU/compositor behavior.

- `CARGO_TARGET_DIR=/tmp/arch-notebook-focus-20261213 cargo test --release --locked --offline community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --nocapture`: PASS (1 passed, 7.29 s; actual parent click/focus/detail; cold/warm quotient frames 11.263/3.928 ms).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked`: PASS with integrated render and hub-skew test compilation (239 passed, 0 failed, 21 ignored; 81.62 s).
- The release executable hash remains `07512ec7f6ba1167cc52d3f0ad11d9bc0c16080ed037aa380f785f9e5539fc8e`; the latest source-only changes extended the test harness, not the production binary.
- `git diff --check`: PASS.

## Hub-skew and parallel-record topology stress

The opt-in `hub_skew_and_parallel_records_preserve_structural_topology_at_scale` fixture exercises 100,000 entities and 1,000,000 relationship records with 100 hubs. It has exactly 100,000 unique endpoint pairs and 900,000 repeated records on one hub/spoke pair. Each hub has 1,001 distinct neighbors from its 999 spokes and two ring contacts. Production analysis produces 100 communities; all 100 hubs are marked as both cross-community proxies and articulation entities. The quotient renders 100 nodes and 100 edges, representing all 100,000 entities; its visible edges sum to 100 distinct endpoint pairs and 100 records, so the 900,000 duplicate records do not inflate topology weight or rendered node counts. The optimized canvas measured 15.254 ms cold and 4.237 ms warmed, within the 16.7 ms gate. Worker analysis and quotient preparation took 839 ms in this run; peak RSS increased from 1,081,992 to 1,190,104 KiB. Cold frame margin is narrow and should be monitored under repeated host conditions.

- `CARGO_TARGET_DIR=/tmp/arch-notebook-focus-20261213 cargo test --release --locked --offline hub_skew_and_parallel_records_preserve_structural_topology_at_scale -- --ignored --nocapture`: PASS (1 passed; 2.56 s total; 15.254/4.237 ms cold/warm graph frames).
- One earlier sample including unnecessary shape cloning measured 17.043 ms cold and failed the frame gate. The measured path was corrected to inspect text before moving shapes into tessellation; the passing sample above no longer clones shapes. This narrows the timing evidence to the app update and tessellation work.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked`: PASS with this hub-skew stress registered as opt-in (239 passed, 0 failed, 21 ignored; 81.62 s).

## Participation-coefficient integration

Cross-community proxies now rank first by normalized undirected vertex betweenness on the simple graph of distinct endpoint pairs, then by participation coefficient `Pᵢ = 1 − Σₛ(kᵢₛ/kᵢ)²`, distinct other communities, distinct neighbors, record volume, and stable entity ID. Betweenness uses Brandes dependency accumulation with log-space shortest-path counts to avoid overflow. It is exact with all-source traversal up to 64 entities; larger graphs use 64 deterministic, evenly spaced sources in UUID-sorted entity order and disclose the source count. The normalized score is stored in billionths and displayed to six decimals in the finding packet. Direction, relationship type, date, confidence, and repeated-record multiplicity do not affect this score. Participation remains an independent measure of evenness in distinct-neighbor community spread. Both are structural summaries, not evidence of intent, causal influence, or affiliation; flow-based analysis, weighted/directed variants, and native visualization remain future validation work.

### Betweenness validation and scale cost

- `normalized_betweenness_is_exact_for_small_graphs_and_repeatable_when_sampled`: PASS (path and star centralities match normalized Brandes values; 100-vertex path sampling uses the same 64 deterministic sources on repeated runs; a 2,200-vertex layered graph with more than `2^1024` shortest paths produces bounded scores using log-space path counts).
- `community_proxy_ranking_uses_betweenness_before_neighbor_spread`: PASS (higher betweenness ranks first even when its participation coefficient is lower).
- `detected_community_proxy_counts_only_other_communities`: PASS (proxy betweenness remains unchanged when ten duplicate records are added; record count changes from 5 to 15).
- `analysis_packet_reports_detected_communities_and_cross_group_records`: PASS (finding packet exposes normalized betweenness and exact `12/12` source coverage for its small fixture).
- `headless_ui_drives_geodesic_and_detected_community_actions`: PASS (the production Analysis pane visibly labels sampled-source coverage and renders the betweenness score for a proxy row).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-focus-20261213 cargo test --release --locked --offline hub_skew_and_parallel_records_preserve_structural_topology_at_scale -- --ignored --nocapture`: PASS (100k entities / 1m records / 100k distinct pairs; 64-source ranking; analysis elapsed 1.171 s; cold/warm canvas 15.821/4.143 ms; peak RSS 1,081,800 → 1,205,992 KiB).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-focus-20261213 cargo test --release --locked --offline community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --nocapture`: PASS on repeat (100k entities / 1m records; 64-source ranking; 50k communities → 8 parents; analysis, render, and parent-focus path 8.735 s; cold/warm quotient frame 10.003/2.520 ms; peak RSS 1,105,848 → 1,531,920 KiB). An initial cold frame was 16.868 ms, 0.168 ms above the gate; repeated run passed.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`: PASS (241 passed, 0 failed, 21 ignored; 79.72 s).
- `cargo fmt --all -- --check` and `git diff --check`: PASS.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-focus-20261213 cargo build --release --locked --offline`: PASS (after the final proxy comparator regression; 2m33s; binary SHA-256 `03dd85a96376bad03c866a8774cd1437567d59dd6faf4b2928475ffc9dceb3b5`; five pre-existing dead-code warnings).
- Clinton corpus rerun: NOT RUN; the documented PDF, case JSON, and SQLite input under `/home/sysadmin/Research.Databases/TRANSCRIBE/` were absent in this session. The targeted topology and corpus acceptance fixtures remain available for when the share is mounted.

- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked participation_coefficient_measures_distinct_neighbor_spread -- --nocapture`: PASS (balanced, concentrated, single-community, and no-neighbor cases).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked detected_community_proxy_counts_only_other_communities -- --nocapture`: PASS (real proxy fixture score 0.560; adding 10 duplicate relationship records leaves the score and community partition unchanged while record volume rises from 5 to 15).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked`: PASS after participation-coefficient integration (238 passed, 0 failed, 20 ignored; 81.13 s).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-focus-20261213 cargo build --release --locked --offline`: PASS (optimized app with overflow-safe coefficient rounding; 2m33s; SHA-256 `006692a4b2baeccdbf8984fcf8ae697a1afb0d4380ca0ee9c5c036a171765bb4`).
- `git diff --check`: PASS.

## Source

Initial parent-focus baseline: `893e388a964514dfbbff090ef650b2aa099f546b`. Follow-up zoom-bound and singleton-drilldown refinement was based on `6a161389dbfce2ce599f94c878f15c7874992cc3`.
