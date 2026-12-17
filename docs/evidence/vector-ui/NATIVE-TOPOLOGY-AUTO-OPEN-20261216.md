# Native topology auto-open and compression QA — 2026-12-16

**Task / owner:** Topology startup, large-graph rendering, and native visual QA / Codex
**Source commit:** `0617a9f8e72da1acd28e5796b2cfd2267d3833ff` plus uncommitted informative-LOD change
**Scope:** Verify direct topology startup, LOD selection, parent drill-down visibility, production quotient stress, and inspect the native graph view.

## Result

**Clean direct-open PASS / initial native readability FAIL.** The original screenshot [NATIVE-TOPOLOGY-AUTO-OPEN-20261216.png](NATIVE-TOPOLOGY-AUTO-OPEN-20261216.png) reports `level 4/4 · 5000 topology groups → 0 on-screen nodes · 0 external aggregate edges`, while the toolbar says `PARENT DETAIL · 2 base communities`. Two windows were open during that capture, so it was not attributable to a clean startup. A subsequent isolated clean launch of the release binary confirmed that direct-open starts the topology view with 900 nodes but no external edges at the coarsest level. This showed that unconditional coarsest-LOD selection hid all contact edges.

The change under review selects the coarsest hierarchy level whose directed quotient has at least one external distinct-pair interaction. If no level has external ties, it retains the coarsest view. The initial native capture [NATIVE-INFORMATIVE-LOD-20261216.png](NATIVE-INFORMATIVE-LOD-20261216.png) opened at `level 3/4 · 1300 topology groups → 1300 on-screen nodes · 196 external aggregate edges`.

The current screen summary groups same-cell isolated quotient vertices explicitly. The clean native capture [NATIVE-ISOLATE-SUMMARY-20261216.png](NATIVE-ISOLATE-SUMMARY-20261216.png) shows the same level and 196 external edges with 821 screen nodes. A group of isolates creates no synthetic edge; hover reports how many quotient vertices and weakly connected components it represents. Connected vertices still pass through the directed modularity, conductance, SCC, bridge, articulation, weak-tie, and two-edge-cut rules. This reduces the count, but 821 nodes and crossing edges remain too visually dense for analyst acceptance. The local screenshots validate native rendering; they do not establish GPU compute usage.

The requested startup path is `arch-notebook --open-case <case.json> --open-topology`. It queues the same community-analysis worker as the normal topology action after a successful asynchronous case load. The option is cleared on load error, cancellation, or worker disconnection. A headless UI regression on 1,105 entities confirms that this path renders the Graph LOD summary with a nonzero on-screen node count. A second regression now checks that clicking a parent node leaves a visible node in the focused canvas.

## Compression contract reviewed

Compression has two graph-aware stages:

1. Community detection creates a directed quotient hierarchy. Edge weights count distinct entity pairs / directed arcs separately from repeated source records. At each hierarchy level, edge summaries support bridges, articulation structure, two-edge cuts, core numbers, weak ties, and proxy rankings.
2. Screen-space contraction considers quotient vertices that occupy the same pixel cell. It only contracts graph-connected vertices, and checks live directed modularity gain, conductance, SCC policy, and structural guards. The node summary retains represented communities, entity and relationship counts, internal ties, core ranges, articulation/proxy summaries, and SCC count.

This is a readability-driven quotient, not a generally lossless graph sparsifier. The bounded overview's forest / tie-reduction modes have different reachability guarantees; paths, arbitrary cuts, shortest paths, and centrality are not all invariant under screen contraction. Analysts need a visible fidelity label and drill-down for exact detail.

## Scale and acceptance

- **PASS:** `tests::open_topology_launch_starts_analysis_after_successful_case_load` on a 1,105-entity synthetic case starts community analysis and confirms a nonzero on-screen node count.
- **PASS:** `tests::initial_topology_zoom_chooses_coarsest_level_with_external_ties` skips an edge-free coarsest partition and falls back to the coarsest partition for a graph with no external ties at any level.
- **PASS:** `tests::clicking_rendered_parent_node_starts_scoped_topology_drilldown` confirms focused parent drill-down paints at least one clickable topology node.
- **PASS:** focused isolate-summary regression conserves represented quotient vertices and entities, reports weak components, and adds no ties; existing disconnected-component compression regression also passes.
- **PASS:** full current-source suite: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` — 309 passed, 0 failed, 26 ignored, 97.76 seconds. The first run caught a stale hover-text assertion; after aligning the assertion to the expanded summary, the focused regression and full rerun passed.
- **PASS:** `cargo fmt --all -- --check` and `git diff --check`.
- **PASS:** optimized build: `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-validation-target cargo build --release --locked --offline` — exit 0, 2m18s, 16 existing dead-code warnings. Binary SHA-256 `9badefd4ae5bd98502c6fb226a920f63e3c3b9a01603d47c2eb6a0235534c8b8`.
- **PASS:** release-profile `tests::large_topology_overview_summarizes_isolates_without_inventing_ties` and `tests::initial_topology_zoom_chooses_coarsest_level_with_external_ties`, each 1 passed, 0 failed.
- **PARTIAL / FAIL readability:** the clean native 10k screen displays 196 external quotient ties and 821 screen nodes after explicit isolate summaries. Large-case analyst readability is not accepted.
- **PASS structural / FAIL debug frame target:** opt-in `tests::community_hierarchy_worker_handles_100k_entities_and_1m_links` completed with 100k entities / 1m links, 50,000 base groups → 8 parents / 19 quotient edges, all 100k entities represented, and parent drill-down showing 4,938 communities / 9,876 entities. Debug cold quotient frame was 38.909 ms and warm was 12.362 ms, over the 16.7 ms target. Keep the earlier optimized release timings separate.
- **BLOCKED:** focused-view native behavior is not isolated to a specific parent interaction. The two native overview captures are attributable to clean launches and show the LOD and isolate-summary counts; they do not establish focused-view readability or GPU compute usage.
- **BLOCKED current-session rerun:** launching the optimized binary against the synthetic 10k case with `DISPLAY=:0` exited 1: `WinitEventLoop … XNotSupported(XOpenDisplayFailed)`. The committed screenshots are from the earlier clean native session and were not recaptured during this rerun.
- **BLOCKED:** the named Clinton case file is absent from its documented local path on this host; this evidence is from a generated fixture.

**Commands:**

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::large_topology_overview_summarizes_isolates_without_inventing_ties -- --exact --nocapture
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-validation-target cargo build --release --locked --offline
cargo fmt --all -- --check
git diff --check
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::open_topology_launch_starts_analysis_after_successful_case_load -- --exact --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::clicking_rendered_parent_node_starts_scoped_topology_drilldown -- --exact --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1
```

**Next action:** integrate a graph-structural LOD objective that can reduce sparse connected regions while protecting branch points, bridges, SCC boundaries, and proxy anchors; keep component summaries as explicit non-edge aggregates. Measure topology distortion and drill-down/count conservation, then review the result natively and against the Clinton corpus when mounted. The case file previously named in this task is absent from the current host path, so corpus checks remain blocked here.
