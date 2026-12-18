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
| `tests::directed_screen_conductance_blocks_boundary_worsening_merge` | **PASS**, 1 passed. |
| `tests::directed_screen_compression_keeps_protected_quotient_bridges_separate` | **PASS**, 1 passed. |
| `tests::screen_quotient_fixture_exposes_betweenness_shift_on_unmerged_proxy` | **PASS**, 1 passed; confirms that compression can change quotient betweenness while retaining the source proxy anchor. |
| `tests::screen_reachability_audit_matches_oracle_for_protected_and_summarized_topologies` | **PASS**, 1 passed. |
| `tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links` (ignored scale test, explicitly selected) | **PASS**, 1 passed in 3.58s. |

The scale run processed 100,000 entities and 1,000,000 links into 46 visible overview nodes and 47 selected quotient edges. The forced 10,000-group fold showed 2 nodes / 1 edge and accounted for 99,980 folded plus 20 visible distinct pairs, and 49,999,996 folded plus 5,004 visible records. Portal-hop comparison changed 0/2,162 distances (maximum delta 0). The ordinary quotient still shortened 2,115/2,162 comparable paths, with maximum delta 9,685. The graph's visible quotient score reported `SCREEN Q≈+0.969 · ΔQ +0.969 · 10000/10000 · PAIR EST.`; this modularity value is not a path-fidelity or centrality score.

The measured maximum preparation frame was 6.165 ms; dense overview preparation was 0.286 ms and the warmed dense overview was 0.023 ms. These are headless egui fixture timings, not native desktop or real-corpus measurements.

**Acceptance:** **PASS** for large synthetic-fixture compression, protected bridge/cut and conductance checks, proxy-anchor retention, and exact portal-route hop summaries. **FAIL** for interpreting the ordinary quotient as a distance- or centrality-preserving graph: path shortening remains substantial. The current audit reports the distortion but does not feed it back into candidate merge selection. Next work: measure merge-level path/proxy impact and offer a fidelity-aware compression policy without losing the compact overview's scale.
