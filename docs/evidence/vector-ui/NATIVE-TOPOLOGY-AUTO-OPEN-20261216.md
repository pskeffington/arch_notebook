# Native topology auto-open and compression QA — 2026-12-16

**Task / owner:** Topology startup, large-graph rendering, and native visual QA / Codex
**Source commit:** `30a9d13b7bfaf6668c27cc6f6be63aac26eba508`
**Scope:** Verify direct topology startup, parent drill-down visibility, production quotient stress, and inspect the native graph view.

## Result

**PASS headless / BLOCKED native visual attribution.** The screenshot [NATIVE-TOPOLOGY-AUTO-OPEN-20261216.png](NATIVE-TOPOLOGY-AUTO-OPEN-20261216.png) shows a loaded case and completed community detection. Its topology label reports `level 4/4 · 5000 topology groups → 0 on-screen nodes · 0 external aggregate edges`, while the toolbar says `PARENT DETAIL · 2 base communities`. Two Arch Notebook windows were open during the capture and the active screenshot cannot be tied to a clean startup or a specific focused interaction. It proves that this displayed parent-detail state is empty; it does not prove that `--open-topology` caused the state or establish GPU compute usage.

The requested startup path is `arch-notebook --open-case <case.json> --open-topology`. It queues the same community-analysis worker as the normal topology action after a successful asynchronous case load. The option is cleared on load error, cancellation, or worker disconnection. A headless UI regression on 1,105 entities confirms that this path renders the Graph LOD summary with a nonzero on-screen node count. A second regression now checks that clicking a parent node leaves a visible node in the focused canvas.

## Compression contract reviewed

Compression has two graph-aware stages:

1. Community detection creates a directed quotient hierarchy. Edge weights count distinct entity pairs / directed arcs separately from repeated source records. At each hierarchy level, edge summaries support bridges, articulation structure, two-edge cuts, core numbers, weak ties, and proxy rankings.
2. Screen-space contraction considers quotient vertices that occupy the same pixel cell. It only contracts graph-connected vertices, and checks live directed modularity gain, conductance, SCC policy, and structural guards. The node summary retains represented communities, entity and relationship counts, internal ties, core ranges, articulation/proxy summaries, and SCC count.

This is a readability-driven quotient, not a generally lossless graph sparsifier. The bounded overview's forest / tie-reduction modes have different reachability guarantees; paths, arbitrary cuts, shortest paths, and centrality are not all invariant under screen contraction. Analysts need a visible fidelity label and drill-down for exact detail.

## Scale and acceptance

- **PASS:** `tests::open_topology_launch_starts_analysis_after_successful_case_load` on a 1,105-entity synthetic case starts community analysis and confirms a nonzero on-screen node count.
- **PASS:** `tests::clicking_rendered_parent_node_starts_scoped_topology_drilldown` confirms focused parent drill-down paints at least one clickable topology node.
- **PASS:** full current-source suite: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` — 307 passed, 0 failed, 26 ignored. `cargo fmt --all -- --check` and `git diff --check` passed. `cargo check --locked --offline` passed with 15 existing dead-code warnings.
- **PASS structural / FAIL debug frame target:** opt-in `tests::community_hierarchy_worker_handles_100k_entities_and_1m_links` completed with 100k entities / 1m links, 50,000 base groups → 8 parents / 19 quotient edges, all 100k entities represented, and parent drill-down showing 4,938 communities / 9,876 entities. Debug cold quotient frame was 38.909 ms and warm was 12.362 ms, over the 16.7 ms target. Keep the earlier optimized release timings separate.
- **BLOCKED:** native visual root cause is not isolated because the screenshot cannot be tied to a clean launch or a specific parent-focus interaction. Do not claim native focused-view readability from this capture.
- **BLOCKED:** the named Clinton corpus is not present in this environment; this evidence is from a generated fixture.

**Commands:**

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::open_topology_launch_starts_analysis_after_successful_case_load -- --exact --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::clicking_rendered_parent_node_starts_scoped_topology_drilldown -- --exact --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1
```

**Next action:** reproduce the empty focused canvas in a single identified native window, then repeat native topology review on the Clinton corpus when mounted.
