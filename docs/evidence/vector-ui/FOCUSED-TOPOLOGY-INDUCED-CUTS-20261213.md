# Parent-focused topology cut preservation — 2026-12-13

## Handoff

- **Task / owner:** large-scale topology UI QA and repair; implementation session.
- **Baseline commit:** `6d4f17bfd060ac37710e832ea6380d9f130fc062` (exhaustive quotient-articulation verification).
- **Scope:** topology metrics used by a selected parent detail view and the background focus-index worker.
- **Changed paths:** `src/main.rs`, this evidence note, and `README.md`.
- **Risk:** focused bridge, articulation, and k-core metrics use the induced simple undirected quotient. They describe structure inside the selected parent; direction and record multiplicity remain separate evidence.

## Change

Parent focus previously filtered visible vertices and interactions but kept bridge, articulation, and k-core classifications from the full graph. Removing outside communities can create new cuts inside the selected subgraph, so full-graph classifications could allow the screen coarsener to merge away a locally critical community or fail to mark a locally critical tie.

The background focus worker now builds the induced quotient adjacency at every hierarchy level and recomputes bridges, articulation vertices, and core numbers there. Focused rendering uses those scoped metrics for node protection, mint articulation rings, core anchors, and amber bridge edges. Full-graph metrics still serve the unscoped overview.

## Acceptance

- A focused path selected from a four-cycle creates two induced bridges and a center articulation vertex, despite no corresponding cuts in the full cycle: **PASS**.
- The selected path's core numbers are recomputed (`[1, 1, 1, 0]`, with the outside vertex excluded), and the focused graph renders three nodes and two amber edges: **PASS** (`focused_parent_recomputes_cut_metrics_on_its_induced_graph`).
- The same focus fixture verifies scoped bridge/core results at both child and parent hierarchy levels; the selected coarser quotient pair remains two nodes joined by its induced bridge: **PASS**.
- A 50,000-vertex cycle focused to a 25,000-vertex path yields exactly 24,999 induced bridges and 24,998 articulation vertices; outside core values are zero: **PASS** (84 ms in the debug test run, `focused_topology_worker_recomputes_cuts_for_a_25k_vertex_induced_path`).
- Existing parent-focus worker and dense chart regressions: **PASS** (focused worker 1 passed; dense suite 35 passed, 0 failed, 3 ignored).
- Production hierarchy and real parent drilldown on 100k entities / 1m links: **PASS**. The hierarchy has 50,000 base communities and 8 parent communities; focus selects 4,938 base communities / 9,876 entities. Total worker/index/render path 9.237 s; cold/warm quotient frames 14.211/5.122 ms; peak RSS 1,542,004 KiB.
- Full offline suite: **PASS** (248 passed, 0 failed, 21 ignored; 79.87 s).
- `cargo fmt --all -- --check` and `git diff --check`: **PASS** after formatting.
- Native GPU/compositor behavior and the retained Clinton corpus: **NOT RUN / unavailable**.

## Reproduction

```sh
cargo fmt --all -- --check
git diff --check
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline focused_parent_recomputes_cut_metrics_on_its_induced_graph -- --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline focused_topology_worker_recomputes_cuts_for_a_25k_vertex_induced_path -- --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline topology_parent_focus_index_is_prepared_on_worker_and_reused_for_rendering -- --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_ -- --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline
```
