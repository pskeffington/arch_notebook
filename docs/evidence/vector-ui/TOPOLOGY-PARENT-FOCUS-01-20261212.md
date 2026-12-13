# Topology parent focus evidence — 2026-12-12

## Scope

Fix the large-chart interaction where clicking a compressed quotient node advanced the hierarchy globally and expanded all base communities. A clicked node now scopes the next hierarchy level to the base communities represented by that node. The focused graph counts ties that cross the selected parent boundary and shows an explicit `Show full graph` control.

This connects visual compression to graph semantics: community hierarchy supplies the quotient vertices; quotient edges aggregate source interactions and distinct endpoint pairs; screen coarsening only merges adjacent quotient vertices in the same cell; bridge edges and proxy/articulation-bearing communities remain separately visible. Parent focus then follows the selected vertex's descendants while accounting for cut ties leaving that subgraph.

## Acceptance

- Focused hierarchy excludes vertices outside the selected parent descendant set: PASS (headless regression asserts unrelated communities map to no visible node).
- Internal ties in the focused subgraph remain represented: PASS (headless regression).
- Parent boundary ties and source-record volume are counted: PASS (headless regression: 2 boundary interactions, 7 records).
- Large fixture parent click no longer expands every base community: BLOCKED (release UI rerun not completed in this change).
- Native GPU/compositor timing and real Clinton corpus: NOT RUN / unavailable in this workspace.

## Verification

- `cargo fmt --all`: PASS.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --workspace --locked`: PASS; pre-existing dead-code warnings remain.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked dense_quotient_graph_coarsens_nodes_and_aggregates_intercommunity_edges -- --nocapture`: PASS (1 passed).
- `git diff --check`: PASS.
- Optimized profile and native interaction: BLOCKED; the release test session ended without returning its result. No optimized pass is claimed.

## Source

Baseline commit: `893e388a964514dfbbff090ef650b2aa099f546b`.
