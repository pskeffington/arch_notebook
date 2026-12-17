# Density-aware strict topology layout

- **Task / owner:** Large-scale graph Q/A and UX stress / Codex implementation session
- **Source baseline:** `40bf5203a1dade86f9d2cacc2b1fcf71ae89074c` on `codex/ui-00-chart-nested-conditions`; implementation is currently an uncommitted worktree candidate.
- **Scope:** Strict topology views retain every quotient vertex when SCC preservation prevents graph merges. Marker size and topology-ring offsets scale with visible node density; one scaled radius is used for collision placement, drawing, and hit testing. Graph partitions, edge aggregation, reachability data, and structural merge guards are unchanged.
- **Data:** Deterministic synthetic graph fixtures only. The Clinton corpus is not present in the mounted worktree and was not tested.

## Strict 10,000-SCC / 100,000-arc case

Command:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::production_quotient_overview_condenses_one_way_sccs_and_discloses_mixed_groups -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed. The strict view represented all 10,000 SCC vertices, scaled node markers to 0.607–0.831 of their prior radius, and measured 3.075 px minimum marker clearance. The bounded overview still condensed to four screen nodes while retaining 100,000 entities and 100,000 arcs; folded/visible accounting reconciled to 100,000 pairs and records. Strict graph reachability backbone contained 9,999 edges. Reported screen modularity remained bounded `Q +0.507 / ΔQ +0.507`, strict `Q -0.000 / ΔQ +0.000`, and zoomed `Q -0.000 / ΔQ +0.000` for 2,180 of 10,000 visible vertices. Canvas diagnostic: 871 frames, 44.373 ms first complete frame, 15.447 ms maximum warmed frame, and 7.872 ms maximum warmed zoomed frame in the headless debug run. These debug timings are diagnostic, not release-budget results.

## 100,000-entity / 1,000,000-record hub-skew case

Command:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::hub_skew_and_parallel_records_preserve_structural_topology_at_scale -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed in 59.15 s. The graph contained 100,000 distinct pairs and 900,000 repeated records. The quotient retained 100 communities, 100 proxies, 100 articulation entities, and all 100,000 entities. The node layout measured 4.022 px minimum marker clearance. The screen score was `Q +0.989 / ΔQ +0.000` for `100/100` nodes. Debug cold/warm frame diagnostics were 46.761/37.537 ms; analysis plus render test elapsed 15.364 s; peak RSS after analysis was 811,512 KiB. Debug timing is diagnostic only.

## Graph-theoretic compression regressions

Command:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline screen_compression -- --test-threads=1
```

**PASS**, exit 0; 18 passed, 0 failed, 1 opt-in scale test ignored. Coverage includes positive directed-modularity gain, SCC merge priority, aggregate cross-arcs after contraction, conductance constraints, bridges and articulation protections, negative modularity separation, directional core summaries, disconnected components, and aggregate count conservation.

## Full debug suite

Command:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline -- --test-threads=1
```

**PASS**, exit 0; 322 passed, 0 failed, 26 ignored in 290.25 s. Ignored checks include opt-in large scale benchmarks and the real Clinton-corpus UI case, whose locally retained input is unavailable. Several Clinton-scale synthetic fixtures did run and pass as part of the suite.

## Result and open acceptance

The previous strict geometry assertion failed with two nodes at the same center. After density-aware sizing, strict and hub-skew stress checks passed without changing graph-level contraction policy. The strict canvas warmed-frame diagnostic was 15.447 ms in this debug build, but the first complete frame exceeded 16.7 ms and optimized runtime performance remains unverified. The clearance assertion covers marker circles, not outer topology-ring spacing. Native desktop interaction and rendered appearance, graph compression on the Clinton corpus, and release-mode performance remain open. This evidence does not establish those acceptance gates.
