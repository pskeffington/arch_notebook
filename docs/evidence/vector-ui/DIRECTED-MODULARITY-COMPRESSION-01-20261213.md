# Directed modularity in community and screen compression

> **Historical semantics:** this report records the earlier record-weighted model. On 2026-12-15, structural community detection and screen compression changed to distinct ordered-arc weights while retaining record counts as activity totals. See [distinct-arc topology evidence](DISTINCT-ARC-TOPOLOGY-01-20261215.md) for the current model and validation.

## Follow-up: exact aggregate cross-edge gain (2026-12-13)

Screen-cell contractions now store each live quotient pair's directional arc totals and update them through a neighbor index when components merge. Each candidate is scored with the sum of all arcs between its current roots and their current directed in/out volumes. Initially non-positive eligible ties are retained in the deterministic candidate sequence: after another merge, multiple source ties can become one positive-gain quotient edge. The regression `directed_screen_compression_uses_aggregated_cross_arcs_after_merge` demonstrates this with reciprocal A↔B weight 10 and A↔C, B↔C weights 3: A↔B merges first, after which the aggregated tie to C becomes positive and contracts.

This corrects cross-edge aggregation and live gain evaluation. It remains a deterministic greedy heuristic: candidates keep their initial sort order, so gains are not globally re-ranked after every merge and this is not an optimality guarantee. The incremental merge update walks only neighbors of the two components; a release-scale timing run specifically measuring this coarsener remains outstanding.

| Check | Result |
|---|---|
| `cargo fmt --all && git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline directed_screen_compression -- --nocapture` | **PASS**, 3 passed, 0 failed |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | **PASS**, 269 passed, 0 failed, 21 ignored; 94.21 s |
| Source SHA-256 at test completion | `24dc8469e7e428c461cb65f0a9bfb5fda8b4b8b2cf68799685b19e26802d3b44` |

The tests verify the synthetic aggregate-arc condition and preserve existing directed gain and protected-bridge behavior. They do not establish production-scale coarsening timing or Clinton-corpus topology quality.

## Experiment: dynamically refreshed maximum-gain queue (2026-12-13; not retained)

An experimental version replaced the deterministic fixed candidate ordering with a max-heap keyed by current directed modularity gain. It refreshed only adjacent candidates and invalidated stale heap entries by generation. Small-graph checks passed, including a four-node weighted counterexample where the result differed from the fixed-order pass as intended.

However, the release 100k-entity / 1m-link quotient paint gate repeatedly failed. The first exact-source sample took 24.748 ms in dense overview preparation and 34.404 ms for the frame; a repeat took 23.877 ms / 34.346 ms. Removing a per-merge neighbor-vector allocation measured 24.212 ms; partitioning queues by screen cell measured 22.409 ms, still over the 16.7 ms budget. The experiment was removed from production source. Exact aggregate cross-edge accounting and live modularity gain rechecks remain in the fixed-order implementation.

| Check | Result |
|---|---|
| Dynamic candidate implementation: five focused compression tests | **PASS**, 5 passed, 0 failed |
| Dynamic candidate implementation: full offline suite | **PASS**, 271 passed, 0 failed, 21 ignored; 91.60 s |
| Dynamic release gate | **FAIL**, repeated 22.409–24.748 ms overview preparation vs 16.7 ms target |
| Production source after reverting the experiment | Restored to commit `b7ea72f`; clean source SHA-256 `24dc8469e7e428c461cb65f0a9bfb5fda8b4b8b2cf68799685b19e26802d3b44` |

The failure is a real performance regression in the experimental scheduler, not a failure of the retained implementation. The identical release gate has not yet completed on the retained exact-aggregate source; its large-scale timing remains **unverified**. The next engineering step is to move coarsening off the synchronous render path or develop a lower-overhead candidate structure while preserving aggregate directional weights, cut protections, deterministic output, and frame budget.

**Task / owner:** large-scale topology graphing / Codex orchestrator  
**Branch:** `codex/ui-00-chart-nested-conditions`  
**Baseline:** `8517ce1867965cd00b6ca522f08368bcd2e9fb0f`
**Source SHA-256:** `src/community.rs` = `265134d846041191dd14f43f9a500ad9a4dcb868f775fd604698ddf774025f25`; `src/main.rs` = `df21d5a6684ae32f3ec3dfd0f05506ef397f9e0fb96551401f943be41beee706`

## Change

The active chart community hierarchy now uses deterministic directed modularity with separate in-strength and out-strength terms. Each relationship record contributes one unit to its directed arc. An undirected record contributes a reciprocal pair of arcs. Repeated records therefore strengthen a sender/recipient tie; dates, confidence, and relationship type remain outside the partition model. Self-links and missing endpoints are excluded, isolates remain singleton communities, and disconnected fragments are split by weak connectivity after local moves.

Parent quotient arcs sum record weights and retain self-loops for internal volume. The chart's screen-cell compression uses the same directed modularity null model and record-weighted directional aggregates. A contraction still requires adjacency and same-cell placement, positive gain, and no protected cut. Quotient bridges and low-relative-strength ties remain incompatible; proxy, articulation, and maximum-core protections remain active.

### What a compressed node means

The graph first groups entities into detected communities, then builds coarser quotient levels. At the current zoom, each quotient vertex is placed in a 40 px screen cell. Only adjacent vertices in the same visible cell are candidates for a visual contraction. The merge score compares observed arcs between two components with the directed configuration-model expectation: `m_AB + m_BA - γ(kout_A·kin_B + kin_A·kout_B)/m`, with γ = 1 and total directed record weight `m`. The common modularity normalization is omitted because it does not change the score's sign. Only positive-score candidates with defined, non-worsening conductance merge. Parallel directional arcs are summed exactly as contractions proceed, while a fixed deterministic ordering keeps frame cost bounded.

The quotient retains internal and external record totals, direction, distinct entity-pair counts, and hierarchy membership. Structural constraints add complementary graph invariants: quotient bridges and low-relative-strength ties block contraction; quotient/entity articulation and proxy vertices remain explicit; maximum non-trivial k-core vertices remain explicit. Node size also reflects represented community count and distinct neighboring on-screen groups. Hover exposes complete incoming/outgoing record counts, undirected records, proxy/articulation counts, k-core range, internal ties, and conductance, independent of rendered edge paging. The graph legend states the actual merge rule (positive directed modularity gain); record volume is an input weight, not itself the gain.

### Conductance integration

Each displayed screen node now exposes conductance on the full active quotient graph at the current hierarchy level. Directed record arcs are symmetrized for this cut statistic: `φ(S) = cut(S, V\S) / min(vol(S), vol(V\S))`, where cut sums arcs in both directions and volume uses each vertex's in-strength plus out-strength. Internal quotient arcs and edges to off-screen vertices count toward volume, so viewport clipping and edge pagination do not change the value. When a parent is focused, the statistic uses that induced focus graph. A zero-volume complement or zero denominator is displayed as unavailable. A candidate contraction now also requires defined conductance for the resulting component, no worse than either input component. This avoids worsening the smaller-side boundary ratio and prevents collapsing the full visible graph into one node with no complement. It is a conservative local constraint, not a global sparsifier guarantee.

The coarsener returns each live component's total degree volume and internal degree volume while it already updates quotient strengths. Conductance therefore adds no extra graph-wide edge scan to overview preparation. A synthetic weighted case verifies the expected `2/42` value after contracting a dense pair behind a protected weak cut; additional cases verify a boundary-worsening merge is refused and a visible complement is retained. Conductance is computed on the current quotient and does not guarantee every source-entity cut.

| Verification | Result |
|---|---|
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline directed_screen_conductance -- --nocapture` | **PASS**, 2 passed, 0 failed — weighted cut/volume arithmetic and zero-complement handling. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_quotient_graph_coarsens_nodes_and_aggregates_intercommunity_edges -- --nocapture` | **PASS**, 1 passed, 0 failed — overview node and boundary aggregation. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_chart_paints_community_quotient_edges_instead_of_sampled_routes -- --exact --nocapture` | **PASS**, 1 passed, 0 failed — graph legend includes merge and conductance semantics. |
| `cargo fmt --all -- --check && git diff --check` | **PASS**, exit 0. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | **PASS**, 271 passed, 0 failed, 21 ignored; 95.87 s. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` | **PASS**, exit 0; four pre-existing dead-code warnings. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --locked --offline` | **PASS**, exit 0; four pre-existing dead-code warnings. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline` | **PASS**, exit 0; optimized app build completed in 2m12s with four existing dead-code warnings. |
| Synchronous overview release gate before worker offload | **FAIL**, exit 101 — max complete frame 25.489 ms, overview 13.928 ms, versus 16.7 ms target. Two immediate candidate repeats before removal of an unnecessary roots-vector copy also failed at 23.185 and 23.748 ms (overview 12.539 and 12.933 ms). |
| Same release gate at pre-conductance commit `163693f` | **FAIL**, exit 101 — max complete frame 31.202 ms, overview 17.250 ms. This comparison showed host/run variability and did not establish a candidate pass. |

### Large-chart frame follow-up: asynchronous quotient and entity index

The synchronous quotient miss came from running the cold screen-cell coarsener inside the chart frame. For unfocused hierarchy levels over 600 vertices, the UI now requests the exact viewport-specific overview on a worker. It shows a preparation label, reuses a matching cached result, and rejects stale results after graph, zoom, pan, viewport, page, or hierarchy changes. Only one overview worker runs per chart at a time, so rapid view changes do not enqueue unbounded full-graph jobs. The completed overview still contains the full selected graph and its edge budget.

The same frame trace showed the dense analysis pane falling back to a synchronous 100k-entry UUID→row index when no matching position worker existed. That fallback now builds on a dedicated worker; the existing position worker remains the preferred shared build when it is active. Pending lookups show the preparation fallback until the current chart/revision index is available.

| Verification | Result |
|---|---|
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline async_topology_overview_discards_stale_view_and_caches_latest_result -- --nocapture` | **PASS**, 1 passed, 0 failed — stale viewport result is discarded and latest result cached. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_chart_analysis_reuses_position_worker_index_without_ui_rebuild -- --nocapture` | **PASS**, 1 passed, 0 failed — shared position-worker index is reused and fallback index completes asynchronously. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | **PASS**, 274 passed, 0 failed, 21 ignored; 101.23 s, including the Clinton-scale synthetic compression regression. |
| Conductance-aware contraction regressions (`directed_screen_conductance_blocks_boundary_worsening_merge`, `directed_screen_compression_keeps_a_visible_complement`, and existing directed compression cases) | **PASS** in the full suite; confirms worsening/undefined-complement merges are refused while positive-gain and protected-cut cases remain covered. |
| `src/main.rs` SHA-256 after conductance integration and async chart workers (before the scale-matched test) | `8d6fdaf52ee37fc9922f928012aa7d44021ae3f48d6b50f262533e2c10c27a2c` |
| Three consecutive release 100k / 1m / 10k-community quotient-paint gates after conductance integration | **PASS**, exit 0 each. Max preparation frames: 7.779, 8.890, 9.703 ms; dense overview phases: 0.272, 0.212, 0.292 ms; max warmed frames: 2.788, 3.119, 3.099 ms. All remain under 16.7 ms. Each drew 57 nodes and 240 edges. |

Release command for each gate run: `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1`. This is a headless CPU test; native GPU/compositor timing is outside its scope. The current three-run headless gate **PASS** does not establish native rendering margin.

These mechanisms integrate modularity with connectivity, core structure, and a quotient-level conductance constraint, but they do not make the screen quotient a formal cut sparsifier. Modularity can favor different partitions at different resolutions; bridge and articulation protection applies to the analyzed quotient level, not every source-graph cut. Low-relative-strength remains a local screening heuristic, and conductance is not an exact min-cut. The monotonic conductance gate should next be evaluated on the Clinton corpus and across hierarchy levels to measure its effect on visual compression and analyst-visible boundaries.

The implementation is a dependency-free local-move heuristic, not Louvain or Leiden and not a globally optimal partition. It uses resolution γ = 1.0, UUID-ordered traversal, at most 50 sweeps, and deterministic tie resolution. Entity-level proxy betweenness, articulation vertices, k-core, bridge detection, quotient edge width, and edge-pair counts remain undirected / distinct-pair measures. Consequently, repeated-record volume changes modularity grouping and screen contraction but does not inflate those separate structural statistics or the edge-width encoding.

Screen-compressed node hover summaries now also report complete external directed record volume entering and leaving the visible node, plus incident undirected records. These totals come from the full hierarchy quotient summaries (or all source interactions for compatibility previews), independent of the 240-edge paint/detail-page budget. Internal ties remain separately counted. This makes sender/receiver imbalance inspectable after screen coarsening while retaining the distinction between record volume and distinct-pair topology.

The 10k-community UI stress exposed two avoidable costs in the first graph frame: the navigator rebuilt a second compressed graph synchronously, and the right pane expanded every community detail section. The navigator now presents a brief preparation state, builds its independently scaled view on the next frame, and caches it. On charts over 1,000 entities, the community list and tie details start collapsed with group and tie counts in the header; analysts can expand the exact same virtualized lists on demand.

## Verification

| Check | Result |
|---|---|
| `cargo fmt --all -- --check && git diff --check` | **PASS**, exit 0 |
| Directed modularity tests | **PASS** — one-way star differs from undirected partition; transpose is stable; weighted bridge changes the grouping; duplicate record and insertion-order cases are deterministic |
| Directed screen tests | **PASS**, 3 tests — in/out null-model gain, zero-gain one-way tie stays separate, reciprocal positive-gain tie contracts, protected quotient bridge remains separate |
| Compressed-node directed boundary summary | **PASS** — `dense_quotient_graph_coarsens_nodes_and_aggregates_intercommunity_edges` verifies inbound/outbound/undirected totals against full quotient aggregates on a coarsened node, independently of edge rendering |
| Dense edge-budget boundary conservation | **PASS** — `dense_compressed_graph_bounds_edge_map_and_discloses_detail_slice` verifies each node's in/out totals over the complete 300-edge K25 quotient while the renderer emits only the 240-edge page |
| Existing screen compression tests | **PASS**, 12 passed, 0 failed — disconnected components, cuts, weak ties, proxies, articulations, cores, edge-page conservation, and live-gain recheck |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | **PASS**, 268 passed, 0 failed, 21 ignored; 94.17 s on this turn's compressed-node directed boundary summary. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` | **PASS**, exit 0; four existing dead-code warnings. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --locked --offline` | **PASS**, exit 0; four existing dead-code warnings. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` after UI refinements | **PASS**, 268 passed, 0 failed, 21 ignored; 94.52 s. |
| Headless navigator behavior: `tests::dense_chart_paints_community_quotient_edges_instead_of_sampled_routes` | **PASS** — main topology appears immediately, navigator reports preparation for one frame, then displays the compressed quotient graph. |
| Cache behavior: `tests::topology_graph_overview_cache_reuses_only_matching_view_inputs` | **PASS** — deferred view is prepared once and reused for matching inputs. |
| Release 10k-community quotient paint stress: `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, exact current source; 100k entities / 1m links / 10k injected communities; 57 visible quotient nodes and the full 240-edge page; maximum preparation frame 15.264 ms; maximum warmed frame 8.329 ms. Dense overview measured 5.292 ms and total update 13.415 ms. Four consecutive runs on this source measured 15.264, 15.243, 14.602, and 14.448 ms maximum preparation; warmed frames were 8.329, 6.720, 6.544, and 7.031 ms. Earlier same-case runs reached 18.971–21.534 ms before the navigator and sidebar changes, and 17.516 ms after only the navigator change. |
| Release hierarchy stress: `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1` | **PASS** on a run: 100k entities / 1m directed relationship records; levels `[50,000, 8]`; 8 quotient nodes / 19 edges; all 100k entities and proxies accounted for; cold frame 16.119 ms, warm 3.917 ms; analysis-to-focus elapsed 11.477 s; peak RSS 1,212,156 KiB. |
| Same release stress, repeat | **INTERMITTENT** — two subsequent cold-frame samples missed the 16.7 ms gate at 18.349 ms and 17.676 ms. Dense overview phases were 3.02–4.10 ms; the test remains sensitive to whole-frame load. Do not report the cold-frame gate as stable. |

### Production topology analysis / graph UI stress

The separate opt-in `tests::million_link_topology_analysis_runs_in_worker_and_renders_bounded_map` exercises the production proximity analysis worker and chart UI with 100k entities and 1m links. It completes functionally with all 100k entities reachable, 88,959 within-hop contact groups, 866,169 cross-group interactions, 100k proxy candidates, and a disclosed 48-group / 48-interaction map sample. This is the proximity-analysis graph view, not the detected-community quotient paint fixture above.

| Release frame-budget invocation (`ARCH_NOTEBOOK_TOPOLOGY_100K_1M_FRAME_BUDGET=1`, locked/offline, optimized, one test thread) | Result |
|---|---|
| Exact command: `ARCH_NOTEBOOK_TOPOLOGY_100K_1M_FRAME_BUDGET=1 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline million_link_topology_analysis_runs_in_worker_and_renders_bounded_map -- --ignored --exact tests::million_link_topology_analysis_runs_in_worker_and_renders_bounded_map --nocapture --test-threads=1` | Applied to each listed release sample |
| First observed run | **FAIL**, completion frame 18.711 ms |
| Second observed run | **FAIL**, completion frame 17.807 ms. Slow-frame breakdown: chart canvas render 8.384 ms, navigator 4.393 ms, analysis pane 3.068 ms, left pane 1.609 ms, tab toolbar 0.474 ms; update 14.594 ms plus tessellation and surrounding frame work |
| Subsequent runs | **PASS** at 6.453 ms, 7.314 ms, and 6.925 ms maximum complete frame |
| Debug functional runs | **PASS**; maximum complete frames varied from 20.571 to 31.232 ms, as expected for an unoptimized build |

To address the measured navigator share, the large-chart marker sample is now capped at 600 (down from 1,200); selected entities remain prioritized and the UI continues to label the navigator as sampled. The navigator bound/selection test and production sampled-state UI test both pass. With the 600-mark cap, three consecutive optimized gate runs pass at 8.419, 7.563, and 6.049 ms. Slow-frame navigator phases were 0.272–1.011 ms in these samples. This reduces navigator work; continued sampling under competing/native display load is still needed to establish a stable application-wide budget.

Pre-cap passing output is preserved in [`TOPOLOGY-100K-1M-RELEASE-STRESS-20261213.log`](artifacts/TOPOLOGY-100K-1M-RELEASE-STRESS-20261213.log); current 600-mark output is in [`TOPOLOGY-100K-1M-NAV600-RELEASE-STRESS-20261213.log`](artifacts/TOPOLOGY-100K-1M-NAV600-RELEASE-STRESS-20261213.log). The production frame gate passed three consecutive times after the cap, following two slower pre-cap misses. More controlled load runs and native rendering validation are required before asserting a consistent 60 fps result.

The latest directed-summary refinement is covered by the full offline suite, and its added edge-budget conservation assertion passed on the 300-edge K25 fixture. Four consecutive release quotient-paint stress runs on that source remained below 16.7 ms (14.448–15.264 ms). Earlier identical-case runs on prior revisions missed the limit; continue monitoring margin under native display load. A fresh Clinton topology rerun remains unavailable because this checkout has the aggregate QA summary but not the retained case/database files.

An earlier production hierarchy rerun on this branch recorded a 12.888 ms cold quotient frame and a 3.039 ms warmed frame for 100k/1m data, including parent drill-down. The named Clinton corpus and native GPU/compositor path were not available in this worktree/environment and are not validated by these synthetic stress runs.

**Changed paths:** `src/community.rs`, `src/main.rs`, `README.md`, `RELEASING.md`, this evidence note, `docs/evidence/vector-ui/artifacts/TOPOLOGY-100K-1M-RELEASE-STRESS-20261213.log`, and `docs/evidence/vector-ui/artifacts/TOPOLOGY-100K-1M-NAV600-RELEASE-STRESS-20261213.log`.
**Next action:** stabilize the production 100k/1m completion-frame budget, then run the real Clinton corpus through the directed hierarchy and inspect the rendered topology, proxy ranking, and cut behavior.

### Real-corpus follow-up — 2026-12-13

The retained Clinton case is unavailable in this workspace at the path used by prior corpus QA. A fresh check found no NFS, NFS4, or CIFS mount, and the expected case file is absent. The local Clinton QA JSON contains aggregate metadata only; it is not a graph fixture. Earlier Clinton results therefore do not validate this conductance change.

| Check | Result |
|---|---|
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::compressed_silo_topology_preserves_proxies_and_structural_summary -- --exact --nocapture` | **PASS**, 1 passed on the synthetic Clinton-scale silo fixture (2,813 entities / 6,173 records); all entities and proxy counts remain conserved at the coarsest hierarchy view. This fixture is synthetic and does not validate the new constraint against mailbox data. |
| Current-head retained Clinton topology/UI tests | **BLOCKED**, source case file unavailable; no fresh corpus claim is made. |

Next validation: remount or restore the retained Clinton case, then run the retained-corpus topology and production-UI tests on the current branch and compare pre/post compression node counts, conductance values, proxy visibility, and boundary-edge conservation.


### Clinton-scale synthetic screen compression fixture

Because the retained mailbox case is absent, a generated graph now directly exercises the screen coarsener at the same entity/record counts. It has 2,813 vertices, 6,173 record-weighted ties, eight dense clusters, eight protected broker vertices, seven protected inter-cluster bridges, and 13 isolates. All vertices are forced into one screen cell so the test measures topology-aware compression rather than layout spreading.

| Check | Result |
|---|---|
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::clinton_scale_dense_quotient_compresses_clusters_and_preserves_boundaries -- --exact --nocapture` | **PASS**, 1 passed; 2,813 vertices / 6,173 records condense to 40 screen nodes (98.6% reduction), with all 8 protected proxies, all 7 boundary bridges, and all 13 isolates preserved. |
| Same test in optimized release mode | **PASS**, 1 passed; same 40-node result; coarsener test completed in 0.02 s. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::clinton_scale_hub_skew_and_parallel_records_keep_brokers_explicit -- --exact --nocapture` | **PASS**, 1 passed; 2,813 vertices / 6,173 records condense to 37 nodes with 574 high-multiplicity records, preserving 8 protected brokers, 7 bridges, and 13 isolates. |
| Same hub-skew test in optimized release mode | **PASS**, 1 passed; same 37-node result; coarsener test completed in 0.01 s. |
| `src/main.rs` SHA-256 including dense scale-matched fixture, before hub-skew test | `c4fe7984587427cc03d212c56ccef47fcd6445a935b52fdbbc12a50ea1be7389` |
| `src/main.rs` SHA-256 including hub-skew and parallel-record fixture | `339d1857a6cbae0f578413dbd71a204cc6c60c8a7e15d31c82dbac31a18d7c9e` |
| Full offline suite on this source | **PASS**, 275 passed, 0 failed, 21 ignored; 99.06 s. |

This fixture validates graph-structure behavior at Clinton scale, not the content or degree distribution of the actual Clinton mailbox. Real-corpus compression and visual validation remain open until the retained case is restored.

### Graph-theory integration: avoid protecting every proxy candidate (2026-12-13)

The scale-matched coarsener fixture above exercised a hand-built quotient and did not cover the production community detector. Extending the same synthetic records through `detected_community_analysis_snapshot` and `dense_community_graph_overview` revealed that the detector marked 2,092 of 2,813 entities as cross-community proxies across 1,253 quotient vertices. The previous rule protected every proxy-bearing quotient vertex, so despite the coarsener itself reaching 40 nodes, the actual production overview rendered all 1,253 vertices. That was graph-theoretically overprotective: proxy status is a ranking signal, whereas articulation points and quotient bridges encode cut constraints.

The overview now protects the highest-ranked proxy in each occupied screen cell as a standalone anchor. Proxy ranking uses the existing order (betweenness, participation coefficient, distinct community contacts, then neighbor count, with deterministic UUID tie breaking). Other proxy counts remain exact in compressed-node summaries. Articulation entities, quotient articulation vertices, quotient bridges, and the per-cell maximum non-trivial k-core representative remain protected. This keeps representative brokerage visible while allowing dense connected peers to condense.

| Verification | Result |
|---|---|
| `cargo test --locked --offline clinton_scale_dense_quotient_compresses_clusters_and_preserves_boundaries -- --nocapture --test-threads=1` | **PASS**, 1 passed; synthetic production detector/overview: 2,813 entities, 6,173 records, 1,253 detected base communities / quotient vertices → 33 rendered nodes; all 2,092 proxy counts conserved, all four detected hierarchy bridges visible, and the top-ranked proxy remains standalone. This is >97% reduction from the detected quotient vertices. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline clinton_scale_dense_quotient_compresses_clusters_and_preserves_boundaries -- --nocapture --test-threads=1` | **PASS**, same output in optimized build; 1 test passed, 0.28 s test runtime after 3m05s compilation. |
| `cargo test --locked --offline dense_screen_compression_preserves_proxy_and_articulation_vertices -- --nocapture --test-threads=1` | **PASS**, 1 passed; legacy analysis without ranked proxy records still preserves explicit proxy and articulation vertices. |
| `cargo fmt --all -- --check && git diff --check` | **PASS**, exit 0. |
| `cargo test --locked --offline` | **MIXED**, 274 passed, 1 failed, 21 ignored in 124.20 s. The unrelated 100k-entity `large_community_analysis_runs_in_worker_for_100k_entities_and_100k_records` timed out under suite load waiting for worker completion. |
| Same 100k worker test, isolated with `--test-threads=1` | **PASS**, 1 passed in 30.66 s. This supports a load-sensitive timeout; it does not convert the full-suite result to PASS. |

The test forces hierarchy positions into one screen cell to exercise worst-case visual overlap. It validates partition, brokerage-anchor selection, cut preservation, entity/proxy conservation, and the production aggregation path, but not the mailbox's semantic topology or GPU/native visual quality. The retained Clinton case remains unavailable in this workspace.

### 100k/1m frame-budget regression and worker-prepared proxy ranks (2026-12-13)

Running the actual production hierarchy stress after introducing proxy anchors uncovered a regression that the isolated synthetic overview did not show. The release test measured 31.127 ms for the cold complete chart frame, including 24.090 ms in dense overview preparation, over the 16.7 ms target. The new overview was mapping every ranked proxy UUID back to its base community during the frame.

Proxy rank aggregation now runs while the analysis worker builds the hierarchy. Each hierarchy vertex stores the rank of its strongest proxy descendant. Frame preparation checks only the visible quotient vertices and selects the best rank per screen cell; it performs no per-proxy UUID lookup. Legacy hand-built analysis fixtures retain a fallback path.

| Verification | Result |
|---|---|
| Production 100k/1m hierarchy release gate before rank precomputation | **FAIL**, cold frame 31.127 ms; dense overview preparation 24.090 ms, exceeding 16.7 ms. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact tests::community_hierarchy_worker_handles_100k_entities_and_1m_links --nocapture --test-threads=1` | **PASS**, two consecutive post-fix runs. Both represent 100k entities, 1m links, 100k proxy candidates, 8 quotient nodes and 19 edges. Cold/warm frames were 8.066/2.484 ms and 8.998/3.509 ms; worker analysis elapsed 10.868/10.778 s; peak RSS 1,237,380/1,212,040 KiB. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline hub_skew_and_parallel_records_preserve_structural_topology_at_scale -- --ignored --exact tests::hub_skew_and_parallel_records_preserve_structural_topology_at_scale --nocapture --test-threads=1` | **PASS**, 100k entities / 1m records; 100 hubs are articulation points and all remain visible; 100 unique quotient pairs and 100 records are summarized despite 900k duplicates; 6.537 ms cold / 2.350 ms warm frame; 1.314 s analysis elapsed. |
| `cargo check --locked --offline` | **PASS**, exit 0; four existing dead-code warnings. |
| Focused synthetic production compression test and legacy proxy/articulation test | **PASS**, each 1 passed; see preceding table. |
| `cargo test --locked --offline` | **PASS**, 275 passed, 0 failed, 21 ignored; 97.97 s. |
| Optimized Clinton-scale synthetic production compression test on rank-precomputation source | **PASS**, 1 passed; 1,253 → 33 rendered nodes, 2,092 proxies and four bridges conserved. |

The two post-fix cold-frame samples are 8.066–8.998 ms, below the 16.7 ms threshold, but remain a small sample. The 100k/1m fixtures are synthetic, and these timings do not establish native GPU/compositor performance.

### Surface the identity of the key proxy anchor (2026-12-13)

Proxy totals were visible on compressed nodes, but the graph did not distinguish the per-cell top-ranked broker from other aggregated candidates, and hover reported only a count. The strongest proxy anchor now has a bright gold ring and its source entity name in the node tooltip. Other nodes with proxy totals retain a dim gold ring and the exact aggregated count. Articulation and quotient-articulation rings remain independent. The production overview carries the proxy UUID from the precomputed hierarchy rank into the visible node; the UI resolves its display name from the current chart entity index.

| Verification | Result |
|---|---|
| `quotient_proxy_anchors_are_distinct_from_aggregated_proxy_counts` | **PASS**, verifies separate anchor/aggregate ring colors, broker-name hover text, and exact proxy count disclosure. |
| Clinton-scale synthetic production detector/overview test in debug and optimized release | **PASS**, 2,813 entities / 6,173 records; 1,253 quotient vertices → 33 rendered nodes; all 2,092 proxy counts and four hierarchy bridges conserved; top-ranked proxy identity remains on its standalone node and appears in hover text. Release test runtime 0.11 s after build. |
| Full offline suite | **PASS**, 277 passed, 0 failed, 21 ignored; 102.16 s. |
| Optimized 100k/1m hierarchy frame gate | **PASS**, 100,000 proxy counts conserved; 8 quotient nodes / 19 edges; 6.465 ms cold / 2.559 ms warm frame; 11.376 s worker analysis; peak RSS 1,237,264 KiB. |
| `cargo fmt --all -- --check && git diff --check` and `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` | **PASS**, exit 0; four existing dead-code warnings. |
| Source SHA-256 | `src/main.rs` = `2ed744f2aacb846c4cb553dd55c5ffae6806b07f324ccbba80b64b9e11009dae`. |

These checks validate proxy identity propagation and model/UI hover semantics. The optimized frame sample uses a synthetic graph; native community-quotient visual inspection remains unverified because this session cannot send input to the display.

### Current-source release renderer retest (2026-12-14)

The optimized renderer stress was rebuilt with the proxy-anchor UI integration present in the current worktree. This distinguishes the 10k injected-community renderer fixture from the separate production hierarchy test: it measures dense quotient chart rendering for 100k source entities and 1m links, not community-detector quality.

| Verification | Result |
|---|---|
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, two consecutive current-source runs; 100k entities / 1m links / 10k injected communities; 57 visible nodes and 240 visible edges. Cold max frames 9.784 ms and 9.316 ms; warmed max frames 2.868 ms and 3.240 ms; both cold samples are below 16.7 ms. |
| Same release stress with default release profile settings | **NOT RUN TO COMPLETION**, compilation produced no output and was stopped; the successful reruns used the repository's documented low-resource release settings above. |
| `cargo test --locked --offline -- --test-threads=1` | **PASS**, 277 passed, 0 failed, 21 ignored; 265.03 s. The previously load-sensitive 100k worker test passes when the suite is serialized. |
| `src/main.rs` SHA-256 | `2e4e8db88382622d68a0497c6d2cfc0786299324432f4c1a2c43da78a3d769ea` |

The successful runs cover current-source CPU/headless rendering only. They do not validate native GPU/compositor presentation or the actual Clinton corpus. The full serial suite passed; 21 opt-in tests, including the separate renderer and production hierarchy stresses, are excluded from that suite.

### Repeated production hierarchy and hub-skew stress (2026-12-14)

To check the production hierarchy frame gate separately from the injected quotient-paint fixture, the ignored 100k/1m worker stress was run three consecutive times against the pushed proxy-anchor source. A second stress uses 900k duplicate records over 100k unique endpoint pairs to verify that record multiplicity does not overwhelm distinct-neighbor topology.

| Verification | Result |
|---|---|
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, three consecutive runs; 100k entities / 1m links; 50,000 base groups → 8 parent communities; 100k proxy counts conserved; 8 nodes / 19 quotient edges; clicked parent exposes 36,394 boundary ties / 43,460 distinct endpoint pairs / 43,460 records. Cold/warm quotient frames: 12.125/4.485 ms, 6.328/3.090 ms, and 7.480/2.748 ms. Each cold sample is below 16.7 ms. Analysis-to-focus elapsed 10.894–10.985 s; peak RSS 1,211,988–1,212,196 KiB. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::hub_skew_and_parallel_records_preserve_structural_topology_at_scale -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 100k entities / 1m records; 100k unique pairs, 900k duplicates, 100 hubs with 1,001 unique neighbors each; all 100 hubs are articulation entities and remain as 100 quotient nodes; all 100 unique quotient pairs retained. Cold/warm graph frame 9.349/4.088 ms; analysis elapsed 1.301 s; peak RSS 765,096 KiB. |

These synthetic release tests exercise CPU/headless layout and topology summaries. Their pass results do not validate the actual Clinton mailbox, native visual readability, or GPU/compositor behavior.

### Cut-aware pagination for non-bridge multi-edge cuts (2026-12-14)

A larger failure fixture showed that dense topology paging contradicted its “cut ties first” label. In a 250-module chain of dense K4 subgraphs, each adjacent module pair was connected by two weak ties. The entire graph had no individual bridge edges, but each pair of ties formed a real two-edge cut set. The fixture used 1,000 quotient vertices and 1,998 ties. Before the fix, only 60 of the 498 weak ties appeared on the first 240-interaction page because fallback ordering used source order and pair weight.

Hierarchy interaction ordering now assigns each source tie the highest structural priority of its mapped quotient edge across levels: formal quotient bridges first, then low-relative-strength ties, then ordinary ties ranked by distinct endpoint-pair weight and relationship count. The existing fallback page consumes this deterministic order, so analysts see non-bridge cut signals early without presenting them as certified bridges. Page offsets still reveal every tie, and internal plus external distinct-pair totals remain conserved for each page.

| Verification | Result |
|---|---|
| Pre-fix `large_dense_quotient_compression_preserves_non_bridge_multi_edge_cuts` | **FAIL**, exit 101; first overview page exposed 60 of 498 low-relative-strength ties. This failure motivated the ordering fix. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::large_dense_quotient_compression_preserves_non_bridge_multi_edge_cuts -- --exact --nocapture --test-threads=1` | **PASS**, 1 passed; 1,000 vertices condense within modules; first page shows 240 weak ties; all 498 ties are discoverable across pages; all page-level distinct-pair totals are conserved; the graph has no single-edge bridges and no cut is mislabeled as one. |
| Optimized same scale regression with release profile (`CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::large_dense_quotient_compression_preserves_non_bridge_multi_edge_cuts -- --exact --nocapture --test-threads=1`) | **PASS**, 1 passed; 0.04 s test runtime after build. |
| Existing `community_interaction_pages_prioritize_cut_ties_from_coarser_levels`, `dense_screen_compression_preserves_low_strength_multi_edge_cut_signal`, and `dense_screen_compression_conserves_aggregate_counts_across_edge_pages` | **PASS**, each 1 passed. |
| Production `community_hierarchy_worker_handles_100k_entities_and_1m_links` after ranking change | **PASS**, 100k entities / 1m links; 50,000 → 8 hierarchy groups; 100k proxies represented; 36,394 focused boundary ties / 43,460 endpoint pairs; 8.365 ms cold / 3.202 ms warm quotient frame; analysis-to-focus 13.353 s; peak RSS 1,238,236 KiB. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline -- --test-threads=1` | **PASS**, 278 passed, 0 failed, 21 ignored; 282.94 s. |

The cut signal remains heuristic (low relative to endpoint incident means), while amber bridges retain formal single-edge connectivity semantics. The large fixture validates compression and paginated headless UI data, not native visual quality or real-mailbox semantics. `src/main.rs` SHA-256: `df1c178335dfb6aba87614bf73890eb549837761fd1482ba73dece66e4ca7a7e`.
