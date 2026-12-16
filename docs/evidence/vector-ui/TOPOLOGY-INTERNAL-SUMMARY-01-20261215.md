# Quotient topology internal summaries

- **Task / owner:** Make compressed-node counts account for all source ties / Codex
- **Branch:** `codex/ui-00-chart-nested-conditions`
- **Baseline:** `a442157892b0c11982eddded7786ec40800fff08`
- **Scope:** Separate source ties internal to selected hierarchy vertices from cross-vertex ties hidden by viewport compression; verify pair and record conservation.
- **Changed paths:** `src/main.rs`, `README.md`, this report.

## Finding

Community detection and viewport condensation operate on quotient graphs with directed modularity, distinct-arc weights, conductance, core numbers, articulation points, and proxy betweenness. The hover summary, however, counted only cross-vertex interactions that became internal during screen compression. It omitted ties that were already internal to a detected community or selected hierarchy vertex. That made a compressed node's internal activity summary incomplete.

## Change

For each hierarchy level, analysis now records directed and undirected source-record totals internal to each quotient vertex. The node hover separately shows:

- ties folded together by screen compression, with distinct unordered endpoint pairs and directed/undirected source records;
- ties already internal to represented hierarchy vertices, with distinct unordered endpoint pairs and directed/undirected source records.

The distinct-pair total comes from the hierarchy's unique-neighbor volume, while record totals retain duplicate source rows. This keeps structural topology separate from message/activity volume.

The 100k/1m hub regression reconciles pairs and records across hierarchy-internal ties and visible quotient edges. A second test uses the existing 100k-entity render fixture with 10k manually assigned quotient groups, then replaces the visual coordinates temporarily so a directed 10k-cycle lands in one screen cell. That test forces real screen merges and reconciles the weighted quotient pairs and records across screen-folded ties and visible edges. Its 50,005,000 aggregate record weights are a synthetic quotient stress; they do not represent the fixture's 1m source links. Neither test uses the Clinton corpus.

## Verification

| Check | Result |
|---|---|
| `cargo fmt --all` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` | **PASS**, exit 0; four existing dead-code warnings |
| Focused quotient graph test | **PASS**, 1 passed, 0 failed |
| Full locked/offline debug test suite | **PASS**, 284 passed, 0 failed, 22 ignored; 87.91 s |
| Optimized release hub stress, 100k entities / 1m records | **PASS**, exit 0; 100,000 pairs = 99,900 hierarchy-internal + 0 screen-folded + 100 visible-edge pairs; 1,000,000 records = 999,900 hierarchy-internal + 0 screen-folded + 100 visible-edge records |
| 10k-vertex quotient-cycle compression regression, debug and optimized release | **PASS**, both runs; 10,000 vertices contract to 3 nodes / 3 visible edges; 100,000 endpoint pairs = 99,970 screen-folded + 30 visible; 50,005,000 weighted records = 49,989,999 screen-folded + 15,001 visible |

The release hub stress reported 100 detected communities, 100 quotient nodes, and 100 quotient edges. Cold graph frame: 8.834 ms; warm frame: 3.448 ms. Peak RSS after analysis: 800,288 KiB. The test command was:

```text
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline --bin arch-notebook hub_skew_and_parallel_records_preserve_structural_topology_at_scale -- --ignored --nocapture
```

The 10k-vertex quotient-cycle regression ran with:

```text
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline --bin arch-notebook dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline --bin arch-notebook dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --nocapture
```

Both runs reduced the deliberately co-located 10k quotient cycle to 3 nodes / 3 edges and reconciled pair and weighted-record totals exactly. The release run measured 8.411 ms maximum preparation frame and 1.408 ms maximum warmed frame (16.7 ms gate: **PASS**). The ordinary renderer layout in the same test remained 113 nodes / 240 edges.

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
- Unique endpoint pairs and records are conserved for hierarchy-internal hub topology and for 10k-node screen-fold contractions: **PASS** on synthetic fixtures.
- This evidence demonstrates faithful graph summaries for the synthetic hub stress; it does not establish Clinton-corpus behavior, native GPU rendering, interactive legibility, or all real-data topology patterns: **OPEN**.

This closes the internal-tie accounting gap only. Large-scale UI/UX acceptance and fresh Clinton-corpus validation remain active work.
