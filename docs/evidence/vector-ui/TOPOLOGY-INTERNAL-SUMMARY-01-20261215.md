# Quotient topology internal summaries

- **Task / owner:** Make compressed-node counts account for all source ties / Codex
- **Branch:** `codex/ui-00-chart-nested-conditions`
- **Baseline:** `9f8fe337cbe957f3a52ec01e07089e4f07b6839f`
- **Scope:** Separate source ties internal to selected hierarchy vertices from cross-vertex ties hidden by viewport compression; verify pair and record conservation.
- **Changed paths:** `src/main.rs`, `README.md`, this report.

## Finding

Community detection and viewport condensation operate on quotient graphs with directed modularity, distinct-arc weights, conductance, core numbers, articulation points, and proxy betweenness. The hover summary, however, counted only cross-vertex interactions that became internal during screen compression. It omitted ties that were already internal to a detected community or selected hierarchy vertex. That made a compressed node's internal activity summary incomplete.

## Change

For each hierarchy level, analysis now records directed and undirected source-record totals internal to each quotient vertex. The node hover separately shows:

- ties folded together by screen compression, with distinct unordered endpoint pairs and directed/undirected source records;
- ties already internal to represented hierarchy vertices, with distinct unordered endpoint pairs and directed/undirected source records.

The distinct-pair total comes from the hierarchy's unique-neighbor volume, while record totals retain duplicate source rows. This keeps structural topology separate from message/activity volume.

The scale regression now reconciles source pairs and records across hierarchy-internal ties, screen-folded ties, and visible quotient edges. The 100k/1m hub fixture is a generated synthetic graph, not the Clinton corpus.

## Verification

| Check | Result |
|---|---|
| `cargo fmt --all` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` | **PASS**, exit 0; four existing dead-code warnings |
| Focused quotient graph test | **PASS**, 1 passed, 0 failed |
| Full locked/offline debug test suite | **PASS**, 284 passed, 0 failed, 22 ignored; 89.93 s |
| Optimized release hub stress, 100k entities / 1m records | **PASS**, exit 0; 100,000 pairs = 99,900 hierarchy-internal + 0 screen-folded + 100 visible-edge pairs; 1,000,000 records = 999,900 hierarchy-internal + 0 screen-folded + 100 visible-edge records |

The release stress reported 100 detected communities, 100 quotient nodes, and 100 quotient edges. Cold graph frame: 8.834 ms; warm frame: 3.448 ms. Peak RSS after analysis: 800,288 KiB. The test command was:

```text
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline --bin arch-notebook hub_skew_and_parallel_records_preserve_structural_topology_at_scale -- --ignored --nocapture
```

Other commands:

```text
cargo fmt --all
git diff --check
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline --bin arch-notebook dense_quotient_graph_coarsens_nodes_and_aggregates_intercommunity_edges -- --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline --bin arch-notebook
```

## Acceptance and remaining work

- Hover summaries distinguish ties internal before screen compression from ties folded by screen compression: **PASS**.
- Unique endpoint pairs and all valid non-self source records are conserved at 100k/1m scale: **PASS**.
- This evidence demonstrates faithful graph summaries for the synthetic hub stress; it does not establish Clinton-corpus behavior, native GPU rendering, interactive legibility, or all real-data topology patterns: **OPEN**.

This closes the internal-tie accounting gap only. Large-scale UI/UX acceptance and fresh Clinton-corpus validation remain active work.
