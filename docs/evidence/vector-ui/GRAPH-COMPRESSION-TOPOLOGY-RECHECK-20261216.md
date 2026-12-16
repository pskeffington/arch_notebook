# Graph compression topology recheck

**Result: PASS for the current synthetic dense-cut and deep-chain checks.** These tests complement the dense quotient and hub-skew results in [topology layout evidence](TOPOLOGY-LAYOUT-FIT-01-20261215.md). They do not replace native UI/GPU review or Clinton-corpus validation.

## Source

- Branch: `codex/ui-00-chart-nested-conditions`
- Source commit: `4a64a25737de3ce5d9c47f51fa6649e6bf37ba5c`
- Worktree was clean before the runs.

## Dense modules with non-bridge cut ties

Command:

```text
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline --bin arch-notebook tests::large_dense_quotient_compression_preserves_non_bridge_multi_edge_cuts -- --exact --nocapture
```

**PASS**, exit 0; 1 passed in 0.02 s. The fixture contains 250 dense four-node modules with two cross-module ties at each boundary. Neither edge is individually a bridge, but each pair forms a cut set. Compression retained the cut boundaries, conserved all 1,000 quotient vertices, exposed cut ties on the first bounded edge page, and preserved them across pagination. This checks multi-edge connectivity where bridge-only marking is insufficient.

## Long directed path and topology panel

Command:

```text
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline --bin arch-notebook tests::deep_topology_analysis_runs_off_the_chart_update_path -- --exact --nocapture
```

**PASS**, exit 0; 1 passed in 1.28 s. The 100,000-entity chain produced 100,000 hop layers and retained all groups while rendering a bounded sample of 40. The first topology panel frame was 0.782 ms; settled maximum frame was 0.656 ms. The first probe was 0.450 ms before opening the panel. This verifies the deep path remains reachable and the panel stays responsive; it is not evidence that all 100,000 rows are simultaneously visible.

## Scope and next validation

Together with the current-source 100k/1m dense quotient test and 100k/1m hub-skew test, these cases exercise dense connectivity, multi-edge cuts, repeated-record skew, high-degree brokers, and extreme path depth. All are generated fixtures. The next real-data check remains the original Clinton email corpus, followed by native inspection of dense overview → topology quotient → parent drilldown, including edge direction, cut ties, and proxy visibility.

## 100k-entity / 1m-link hierarchy and parent drilldown

On source commit `5444fa382102ecdc9fe5207ab60854c2d8f9364d`, the optimized production hierarchy worker and focused parent flow passed:

```text
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline --bin arch-notebook tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed in 19.84 s. The hierarchy had 50,000 base groups → 8 parent groups and 19 quotient edges. All 100,000 entities and proxy candidates were accounted for. Focusing one parent exposed 4,938 base communities / 9,876 entities and 36,394 boundary ties covering 43,460 distinct pairs and records. The coarsest layout occupied 72% of normalized canvas span. Cold/warm quotient frames were 9.580/2.759 ms. Peak process RSS after the worker was 1,422,976 KiB; after analysis RSS was 1,164,852 KiB.

This run verifies large hierarchy construction and parent navigation on generated data. The exact Clinton email corpus, native-window legibility, and GPU/compositor frame timing remain unverified.

## 100k-entity / 1m-link proximity contact map

On source commit `d84ce00e1feb6c3ab1b63e714fec4a475ffb6a31`, the separate production proximity pipeline and bounded map passed with the 16.667 ms release frame gate enabled:

```text
ARCH_NOTEBOOK_TOPOLOGY_100K_1M_FRAME_BUDGET=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline --bin arch-notebook tests::million_link_topology_analysis_runs_in_worker_and_renders_bounded_map -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed in 7.01 s. The worker reached all 100,000 entities, built 88,959 contact groups, 866,169 interactions, and 100,000 proxy candidates. The UI disclosed a bounded sample of 48 groups and 48 interactions. Maximum topology poll was 3.378 ms and maximum complete frame was 7.771 ms; the gate passed. These are generated-data headless CPU results and do not measure native GPU/compositor presentation.
