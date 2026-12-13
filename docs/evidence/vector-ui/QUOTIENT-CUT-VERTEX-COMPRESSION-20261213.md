# Quotient cut-vertex compression QA — 2026-12-13

## Handoff

- **Task / owner:** large-scale topology UI QA and repair; implementation session.
- **Baseline commit:** `50d55289212a4f7ce0bbedca1f7de86f828f8f5a` (`Explain topology-aware graph compression`); topology implementation was delivered in `a24bcb8`.
- **Scope:** quotient-level articulation detection, screen-compression protection, chart cue, and synthetic large graph verification.
- **Changed paths:** `src/main.rs`, this evidence note, and `README.md`.
- **Risk:** articulation points use the simple undirected distinct-endpoint quotient at each hierarchy level. This is a structural navigation cue; it does not imply causal influence or direction-specific reachability.

## Change

Previously, screen coarsening protected quotient bridge edges and communities containing entity-level articulation points. It did not protect an articulation vertex of the quotient graph itself. Thus two dense subgraphs joined through one quotient community could be visually merged even though removing that community separates the higher-level network.

The analysis worker now computes quotient articulation vertices with an iterative Tarjan traversal for every hierarchy level. The screen coarsener keeps those vertices explicit, and the chart draws a mint ring and reports the quotient-articulation count separately from entity-level articulation points. This complements the existing graph-aware behavior: modularity hierarchy, distinct-pair edge weights, bridge preservation, proxy preservation, and a maximum-core anchor per screen cell.

## Acceptance

- Two triangles sharing one vertex produce no bridge edges and exactly one quotient articulation vertex: **PASS**.
- In that bow-tie graph, both non-cut triangle peer pairs may screen-coarsen, while the shared quotient articulation remains an independent node and is counted separately from entity-level articulation: **PASS** (`dense_screen_compression_preserves_quotient_articulation_vertices`).
- DFS root handling, cycles, and disconnected components: **PASS** (`quotient_articulation_detection_handles_roots_and_disconnected_components`).
- Exhaustive comparison against a vertex-removal component-count oracle for all **33,868** simple undirected graphs with 0–6 vertices: **PASS** (`quotient_articulation_matches_vertex_removal_oracle_for_all_graphs_through_six_vertices`, 0.63 s).
- Dense graph UI suite: **PASS** (35 passed, 0 failed, 3 ignored).
- Full offline suite: **PASS** (246 passed, 0 failed, 21 ignored; 79.23 s).
- 100k entity / 1m link / 10k-community quotient render stress: **PASS**; 56 visible nodes, 240 paged edges, 13.616 ms maximum prepare frame, 3.732 ms maximum warmed frame.
- Production hierarchy worker on 100k entities / 1m links, with explicit checks that every hierarchy level has bounded valid articulation indices and that every coarsest quotient articulation survives rendering: **PASS**. Two levels contained 50,000 base communities and 8 parent communities; total run 8.779 s, cold/warm quotient frame 10.897/3.343 ms, peak RSS 1,583,492 KiB. This particular fixture had zero quotient articulation vertices at its coarsest level; the bow-tie fixture covers the positive case.
- `cargo fmt --all -- --check` and `git diff --check`: **PASS** after final formatting.
- Native GPU/compositor behavior and the retained Clinton corpus: **NOT RUN / unavailable**.

## Reproduction

```sh
cargo fmt --all -- --check
git diff --check
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked dense_screen_compression_preserves_quotient_articulation_vertices -- --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline quotient_articulation_matches_vertex_removal_oracle_for_all_graphs_through_six_vertices -- --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --nocapture
```

The 10k-community render stress passed with the new detector in place. The production hierarchy stress was rerun after its assertions were tightened to check every hierarchy level and the preserved coarsest-level articulation count.
