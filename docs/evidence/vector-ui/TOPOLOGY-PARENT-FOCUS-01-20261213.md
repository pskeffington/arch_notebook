# Topology parent focus evidence — 2026-12-13

## Scope

Fix the large-chart interaction where clicking a compressed quotient node advanced the hierarchy globally and expanded all base communities. A clicked node now scopes the next hierarchy level to the base communities represented by that node. Its descendant vertex list and internal/boundary interaction index are built on a background worker, then cached for rendering. The focused graph counts ties that cross the selected parent boundary and shows an explicit `Show full graph` control.

This connects visual compression to graph semantics: community hierarchy supplies the quotient vertices; quotient edges aggregate source interactions and distinct endpoint pairs; screen coarsening only merges adjacent quotient vertices in the same cell; bridge edges and proxy/articulation-bearing communities remain separately visible. Parent focus then follows the selected vertex's descendants while accounting for cut ties leaving that subgraph.

## Acceptance

- Focused hierarchy excludes vertices outside the selected parent descendant set: PASS (headless regression asserts unrelated communities map to no visible node).
- Internal ties in the focused subgraph remain represented: PASS (headless regression).
- Parent boundary ties and source-record volume are counted: PASS (headless regression: 2 boundary interactions, 7 records).
- Large fixture parent scope excludes unrelated base communities and accounts exactly for selected parent entities: PASS (production hierarchy test on 100k entities / 1m records).
- Rendered quotient node click enters parent focus, starts the background index, and displays the focused detail state: PASS (headless egui press/release regression).
- Large fixture native parent click no longer expands every base community: BLOCKED (native pointer input was unavailable in this desktop session).
- Native GPU/compositor timing and real Clinton corpus: NOT RUN / unavailable in this workspace.

## Verification

- `cargo fmt --all`: PASS.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --workspace --locked`: PASS; pre-existing dead-code warnings remain.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked dense_ -- --nocapture`: PASS (32 passed, 0 failed, 3 ignored; quotient, bridge, screen-coarsening and dense-chart regressions).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked clicking_rendered_parent_node_starts_scoped_topology_drilldown -- --nocapture`: PASS (headless pointer press/release on a painted parent node; background index publishes and parent-detail label renders).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked topology_parent_focus_index_is_prepared_on_worker_and_reused_for_rendering -- --nocapture`: PASS (cached index preserves local ties and boundary totals).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked dense_quotient_graph_coarsens_nodes_and_aggregates_intercommunity_edges -- --nocapture`: PASS (1 passed).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --nocapture`: PASS (1 passed; 83.48 s total, 51.483 s worker, 50,000 base communities → 8 parents, 100,000 source entities accounted for, peak RSS 1,112,956 → 1,541,988 KiB; focused child LOD excludes all outside communities).
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked`: PASS (237 passed, 0 failed, 20 ignored; 78.90 s).
- `git diff --check`: PASS.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-focus-build cargo build --release --locked`: PASS (optimized application build; binary SHA-256 `93dfe154d902262e1d1f555343aab5c58061be0c9545e99213f74a064fe0da0d`).
- Native process start: PASS (the release process remained live). Native visual review and pointer interaction: BLOCKED; screenshot capture aborted and `xwininfo` could not open the display. GPU/compositor timing was not measured.

## Source

Initial parent-focus baseline: `893e388a964514dfbbff090ef650b2aa099f546b`. Follow-up zoom-bound and singleton-drilldown refinement was based on `6a161389dbfce2ce599f94c878f15c7874992cc3`.
