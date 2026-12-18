# Density-aware strict topology layout

- **Task / owner:** Large-scale graph Q/A and UX stress / Codex implementation session
- **Source baseline:** `90aaedf918efb22db6520c7f2f90d00adc5031ed` on `codex/ui-00-chart-nested-conditions`; final follow-up commit is recorded in the Git history after validation.
- **Scope:** Strict topology views retain every quotient vertex when SCC preservation prevents graph merges. Marker size and topology-ring offsets scale with visible node density; one scaled radius is used for collision placement, drawing, and hit testing. Graph partitions, edge aggregation, reachability data, and structural merge guards are unchanged.
- **Data:** Deterministic synthetic graph fixtures only. The Clinton corpus is not present in the mounted worktree and was not tested.

## Strict 10,000-SCC / 100,000-arc case

Command:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::production_quotient_overview_condenses_one_way_sccs_and_discloses_mixed_groups -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed. The strict view represented all 10,000 SCC vertices, scaled node markers to 0.607–0.831 of their prior radius, and measured 3.075 px minimum clearance using complete visual radii. The bounded overview still condensed to four screen nodes while retaining 100,000 entities and 100,000 arcs; folded/visible accounting reconciled to 100,000 pairs and records. Strict graph reachability backbone contained 9,999 edges. Reported screen modularity remained bounded `Q +0.507 / ΔQ +0.507`, strict `Q -0.000 / ΔQ +0.000`, and zoomed `Q -0.000 / ΔQ +0.000` for 2,180 of 10,000 visible vertices. Latest strict canvas diagnostic: 1,644 frames, 40.506 ms first complete frame, 17.407 ms maximum warmed frame, and 9.573 ms maximum warmed zoomed frame in the headless debug run. These debug timings are diagnostic, not release-budget results.

## 100,000-entity / 1,000,000-record hub-skew case

Command:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::hub_skew_and_parallel_records_preserve_structural_topology_at_scale -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed in 58.29 s. The graph contained 100,000 distinct pairs and 900,000 repeated records. The quotient retained 100 communities, 100 proxies, 100 articulation entities, and all 100,000 entities. The full glyph layout measured 2.020 px minimum clearance, including the outer status rings. The screen score was `Q +0.989 / ΔQ +0.000` for `100/100` nodes. Debug cold/warm frame diagnostics were 46.454/34.400 ms; analysis plus render test elapsed 14.872 s; peak RSS after analysis was 811,000 KiB. Debug timing is diagnostic only.

## Decorated-node geometry and picking

Command:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::topology_node_layout_separates_full_ring_bounds_and_scales_pick_radius -- --exact --nocapture
```

**PASS**, exit 0; 1 passed. Three coincident nodes carrying proxy, entity-articulation, and quotient-articulation rings were separated with at least 2 px clearance between complete glyph bounds, kept inside the viewport, and verified to use the same density-scaled radius for hover and click picking.

## Graph-theoretic compression regressions

Command:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline screen_compression -- --test-threads=1
```

**PASS**, exit 0; 18 passed, 0 failed, 1 opt-in scale test ignored. Coverage includes positive directed-modularity gain, SCC merge priority, aggregate cross-arcs after contraction, conductance constraints, bridges and articulation protections, negative modularity separation, directional core summaries, disconnected components, and aggregate count conservation.

## Full debug suite

Command:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline -- --test-threads=1
```

**PASS**, exit 0; 323 passed, 0 failed, 26 ignored in 290.32 s. Ignored checks include opt-in large scale benchmarks and the real Clinton-corpus UI case, whose locally retained input is unavailable. Several Clinton-scale synthetic fixtures did run and pass as part of the suite.

## Native X11 smoke review

The local fixture generator produced `/tmp/arch-notebook-native-dense-10k-100k.case.json`: 10,000 fictional entities, 100,000 relationship records, 900 weak components, SHA-256 `8f7127eee91ab5ea912e0865755202f3b05b35d0347012774c056ddd948318a8`.

The current debug app was launched with `--open-case <fixture> --open-topology` and isolated `XDG_DATA_HOME`, `XDG_CONFIG_HOME`, and `XDG_CACHE_HOME` paths under `/tmp`. Wayland startup returned `NoCompositor`; retrying with `WAYLAND_DISPLAY` unset opened the app on X11. `xwininfo` observed the Arch Notebook window at 1440×900. Visual inspection showed 10,000 entities / 100,000 relationships in the case pane and the rendered topology overview reporting 5,000 communities / 50,000 cross-community links, with component-tile glyphs visible. The app was stopped after the smoke review.

**PASS for launch/render smoke only; NOT a native interaction acceptance.** No click/hover/drilldown checklist was run. A full-desktop screenshot was inspected but not checked in because it included unrelated desktop applications; a later active-window capture attempt crashed Spectacle. No screenshot artifact is claimed. This does not verify analyst readability or replace a deliberate native visual review.

## Optimized topology stress

Both release commands used `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target` and ran offline against source commit `0abc1a448be0bf9bfdbd221e12d6374f3ae7d3e7`.

Strict 10k-SCC / 100k-arc command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::production_quotient_overview_condenses_one_way_sccs_and_discloses_mixed_groups -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed. The strict view retained all 10,000 vertices and a 9,999-edge reachability backbone. First complete frame: 4.105 ms; maximum warmed strict frame: 1.996 ms. The 2,180-node zoomed view had a 1.180 ms maximum transition frame. Bounded overview: four nodes, 131.003 ms analysis/render test path, and 7.026 ms maximum measured graph frame. These frame metrics cover the headless UI test harness, not native GPU/compositor behavior.

Hub-skew 100k-entity / 1m-record command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::hub_skew_and_parallel_records_preserve_structural_topology_at_scale -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed. The case retained 100 hubs/proxies/articulation entities across 100 quotient nodes, with `SCREEN Q +0.989 · ΔQ +0.000 · 100/100` and 2.020 px full-glyph clearance. Cold/warm graph frames: 10.184/5.752 ms; test elapsed 1.397 s; peak RSS after analysis: 801,440 KiB. The input is synthetic and does not substitute for the real Clinton corpus.

Large quotient UI command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed. The synthetic 100k-entity / 1m-link case produced 10k communities, 46 visible quotient nodes, and 47 selected/painted quotient edges while paging 240 source ties. The forced single-cell 10k-group fold produced 2 screen nodes / 1 edge and conserved 99,980 folded pairs, 49,999,996 folded records, and 9,998 folded cut members; 20 pairs, 5,004 records, and 2 cut members remained visible. Maximum preparation frame: 6.494 ms (dense-overview preparation 0.270 ms); maximum warmed frame: 0.961 ms. This is a synthetic optimized headless result, not native rendering or real-corpus acceptance.

## Production-scale parent click and drilldown

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed in 24.96 s. The rendered UI test clicked a real quotient parent in a 100k-entity / 1m-link chart, started the focused-analysis worker, waited for completion, and rendered the resulting child quotient. The selected focus contained 4,938 communities / 9,876 entities and 36,394 boundary ties / 43,460 endpoint pairs and records. The parent overview had 8 nodes / 19 ties, retained all 100,000 entities and proxy counts, and produced 6.400 ms cold / 2.093 ms warm headless frames. Peak RSS after the analysis worker was 1,137,480 KiB; peak during the worker was 1,414,860 KiB. This test supplies synthetic pointer events to the production egui app; it is not a physical native mouse review.

## Result and open acceptance

The previous strict geometry assertion failed with two nodes at the same center. After density-aware sizing, strict and hub-skew stress checks passed without changing graph-level contraction policy. Placement now checks complete visual bounds, including topology rings, and click/hover picking share the scaled target. Optimized headless stress frames pass the 16.7 ms reference budget in the tested fixtures. Production egui pointer-event tests verify quotient-parent click and drilldown at 100k/1m scale. A native X11 launch/render smoke succeeded, but native pointer interaction and analyst readability remain unverified. Graph compression on the real Clinton corpus also remains open. This evidence does not establish those acceptance gates.


## Current release recheck — 2026-12-18

The 100k/1m quotient and hub-skew tests were rerun on source commit `9db42e1b45b3867396d1064b5306bf3f8f9ca49a` with the optimized offline binary. Both passed. The quotient test again rendered 46 overview nodes / 47 painted ties and a 10k-group forced fold to 2 nodes / 1 edge, conserving 99,980 of 100,000 distinct pairs and 49,999,996 of 50,005,000 source records as folded. Its bounded audit found no reachability overstatement or loss among 2,162 reachable ordered pairs, but 2,115 pairs were shorter after compression and the maximum hop delta was 9,685. This is a severe distance-collapse diagnostic: the quotient is suitable only as a navigable overview at this forced LOD, not as a distance-preserving graph. The hub-skew fixture again retained 100 hubs/proxies/articulation entities across 100 nodes with no measured hop changes. Latest frame figures and exact output are in [GRAPH-COMPRESSION-100K-1M-RECHECK-20261218.log](GRAPH-COMPRESSION-100K-1M-RECHECK-20261218.log), SHA-256 `4d5f6093b151dc3f6d14c56aefe6e038c337b4a26e4bb334a11d852c5e96c1e8`.

## Quotient hop-audit and compression-policy recheck — 2026-12-18

A release recheck of the 100k-entity / 1m-link, 10k-group fixture reproduced the forced fold to 2 screen nodes and 1 tie, accounting for 99,980 folded pairs and 49,999,996 folded records. Its complete source-summary audit reports 0 reachability mismatches among 2,162 compared ordered pairs, but shortens 2,115 pairwise geodesics by as much as 9,685 hops. The graph remains a navigation overview; reachability preservation does not make its distances meaningful.

The audit now runs from complete hierarchy interaction summaries even when the canvas edge list is paged. A separate 25-node dense SCC regression confirms the bounded audit returns exact unchanged reachability and hop counts while `aggregate_edges_complete` is false. The audit work preflight increased from 20m to 80m estimated operations so the 1,250-node / 10k-summary case can be checked; a 6,000-node no-edge regression still declines before allocating adjacency. The canvas continues to disclose the 240-tie detail page separately.

A temporary depth-seven contraction-tree cap was evaluated and discarded. It increased the forced 10k quotient from 2 nodes to 1,250, yet still shortened 1,560,000 of 1,561,250 reachable quotient-node pairs by up to 8,736 hops. That is too little global distance improvement for the much larger picture, so no cap is included in the current implementation. The observed failure shows why a local contraction-depth bound alone cannot guarantee global geodesic preservation.

Release validation on source baseline `1d2ab91d24377f0565e4bb36049a13a61e25c333` (candidate audit patch):

- `tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links` — **PASS**, 100k/1m production chart and forced 10k-group quotient.
- `tests::production_paged_cyclic_scc_overview_keeps_full_graph_backbone_separate_from_detail_page` — **PASS**, full-summary audit is available during edge paging.
- `tests::screen_reachability_audit_reports_budget_and_direction_limits` — **PASS**, work-budget and unknown-direction fail-closed paths.
- `tests::topology_compression_help_explains_graph_invariants_and_summary_limits` — **PASS**, analyst help text describes paging-independent audit scope.

The four focused commands and the full `screen_` release filter (43 passed, 0 failed, 1 ignored) exited 0. The filter also reran modularity, conductance, role-fold, bridge/cut, centrality, geodesic, and reachability-oracle coverage. Raw log: [PAGED-QUOTIENT-REACHABILITY-AUDIT-20261218.log](PAGED-QUOTIENT-REACHABILITY-AUDIT-20261218.log), SHA-256 `9dc1052e86ea980f1f327df0631216450048c0d00fcfc936ea329972194d7986`.

## Graph compression contract and path-distortion UI — 2026-12-18

Compression currently has three graph-level stages: (1) directed-modularity communities form a hierarchy from distinct arcs; (2) screen LOD merges quotient groups using SCC preference, positive directed-modularity gain and non-worsening conductance, plus a separate exact weighted in/out-profile equivalence fold; (3) chart rendering aggregates inter-group ties and may draw a reachability backbone instead of every detail edge. Bridges, articulation points, weak ties, certified two-edge cuts, and selected core representatives constrain these reductions. Folded entities, endpoint pairs, and records remain counted in group details.

The guarantee is deliberately narrower than a distance-preserving graph reduction. SCC-aware backbones preserve directed reachability in supported complete views, while the bounded quotient audit measures reachability and unweighted shortest-hop changes against the uncompressed visible hierarchy. Neither modularity nor reachability guarantees geodesic distances or centrality. The 10k-group forced-fold stress fixture makes that distinction concrete: reachability mismatches were 0/2,162, but 2,115 paths shortened, with maximum hop change 9,685. Therefore the 2-node quotient is an orientation/navigation overview, not a valid path-length or centrality view.

The chart's `SCREEN Q` line labels the plain quotient hop result (`PATHS SHORTER`, `PATHS LONGER`, `PATH DISTORTION`, `PATHS MATCH`, or `PATH DIST N/A`). A second `PORTAL ROUTES` line audits a bounded directed min-plus transfer graph: each screen group exposes the hierarchy vertices incident to cross-group arcs as portals, internal directed shortest distances connect its portals, and cross-group arcs cost one hop. Any source member can start at a source-group portal and any target member can end at a target-group portal, so this summary preserves existential shortest-hop distances between displayed groups. It is distinct from the visual unweighted quotient, which can still shorten paths.

Validation on release source containing the portal audit:

- `tests::portal_transfer_summary_preserves_hops_through_a_folded_group` — **PASS**, a directed four-vertex path loses one hop in the plain quotient and is exact in the portal summary.
- `tests::portal_transfer_summary_matches_all_four_vertex_digraph_oracles` — **PASS**, exhaustively checked every four-vertex directed simple graph against Floyd–Warshall under two different screen partitions (8,192 graph/partition cases).
- `tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links` — **PASS**, the forced 10k-cycle fold preserved portal-audited hops for both reachable screen-node pairs (`Δ 0/2 · max 0`) while the ordinary quotient shortened 2,115/2,162 pairs by up to 9,685 hops. Max measured preparation frame was 6.028 ms; max warmed frame 0.813 ms.
- `tests::dense_topology_overview_exposes_bounded_reachability_audit` — **PASS**, portal audit is present on the production overview.
- `tests::clinton_scale_dense_quotient_compresses_clusters_and_preserves_boundaries` — **PASS**, 2,813 entities / 6,173 records in a synthetic Clinton-scale fixture; this is not the actual Clinton mailbox.
- Portal audit budget and unknown-direction checks — **PASS**, over-budget and direction-unknown cases fail closed.
- `screen_` release regression filter — **PASS**, 43 passed / 0 failed / 1 ignored; reran modularity, conductance, structural-role, cut, centrality, geodesic and reachability checks.

Raw release evidence: [PORTAL-ROUTE-SUMMARY-100K-1M-20261218.log](PORTAL-ROUTE-SUMMARY-100K-1M-20261218.log), SHA-256 `f8f08d72fce3e87373ac61767891aa6ee5d4905b7d66fae5366e2d18dacd8901`.

## Cached portal graph and route query — 2026-12-18

When the transfer graph fits its explicit work and memory limits, the overview cache now retains it instead of discarding it after the audit. Its directed Dijkstra query accepts source and target screen groups, returns an exact hop count, expands each internal transfer back to hierarchy-quotient vertices, and returns the displayed-group sequence. This provides the route data needed for the next chart interaction work. The chart currently reports the audit but does not yet let the analyst pick endpoints or highlight the returned route.

Current-source release validation:

- `tests::portal_transfer_summary_preserves_hops_through_a_folded_group` — **PASS**, exact route `0→1→2→3` crosses the folded middle group in 3 hops; the reverse query correctly returns no path.
- `tests::portal_transfer_summary_matches_all_four_vertex_digraph_oracles` — **PASS**, 8,192 directed graph / partition comparisons; every queried route matched source BFS and every returned consecutive vertex pair was a real directed arc.
- `tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links` — **PASS**, max preparation 5.168 ms and max warmed frame 0.838 ms with the portal graph retained.
- `screen_` release filter — **PASS**, 43 passed / 0 failed / 1 ignored.
- Clinton-scale structural fixture — **PASS**, synthetic 2,813-entity / 6,173-record case; actual mailbox unavailable here.

Raw release evidence: [PORTAL-PATH-QUERY-100K-1M-20261218.log](PORTAL-PATH-QUERY-100K-1M-20261218.log), SHA-256 `9b39379255029f2aebad0e5fe0acf5fb1ff5eb46d07894eddab940ca7cb62c96`.

**Remaining graph-theory work:** expose source/target selection and draw the returned weighted route in the chart, then adaptively refine a group when its boundary-transfer state exceeds memory/work budgets. Centrality still must be computed on the source or a validated weighted summary; the current portal audit does not make quotient centrality exact. The retained Clinton case path cited by earlier local evidence (`/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json`) is absent in this environment and no NFS/SMB mount is active. Only source PDFs are present under `TRANSCRIBE-QA`; they are not a replacement for the imported mailbox case. Current portal verification therefore uses synthetic large-scale data, and the actual Clinton input and native analyst interaction remain unverified.
