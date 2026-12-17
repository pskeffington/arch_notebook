# Native topology auto-open and compression QA — 2026-12-16

**Task / owner:** Native topology smoke test and graph-compression review / Codex  
**Source commit:** `2c29be7d77e802037e54a25e0a13e624ba414ab2` plus uncommitted startup-option patch  
**Scope:** Open a 10k-entity / 100k-relationship synthetic case directly into community topology and inspect the native graph view.

## Result

**FAIL — topology view is not ready for analyst acceptance.** The screenshot [NATIVE-TOPOLOGY-AUTO-OPEN-20261216.png](NATIVE-TOPOLOGY-AUTO-OPEN-20261216.png) shows a loaded case and completed community detection. The topology label reports `level 4/4 · 5000 topology groups → 0 on-screen nodes · 0 external aggregate edges`, while the toolbar also says `PARENT DETAIL · 2 base communities`. This is inconsistent: the canvas is empty, so the graph's graph-theoretic compression cannot be visually assessed. The image is a native desktop capture; it does not establish GPU compute usage.

The requested startup path is `arch-notebook --open-case <case.json> --open-topology`. It queues the same community-analysis worker as the normal topology action after a successful asynchronous case load. The option is cleared on load error, cancellation, or worker disconnection.

## Compression contract reviewed

Compression has two graph-aware stages:

1. Community detection creates a directed quotient hierarchy. Edge weights count distinct entity pairs / directed arcs separately from repeated source records. At each hierarchy level, edge summaries support bridges, articulation structure, two-edge cuts, core numbers, weak ties, and proxy rankings.
2. Screen-space contraction considers quotient vertices that occupy the same pixel cell. It only contracts graph-connected vertices, and checks live directed modularity gain, conductance, SCC policy, and structural guards. The node summary retains represented communities, entity and relationship counts, internal ties, core ranges, articulation/proxy summaries, and SCC count.

This is a readability-driven quotient, not a generally lossless graph sparsifier. The bounded overview's forest / tie-reduction modes have different reachability guarantees; paths, arbitrary cuts, shortest paths, and centrality are not all invariant under screen contraction. Analysts need a visible fidelity label and drill-down for exact detail.

## Acceptance

- **PASS:** the app reaches the topology screen after case load and community detection completes.
- **FAIL:** the native canvas reports zero visible nodes and zero edges, alongside a two-community parent-focus state.
- **BLOCKED:** root cause is not isolated between stale focus state, viewport/position filtering, and overview generation. Do not claim native compression readability from this capture.
- **BLOCKED:** the named Clinton corpus is not present in this environment; this evidence is from a generated fixture.

**Next action:** reproduce the empty-canvas state with a deterministic native or headless UI assertion, identify why parent focus remains active after a new case analysis, and require a non-empty topology view (or an explicit empty-graph explanation) before visual acceptance. Then repeat on the Clinton corpus when mounted.
