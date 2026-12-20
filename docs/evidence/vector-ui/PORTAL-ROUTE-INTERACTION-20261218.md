# Analyst-selected portal routes — 2026-12-18

- **Task / owner:** Large-scale topology Q/A and graph interaction / Codex implementation session
- **Source baseline:** `63343843befb975560721e78667089f541ec92f5` on `codex/screen-centrality-rank-retention-20261217`
- **Scope:** Connect the cached directed portal-path query to the production topology canvas. This is a transient UI selection; it does not change or save case data.
- **Input:** Synthetic directed quotient fixture with a compressed middle group. No Clinton mailbox input was used.

## Interaction

In topology graph mode, Shift-click a displayed group to set the source, then Shift-click a target. The canvas queries the retained portal graph and highlights the exact directed route in gold, including an arrow and node rings; the source-only state has a cyan ring. The readout shows the exact hop count and displayed group count. A missing route or unavailable portal graph is reported in the canvas label. Shift-click after a completed path starts a new source selection. Escape clears the route state. Plain click retains the existing zoom/drilldown behavior. Route group identities are checked against the current overview before drawing so stale screen indices are not used after a view change.

The route is exact for the cached directed portal summary and its represented hierarchy vertices. The ordinary quotient edge drawing may still shorten paths; this interaction does not make quotient centrality exact.

## Verification

- `cargo fmt --all -- --check` — **PASS**, exit 0.
- `git diff --check` — **PASS**, exit 0.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline portal_route_selection_resolves_and_retains_displayed_group_path -- --test-threads=1` — **PASS**, exit 0; source/target selection returns the three-hop path through the folded group and resolves its node identities for drawing.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline clicking_rendered_parent_node_starts_scoped_topology_drilldown -- --nocapture` — **PASS**, exit 0; headless production-canvas pointer test Shift-clicks a source and target, verifies the exact one-hop portal route and gold route segment, then confirms plain click still starts parent drilldown.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline screen_compression -- --test-threads=1` — **PASS**, exit 0; 19 passed, 0 failed, 1 ignored.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` — **PASS**, exit 0. It emitted 18 dead-code warnings for existing unused helpers and fields; no new route code warnings were emitted.

## Remaining acceptance

This validates the production egui event and paint path in a headless test. Native physical-pointer acceptance, the real Clinton mailbox, and persisted visual evidence remain open. The interaction is read-only and local.

## Optimized release recheck — final portal query coverage

Source was rebuilt and all release commands used one exported target directory and profile configuration (`CARGO_PROFILE_RELEASE_LTO=false`, `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8`, `CARGO_BUILD_JOBS=1`, `CARGO_TARGET_DIR=/tmp/arch-notebook-target`). The 100k/1m stress test now also calls the portal shortest-path query on its forced 10k-group fold and verifies the returned one-hop displayed route.

- `cargo test --release --locked --offline screen_ -- --test-threads=1` — **PASS**, exit 0; 44 passed, 0 failed, 1 ignored.
- `cargo test --release --locked --offline portal_route_selection_resolves_and_retains_displayed_group_path -- --test-threads=1` — **PASS**, exit 0; 1 passed.
- `cargo test --release --locked --offline clicking_rendered_parent_node_starts_scoped_topology_drilldown -- --test-threads=1` — **PASS**, exit 0; 1 passed.
- `cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` — **PASS**, exit 0; 1 passed in 3.34s. It verified 100,000 entities / 1,000,000 links, 46 overview nodes / 47 quotient edges, a 2-node forced 10k-group fold, exact route query `0→1` at one hop, and portal distance delta 0/2,162. The visual quotient still shortens 2,115/2,162 other hop pairs, maximum 9,685.

Optimized diagnostic: max preparation frame 6.242 ms; dense quotient preparation 0.212 ms; max warmed frame 0.968 ms. These remain headless egui metrics.

## LOD-change status follow-up — 2026-12-18

The route label now validates its stored community identities against the current overview. If a completed path is no longer fully represented after zoom/focus changes, the canvas reports `ROUTE GROUPS CHANGED`; if only its selected source is stale, it reports `ROUTE SOURCE NOT VISIBLE AT THIS LOD`. The route overlay already required all stored identities to resolve, so this makes the status consistent with the rendered result.

- `cargo fmt --all -- --check` — **PASS**, exit 0.
- `git diff --check` — **PASS**, exit 0.
- Debug `portal_route_selection_resolves_and_retains_displayed_group_path` — **PASS**, including both stale-path and stale-source label cases.
- Debug `clicking_rendered_parent_node_starts_scoped_topology_drilldown` — **PASS**.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` — **PASS**, exit 0; 18 existing dead-code warnings, no route-code warnings.
- Release `portal_route_selection_resolves_and_retains_displayed_group_path` — **PASS**, exit 0.
- Release `clicking_rendered_parent_node_starts_scoped_topology_drilldown` — **PASS**, exit 0.

## Graph-theoretic compression recheck — 2026-12-18

- **Task/owner:** Large-scale topology compression QA / orchestrator.
- **Baseline:** `6e424ea2224882bf856bc8f66def335cc7972ea2`, branch `codex/screen-centrality-rank-retention-20261217`.
- **Scope:** Release-mode graph compression guards, proxy preservation, reachability audit, and 100k-entity production overview stress fixture. The stress fixture is synthetic Clinton-scale data, not the Clinton email corpus.
- **Environment:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target`, `CARGO_PROFILE_RELEASE_LTO=false`, `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8`, `CARGO_BUILD_JOBS=1`; Cargo ran offline and locked.

| Check | Result |
| --- | --- |
| Release test binary build (`cargo test --release --locked --offline --no-run`) | **PASS**, exit 0. |
| Full `screen_` release test selection | **PASS**, 44 passed, 0 failed, 1 ignored; includes centrality, path-distortion, all-four-vertex-digraph compression, SCC, role-equivalence, and UI geometry checks. |
| `tests::directed_screen_conductance_blocks_boundary_worsening_merge` | **PASS**, 1 passed. |
| `tests::directed_screen_compression_keeps_protected_quotient_bridges_separate` | **PASS**, 1 passed. |
| `tests::screen_quotient_fixture_exposes_betweenness_shift_on_unmerged_proxy` | **PASS**, 1 passed; confirms that compression can change quotient betweenness while retaining the source proxy anchor. |
| `tests::screen_reachability_audit_matches_oracle_for_protected_and_summarized_topologies` | **PASS**, 1 passed. |
| `tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links` (ignored scale test, explicitly selected) | **PASS**, 1 passed in 3.58s. |

The scale run processed 100,000 entities and 1,000,000 links into 46 visible overview nodes and 47 selected quotient edges. The forced 10,000-group fold showed 2 nodes / 1 edge and accounted for 99,980 folded plus 20 visible distinct pairs, and 49,999,996 folded plus 5,004 visible records. Portal-hop comparison changed 0/2,162 distances (maximum delta 0). The ordinary quotient still shortened 2,115/2,162 comparable paths, with maximum delta 9,685. The graph's visible quotient score reported `SCREEN Q≈+0.969 · ΔQ +0.969 · 10000/10000 · PAIR EST.`; this modularity value is not a path-fidelity or centrality score.

The measured maximum preparation frame was 6.165 ms; dense overview preparation was 0.286 ms and the warmed dense overview was 0.023 ms. These are headless egui fixture timings, not native desktop or real-corpus measurements.

**Acceptance:** **PASS** for large synthetic-fixture compression, protected bridge/cut and conductance checks, proxy-anchor retention, and exact portal-route hop summaries. **FAIL** for interpreting the ordinary quotient as a distance- or centrality-preserving graph: path shortening remains substantial. The current audit reports the distortion but does not feed it back into candidate merge selection. Next work: measure merge-level path/proxy impact and offer a fidelity-aware compression policy without losing the compact overview's scale.

## Large-quotient reachability audit repair — 2026-12-18

The opt-in one-way-band test initially failed because the 80,000,000 estimated-work cutoff rejected its 106-node screen quotient over 100,000 vertices and 1,000,000 arcs. The overview is built by the async topology worker when the hierarchy has more than 600 vertices, so the audit work ceiling was raised to 500,000,000 while retaining the preflight bound. The screen-node budget regression now uses 23,000 nodes to verify that very large quotients still return `WorkBudgetExceeded` before traversal.

- **Source baseline:** `39279751a8724ab5d115bf1c23b024b0015a8191`.
- **Changed paths:** `src/main.rs`; this evidence ledger.
- **`cargo fmt --all -- --check && git diff --check`** — **PASS**, exit 0.
- **`tests::directed_scc_screen_compression_condenses_one_way_100k_node_band`**, release, ignored scale test selected explicitly — **PASS**, exit 0, 2.17s total. It condensed the 100k-node/1m-arc band to 106 nodes (943.396×); the full audit compared all 11,130 ordered screen-node pairs with 0 reachability overstatements or understatements. It reported 5,460 shortened geodesic pairs and maximum hop delta 9,827. Audit time was 129.491 ms. Strict SCC mode kept all 100,000 singleton SCCs separate (759.293 ms).
- **Full `screen_` release test selection after the repair** — **PASS**, 44 passed, 0 failed, 1 ignored, 0.09s.

This repair lets the bounded audit cover a compressed large source graph at an observed 129.491 ms on the synthetic fixture. It does not make the ordinary quotient distance-preserving; the changed hop counts are now measured for this scale case. The higher ceiling can increase worker time for other inputs up to the explicit bound; oversize quotients still report that the audit was skipped.

## Screen centrality rank-retention audit — 2026-12-18

The topology overview now compares directed betweenness ranks on the screen quotient with the strongest source hierarchy-vertex descendant represented by each screen group. The canvas labels this explicitly as `group vs best source node`, with Spearman rho and top-four retention. This is a rank-retention diagnostic; it does not claim that a merged screen group has canonical single-vertex centrality. It complements the source-proxy list, which keeps entity-level scores and names.

Expensive rank audits run as part of the existing async overview worker when the source hierarchy exceeds 600 vertices or the estimated synchronous audit exceeds 8,000,000 work units. The audit has a 350,000,000 work-unit ceiling and reports `n/a` when it cannot safely compare. It uses directed distinct-arc graphs and the existing deterministic, up-to-64-source normalized Brandes estimate. Unknown direction data is reported unavailable instead of being guessed.

- **Source baseline:** `ae394c38c79f15a8f83c89acf3d56b20e6d4b7b2`.
- **Changed paths:** `src/main.rs`; this evidence ledger.
- **`cargo fmt --all -- --check && git diff --check`** — **PASS**, exit 0.
- **`CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline`** — **PASS**, exit 0; 18 existing dead-code warnings.
- **Focused debug rank fixture and overview-label tests** — **PASS**, 1 each; the rank fixture agrees with the existing oracle helper.
- **Full `screen_` release selection** — **PASS**, 44 passed, 0 failed, 1 ignored.
- **`tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links`**, explicitly selected release stress test — **PASS**, 1 passed in 4.41s. It rendered the rank diagnostic: `CENTRALITY RANK · group vs best source node ρ +0.135 · top-four 2/4 · 46 groups`. This reveals substantial broker-rank drift on the synthetic 100k-entity / 1m-link Clinton-scale fixture. The ordinary quotient separately shortened 2,115/2,162 comparable paths (maximum delta 9,685); the portal audit still matched 0/2,162 route distances.

The UI run's maximum measured preparation frame was 9.690 ms; warmed frame maximum was 1.112 ms. These are headless egui measurements, not native desktop or actual Clinton-corpus measurements.

**Acceptance:** **PASS** for surfacing centrality-rank distortion in the production overview and validating it at large synthetic scale. **FAIL** for preserving proxy ranks through screen compression: only 2 of the quotient's top four groups match the strongest-source-descendant top four, with Spearman rho +0.135. This signal is currently diagnostic; merge selection does not yet optimize for rank retention. Next work is a fidelity-aware merge policy that weighs proxy-rank and path changes against modularity, conductance, and scale.

## Large-scale readout layout and full-suite recheck — 2026-12-18

The first full release suite found that the expanded reachability audit made the combined Q/path readout too wide in a 270-node component-tile view. I split modularity and path fidelity into separate canvas rows and moved the edge-backbone, portal, route, centrality, and component-tile messages so none overwrite another. The same full run also caught stale compression-help wording; the help now states the portal-distance and centrality limits in the terms tested by the UI documentation check.

- **Source baseline:** `ae394c38c79f15a8f83c89acf3d56b20e6d4b7b2`.
- **Changed paths:** `src/main.rs`; this evidence ledger.
- **Regression checks:** `tests::large_topology_overview_summarizes_small_components_without_cross_ties` and `tests::topology_compression_help_explains_graph_invariants_and_summary_limits` — **PASS** in debug, 1 each.
- **Full optimized release suite:** `cargo test --release --locked --offline -- --test-threads=1` — **PASS**, 342 passed, 0 failed, 26 ignored, 31.77s. Ignored tests include opt-in real-Clinton and large-scale host/desktop cases; they were not counted as passes.
- **100k/1m production overview recheck:** explicitly selected `tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links` — **PASS**, 1 passed in 3.71s. It still rendered `ρ +0.135 · top-four 2/4 · 46 groups`; modularity, reachability, portal, and centrality readouts now occupy separate lines. Maximum measured preparation frame was 4.680 ms; dense-overview UI phase was 0.183 ms and warmed frame maximum was 0.990 ms.

These remain generated synthetic Clinton-scale fixtures and headless egui measurements. Native desktop interaction and actual Clinton corpus execution are still open acceptance items.

## Centrality-aware anchor experiment — 2026-12-18

- **Task/owner:** Large-scale graph-compression fidelity / Codex implementation session.
- **Source baseline:** `7dfb4491707036486f7ab20e81792cfc03eb80ff`, branch `codex/screen-centrality-rank-retention-20261217`.
- **Fixture:** Synthetic 100,000-entity / 1,000,000-link Clinton-scale topology; no Clinton email data was used.
- **Hypothesis:** Keeping important source brokers explicit might improve screen-quotient betweenness rank retention.

| Variant | Visible nodes | Spearman ρ | Top-four retained | Result |
| --- | ---: | ---: | ---: | --- |
| Existing compression | 46 | +0.135 | 2/4 | Baseline reproduced. |
| Protect the four strongest source-proxy groups globally | 46 | +0.135 | 2/4 | **FAIL.** No measured rank improvement or node-count change; it also prevented an expected lower-ranked proxy coarsening and failed a full-suite regression. This guard was removed. |
| Also protect the four highest sampled hierarchy-betweenness vertices | 50 | −0.251 | 0/4 | **FAIL.** Keeping the source-central vertices separate changed the surrounding quotient and made the measured rank fit worse. This policy was removed. |

The failed variants demonstrate that preserving broker vertices alone does not preserve betweenness: quotient paths and dependencies across the rest of the graph change too. The production merge policy is unchanged: directed modularity plus conductance and structural-cut constraints, with the existing per-cell proxy representative. The centrality diagnostic remains visible and is not described as a merge-fidelity guarantee.

- Focused global proxy-anchor selection test — **PASS**, 1 test; the full release suite later exposed the behavior regression described above.
- Release `tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links` with the direct betweenness-anchor experiment — **PASS**, 1 test; it reported 50 overview nodes, ρ −0.251, top-four 0/4, exact portal distances for 0/2,550 changed pairs, and 2,489/2,550 shortened ordinary-quotient paths (maximum delta 9,949).
- The existing proxy list retains source-graph entity scores and names; node summaries preserve proxy counts. Compression help explains that ordinary compression does not preserve shortest paths or centrality.
- The first full release suite with the global proxy-anchor guard — **FAIL**, 342 passed, 1 failed, 26 ignored; `tests::dense_screen_compression_keeps_top_proxy_and_discloses_coarsened_proxy` found that a lower-ranked proxy no longer coarsened as expected.
- After removing both experimental policies, the restored production code passed `cargo fmt --all -- --check && git diff --check` — **PASS**, exit 0.
- The restored production code passed the full `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` suite — **PASS**, exit 0; 342 passed, 0 failed, 26 ignored, 30.53s.
- The restored production code passed the explicitly selected release 100k/1m overview fixture — **PASS**, 1 test; 46 nodes, ρ +0.135, top-four 2/4, 2,115/2,162 ordinary quotient paths shortened (maximum delta 9,685), and portal distances unchanged for 0/2,162 pairs. These are synthetic and headless measurements.

**Acceptance:** **FAIL** for both added anchor policies; both were removed from production. **PASS** for reproducing the rank-drift signal, catching the compression regression, and documenting why anchor protection alone is insufficient. The actual Clinton mailbox, a fidelity-aware merge objective, native desktop acceptance, and full corpus validation remain open.

## Direct quotient versus portal geodesic recheck — 2026-12-18

- **Source:** `9aeadfc0e3c129da72385701c9e571c49ed76702`, clean and synced on `codex/screen-centrality-rank-retention-20261217`.
- **Command:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` — **PASS**, exit 0; 1 test, 3.28s.
- **Input:** synthetic 100k-entity / 1m-link fixture, 10k hierarchy communities; not the Clinton email corpus.
- **Observed together:** 46 screen nodes; source-descendant betweenness rank ρ +0.135, top-four 2/4; direct quotient shortened 2,115/2,162 comparable ordered node paths, maximum delta 9,685; portal transfer paths changed 0/2,162, maximum delta 0.
- **Interpretation:** exact portal distances preserve analyst route queries through folded groups, while the drawn direct-contact quotient still distorts graph geodesics. The portal graph is not an input to the merge objective and does not repair the compressed graph's centrality or path lengths.
- **Performance:** headless synthetic overview preparation 5.954ms maximum; warmed frame maximum 0.594ms. These are not native desktop or real-corpus timings.

**Acceptance:** **PASS** for reproducing the distinct direct-quotient and portal-geodesic behaviors at scale. **FAIL** for graph-view geodesic fidelity; future merge scoring needs to use path distortion itself, not assume exact route-query support makes the displayed quotient faithful.

## Edge-betweenness merge-priority experiment — 2026-12-18

- **Source baseline:** `9348cbf64cb0fac59bc21cd6a614e32611b48305`, branch `codex/screen-centrality-rank-retention-20261217`.
- **Hypothesis:** Contracting candidate edges with lower sampled directed edge betweenness first would avoid shortening many source geodesics.
- **Implementation tested:** Deterministic Brandes edge-betweenness estimates, capped at 80,000,000 estimated work units, used first as a merge-priority key and then as a tie-break after modularity. Existing positive-modularity, conductance, SCC, and cut checks remained in force.
- **Unit evidence:** Exact normalized scores passed for a three-vertex directed chain (1/3 per edge) and a directed diamond (1/8 per edge); both candidate-order tests passed.
- **Scale command:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` — **PASS** for both ordering variants, 1 test each.

Both variants produced the same scale result: 46 visible nodes; centrality ρ +0.135 and top-four 2/4; 5,928/6,006 comparable ordinary-quotient paths shortened, maximum delta 9,837; portal distances changed 0/6,006. The forced 10,000-group fold retained 48 nodes and 48 edges (99,520 folded pairs), compared with the baseline fold's 2 nodes and 1 edge (99,980 folded pairs). The quotient modularity label rose to approximately +0.976, but that did not improve rank retention or path distortion. Because the compressed partitions differ, the two hop-pair denominators are not directly interchangeable.

**Acceptance:** **FAIL** for this geodesic priority: it did not improve centrality, it still shortened nearly all comparable paths, and the forced fold was substantially less compact. The experimental edge score and merge-order changes were removed. The baseline production merge policy and its full-suite pass remain unchanged. This leaves a concrete gap: improving fidelity requires a merge objective that estimates the resulting partition’s path distortion, not merely the betweenness of the source edge being contracted.

## Cumulative geodesic-risk budget experiment — 2026-12-18

- **Source baseline:** `e88e7341be21c9a38add1a3e533136b08e90fa22`, branch `codex/screen-centrality-rank-retention-20261217`.
- **Hypothesis:** Treating candidate edge-betweenness as a cumulative budget could stop high-distortion contractions after lower-risk merges have spent 10% of total sampled shortest-path mass.
- **Checks:** Directed chain and diamond edge-betweenness unit tests passed; merge ordering placed lower estimated risk first. The work estimate was capped at 80,000,000 units.
- **Scale command:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` — **FAIL**, exit 101.
- **Observed before failure:** The 100k/1m synthetic fixture produced 525 visible groups, centrality ρ +0.574 and top-four 0/4, but only 2 displayed page edges. The follow-up 10k-cycle fold did not meet its required 10× node reduction (`compressed.nodes.len() < 1,000`), so the run stopped before reporting path distortion.

**Acceptance:** **FAIL**. Better Spearman correlation alone did not compensate for 0/4 top-broker retention, a sparse displayed edge page, and insufficient condensation. The cumulative-budget code and its temporary pagination-test adjustment were removed; production remains at the baseline policy. No path-fidelity improvement was demonstrated.

## Group-centrality measurement sanity check — 2026-12-18

- **Task/owner:** Check whether the screen-group centrality diagnostic should aggregate source hierarchy scores / orchestrator.
- **Source baseline:** `2979967c6a4b9740103bc7d98092e4638076e777`, branch `codex/screen-centrality-rank-retention-20261217`.
- **Input:** Synthetic 100,000 entities / 1,000,000 directed links / 10,000 injected communities; this is a scale fixture, not the Clinton email corpus.
- **Hypothesis:** The existing `group vs best source node` comparison may understate group-level rank alignment. Compare the quotient's directed Brandes rank against (a) maximum descendant score, (b) sum of descendant scores, and (c) mean descendant score, holding the fixture, quotient, and score estimator fixed.
- **Method:** Temporary diagnostic-only instrumentation collected source descendant sum/count and computed dense Spearman rank plus top-four overlap for the three aggregations. It did not change merge selection, rendered labels, or production behavior. The instrumentation was removed after measurement.

| Source hierarchy score represented by each group | Spearman ρ vs quotient rank | Top-four overlap |
| --- | ---: | ---: |
| Maximum descendant (current diagnostic) | +0.135 | 2/4 |
| Sum of descendants | +0.151 | 2/4 |
| Mean of descendants | +0.117 | 1/4 |

- **Scale command:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` — **PASS**, exit 0; 1 passed in 3.29s. The existing test also reported 46 visible groups, 2,115/2,162 shorter direct-quotient paths (maximum hop delta 9,685), and unchanged portal distances for 0/2,162 pairs.
- **Focused checks before the scale run:** `screen_quotient_centrality_rank_audit_compares_best_descendants` and `topology_compression_help_explains_graph_invariants_and_summary_limits` — **PASS**, exit 0 each.
- **Production source:** unchanged from baseline after removing temporary instrumentation. No full suite was rerun because no product code remains changed.

**Acceptance:** **PASS** for the measurement comparison; **FAIL** for treating any of the three rank correlations as evidence of centrality preservation. Sum provides only a small Spearman change and no top-four gain; mean is worse. The UI's existing `best source node` wording stays the least ambiguous of the tested summaries, and all values remain diagnostics, not fidelity guarantees.

**Graph-theory integration gap and next design:** Current contraction already uses directed modularity, conductance, SCC/bridge and structural-cut constraints, and preserves a per-cell proxy representative. However, the measured source path/centrality distortion is downstream-only: it does not constrain the resulting partition. Prior direct-anchor, edge-betweenness ordering, and cumulative geodesic-budget trials did not meet combined scale, rank, and compression acceptance. A further implementation should evaluate candidate *partitions* against deterministic source-pair geodesics and proxy-rank retention under an explicit overview-node budget, reject merges that exceed configured distortion bounds, and mark the view `overview only` when fidelity bounds prevent adequate reduction. Acceptance should require path distortion and top-broker retention together with a useful node/edge budget on synthetic and real corpus fixtures; modularity/Q alone must not stand in for these measures.

## Large-overview topology layout experiment — 2026-12-18

- **Task / owner:** Improve large graph readability while continuing graph compression QA / orchestrator.
- **Source baseline:** `08b7535169c3c82af0eeda61d0606da8ece22ace`, branch `codex/screen-centrality-rank-retention-20261217`.
- **Observed issue:** The retained native capture [NATIVE-ISOLATE-SUMMARY-20261216.png](NATIVE-ISOLATE-SUMMARY-20261216.png) shows 821 screen nodes and 196 aggregate ties in a tight, crossing-heavy arrangement. This is a prior-source screenshot; no post-change native capture has been made in this session.
- **Change:** After existing graph-aware screen contraction, complete large quotients with 128–2,000 nodes now receive a deterministic 40-iteration weighted force layout. Input edge weight is the distinct entity-pair count; weak-component identity guides separation. If the quotient has 2–16 weak components, the resulting component bounds are packed into a deterministic tile grid. This changes only derived screen positions; it does not alter saved chart coordinates, the quotient partition, edges, or centrality/path values. Views above 2,000 nodes, incomplete detail pages without a complete reachability backbone, empty graphs, and invalid canvases bypass the pass.
- **Focused 821-node fixture:** 821 nodes / 819 links / two 410-ish node chain components. The layout is repeatable, keeps centers inside the viewport, and places component centroids **444.001 px apart** from coincident starting centers. This validates deterministic component separation, not analyst readability or edge-crossing reduction on the original fixture.

| Check | Result |
| --- | --- |
| `cargo fmt --all` and `git diff --check` | **PASS**, exit 0. |
| Focused 821-node topology layout test, debug and release | **PASS**, 1 each; deterministic positions and 444.001 px component-centroid separation. |
| Incomplete edge-page bypass test | **PASS**, 1 debug test; nodes stay in their original positions when the supplied page is not complete topology. |
| 2,001-node work-budget bypass test | **PASS**, 1 debug and included in full release suite. |
| Full locked offline release suite: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` | **PASS**, 345 passed / 0 failed / 26 ignored, 31.05 s. |
| 100k-entity / 1m-link release quotient paint stress: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 1 passed in 4.31 s; 46 screen nodes / 47 backbone edges; maximum preparation frame 5.278 ms and warmed frame 1.029 ms. This fixture does not activate the 128-node layout threshold, so it is a pipeline regression check rather than a performance measurement of the new pass. |

**Acceptance:** **PASS** for deterministic derived layout, disconnected-component separation, incomplete-page safety, and a hard 2,000-node bound. **NOT PROVEN** for fixing the native 821-node matrix appearance: the actual screenshot fixture was not replayed, edge-crossing/readability was not measured, native display access is unavailable in this session, and no Clinton corpus case file is present. The new layout is a presentation improvement, not path-faithful compression. Next: replay the 10k case in a native desktop, compare node/edge crossings and analyst navigation, then repeat with the retained Clinton case.

Raw release logs: [821-node topology layout](SCREEN-TOPOLOGY-LAYOUT-821-20261218.log), [100k/1m render regression](SCREEN-TOPOLOGY-LAYOUT-100K-20261218.log).

## Route overlay paint order

Codex tested the production chart at baseline `1695945` with a stronger assertion in `src/main.rs`. The previous check accepted any gold circle even when a later node fill could obscure the trace. The painter now collects samples into one buffer and draws them after the node fills. Connecting lines remain below the nodes.

- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::clicking_rendered_parent_node_starts_scoped_topology_drilldown -- --exact` failed before the fix with exit 101 and “node fills must precede portal dots”. After the fix it passed with exit 0. This 3,200-entity pointer fixture checks that both boundary dots follow the final node fill.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline portal_` passed all six checks with exit 0, including the separate 10,000-vertex interior geometry fixture.
- `cargo fmt --all -- --check` and `git diff --check` exited 0.

The interaction test covers a single tie. Native readability of a folded route remains unverified.

## Route validity after zoom

Codex reproduced stale route selection on baseline `31a885f` by changing the hierarchy level while retaining identical community lists. The regression in `src/main.rs` failed before the fix with exit 101 under `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::portal_route_selection_resolves_and_retains_displayed_group_path -- --exact`.

The chart now suppresses the saved path and hop count on a different level, during a missing portal summary, or if a route group becomes a count tile. Returning to the original compatible view restores the selection.

`CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline -- portal_ clicking_rendered_parent_node_starts_scoped_topology_drilldown` exited 0 with seven passes, including the 10,000-vertex transfer fixture and headless drilldown. `cargo fmt --all -- --check` and `git diff --check` exited 0. The zoom regression changes the view model directly. Native zoom remains unverified.

## Cycle replay with refreshed graph metrics

Codex found that the stress fixture at `9da3e25` replaced the interactions but retained the initial graph's neighbors, broker ranks, modularity and cross-group volume. The test now rebuilds these fields. This supersedes the earlier 2,804/2,862 cycle measurement. The change affects test data only.

| Synthetic view | Result |
| --- | --- |
| Initial 100k entities and 1m links | FAIL for broker retention, 50 groups, ρ −0.492 and 0/4 |
| 10k cycle forced into one cell | PASS for portal distances across 90 ordered pairs in 10 nodes |
| Same cycle with spread positions | 55 nodes, PASS for portal distances across 2,970 pairs. FAIL for ordinary screen distances with 2,911 shortened by up to 9,925 hops |
| Selected route from group 0 to 1 | PASS for the rendered 9,675-hop label and route marks. The frame emitted 251 dots |

`CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` exited 0 in 53.81 seconds of debug test execution. [Log](WARM-CYCLE-ROUTE-20261219.log) SHA-256 `fc5e52d357c848833f10d24ee6196f5d1e083ab2fed6907dabfddb623a7b264b`. Selection used the application model and inspected headless shapes. Native legibility and Clinton corpus behavior remain unverified.

## Source broker labels

Codex added labels to the topology chart in src/main.rs from baseline 8f9a69e. The chart tries eight placements per anchor and skips a label if it cannot clear the header, node markers and prior labels. Hover still gives the sampled hierarchy rank.

`CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` exited 0 in 52.15 seconds. The synthetic million-link initial frame contained Source #1 through Source #4 exactly once each (PASS). Recomputed screen rank retention remains 0/4 (FAIL). [Debug log](SOURCE-BROKER-LABELS-100K.log) SHA-256 `7682707eec889cbcb079f5115e0327c198f50e3ddc6275b62993a4a6704afcd4`.

`CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline -- topology_compression_help topology_legend_text clinton_scale_dense_quotient` exited 0 with three passes. Formatting and diff checks exited 0. Headless text presence does not verify native readability or real mailbox behavior.

## Broker label and route clearance

Codex updated src/main.rs from ae5d6d5. The painter reserves hidden-hop text bounds and checks broker connectors against nearby node radii. The initial rectangle-based check failed the million-link test with exit 101 because Source #4 appeared zero times. The revision checks node distance to the painted segment and tries twelve placements. The original four-label assertion remains.

- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline -- broker_label_moves portal_route topology_legend_text` passed six tests, exit 0. The new headless test forces a badge into the preferred location and verifies the label moves left.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` passed in 52.73 s, exit 0. The initial frame showed four ranks and the later cycle frame showed a 9,675-hop route. [Debug log](BROKER-ROUTE-CLEARANCE-100K.log) SHA-256 `f9e86aff46ca9afc06f2aaa88505ccb404a8fe5b71bfac2a853c722ab183671d`.
- `cargo fmt --all -- --check` and `git diff --check` exited 0.

The two scale frames are distinct. This run does not establish native readability, real corpus performance or preservation of compressed broker order.
