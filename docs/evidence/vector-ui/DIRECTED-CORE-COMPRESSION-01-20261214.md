# Direction-aware core anchors in quotient compression

- **Task / owner:** Large-scale topology graph integration / Codex implementation and verification
- **Branch:** `codex/ui-00-chart-nested-conditions`
- **Baseline:** `a057c48a84f5d5a0a16a3043e50cffb41c6a84fa`
- **Scope:** Directed in-core/out-core scores for hierarchy quotient nodes, screen-compression anchors, focused-subgraph recomputation, and analyst hover summaries.

## Behavior

The quotient already preserves directed arc volume for modularity and edge summaries. This change adds two complementary structural measures:

- **In-core:** repeatedly peel vertices with fewer than *k* distinct incoming neighbors in the remaining directed quotient.
- **Out-core:** repeatedly peel vertices with fewer than *k* distinct outgoing neighbors.

Undirected records contribute an arc in each direction. Repeated records on an existing ordered arc do not increase these structural scores. The implementation uses bucket peeling and runs in O(V + E) for each measure on a quotient level.

At screen compression, the highest in-core and highest out-core representative in each crowded 40 px cell stays explicit when the cell contains more than two quotient vertices. Smaller cells can still condense, and the compressed node hover reports the represented in-core/out-core ranges. When an analyst focuses a parent, scores are recomputed on that induced quotient rather than inherited from the full graph. Existing undirected k-core, bridge, and articulation signals remain in place for their weak-connectivity roles.

These are directed degree-core measures, not a joint (k-in, k-out) core lattice. They do not certify reachability preservation or make the visual quotient a cut-preserving sparsifier.

## Verification

| Check | Result |
|---|---|
| Directed core peeling oracle over all simple directed graphs through four vertices | **PASS**, exact in-core and out-core equality |
| Focused induced quotient regression | **PASS**, reciprocal triangle scores recompute from 2 to 1 after focusing two vertices |
| Screen compression bridge, core display, and aggregate-count regression | **PASS** |
| Dense topology legend/render regression | **PASS** |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | **PASS**, 280 passed, 0 failed, 22 ignored; 101.81 s |
| `cargo fmt --all -- --check && git diff --check` | **PASS**, exit 0 |

## 100k / 1m quotient render gate

Command (three sequential repetitions on the same source):

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1
```

All three runs **PASS** on a generated 100,000-entity / 1,000,000-link graph with 10,000 injected quotient communities. Each paints 113 visible nodes and 240 edges.

| Run | Maximum preparation frame | Maximum warmed frame | Overview phase |
|---|---:|---:|---:|
| 1 | 9.811 ms | 3.302 ms | 0.350 ms |
| 2 | 8.129 ms | 2.142 ms | 0.212 ms |
| 3 | 8.030 ms | 1.713 ms | 0.287 ms |

All measured frames are below the 16.7 ms headless CPU target. The fixture injects its 10,000-community partition to stress quotient painting; it does not show that the detector derives that partition from the million links. This does not establish native GPU/compositor timing, visual analyst legibility, or Clinton mailbox-corpus behavior.

## Production hierarchy and focused parent

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0. The production worker processed generated 100,000-entity / 1,000,000-link input and produced 50,000 base groups → 8 parent groups, with all entities retained and all 100,000 proxy counts represented. Parent focus selected 4,938 communities / 9,876 entities and preserved 36,394 boundary ties / 43,460 endpoint pairs. The observed cold/warm quotient frames were 7.118 / 2.309 ms; analysis, focus, and fixture workflow elapsed 12.677 s. This uses the actual production hierarchy builder; the source records themselves remain synthetic.

## Native window presence check

`wayland-info` connected to the desktop compositor and reported a 2560×1440, 143.967 Hz output. Launching the optimized binary with `--open-case fixtures/chart/correctness.case.json` kept the process running through a 15-second timeout (exit 124); `xwininfo -root -tree` showed an `Arch Notebook · Link Analysis` 1440×900 window. This establishes window creation only. The window was behind another application, screenshot capture did not yield the notebook view, xdotool input failed to connect, and `/dev/dri` is absent inside this sandbox. Native graph interaction, visual legibility, and hardware GPU rendering therefore remain **unverified**.

**Status:** Headless graph-theory integration and scale gate **PASS**. Native quotient review, real Clinton-corpus validation, and GPU timing remain **unverified**.
