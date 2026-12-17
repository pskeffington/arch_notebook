# Compression LOD chain in the analyst view — 2026-12-17

**Task / owner:** Make graph reduction stages visible in the topology chart / Codex  
**Baseline:** `0974f3ba2e5b7a28cc0c28234c500062e143dd6c` on `codex/ui-00-chart-nested-conditions`  
**Scope:** Chart LOD readout and headless UI verification; no graph algorithm changes.

## Change

The chart's `GRAPH LOD` line now reports four counts: case entities, detected base groups, groups at the selected hierarchy level, and currently visible screen nodes. This separates hierarchy aggregation from screen-space compression. The line stays compact enough to fit the 920 × 738 production chart frame; the existing tie line continues to distinguish external, screen-folded, and hierarchy-internal ties.

The reductions represented by those counts have different graph semantics:

- Directed modularity partitions distinct ordered arcs into base communities and recursively aggregates weighted quotient arcs.
- Viewport compression folds nearby quotient vertices under the directed-modularity, conductance, and structural-cut rules documented in topology-node details.
- Exact directed role-equivalent nodes may be summarized by matching weighted in/out profiles.

This readout describes counts, not a claim that the compressed graph preserves all properties of the source. Screen compression does not preserve shortest paths or centrality. SCC preservation and the reachability backbone remain separately disclosed controls.

## Verification

All commands ran in `/tmp/arch-notebook-remote-candidate`; build artifacts used `/tmp/arch-notebook-target`.

| Command | Result |
|---|---|
| `cargo fmt --all` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::large_topology_overview_summarizes_small_components_without_cross_ties -- --exact --nocapture` | **PASS**, 1 passed; 920 × 738 LOD line and tile labels fit. The direct viewport geometry contains 270 summary marks; the full app frame reports 128 visible marks because its chart area is smaller than the test viewport. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_chart_paints_community_quotient_edges_instead_of_sampled_routes -- --exact --nocapture` | **PASS**, 1 passed; hierarchy zoom transitions remain visible |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::clicking_rendered_parent_node_starts_scoped_topology_drilldown -- --exact --nocapture` | **PASS**, 1 passed |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | **PASS**, 318 passed, 0 failed, 26 ignored, 102.16 s |

## Acceptance and remaining work

- **PASS:** the analyst can read source, partition, selected hierarchy, and on-screen node counts in one LOD line.
- **PASS:** production headless rendering fits this line at 920 × 738; parent zoom and graph accounting regressions pass.
- **PARTIAL:** verification uses synthetic fixtures and headless rendering. Native desktop readability and the real Clinton mailbox corpus are still unverified; Clinton-specific retained-corpus tests remain ignored because the corpus is unavailable.
- **OPEN:** add a drilldown/audit panel for topology guarantees and compression method counts if native analyst review finds the concise LOD line insufficient. Keep exact tie and record access in the existing detail path.

**Next action:** inspect this label in the native application when a display is available, then repeat large-import topology review with the actual Clinton case file.
