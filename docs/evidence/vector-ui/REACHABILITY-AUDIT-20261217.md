# Screen compression reachability audit — 2026-12-17

**Task / owner:** graph-theoretic screen-compression fidelity / Codex implementation

**Branch / base commit:** `codex/ui-00-chart-nested-conditions` / `4bedbe2414b8d74b9e1cb42d7a7e822eae025fca`

**Scope:** compare the exact visible hierarchy quotient with its screen-node quotient for small and bounded views; disclose path overstatement caused by node contraction; keep large or incomplete views explicit about unavailable results.

**Source SHA-256:** `src/main.rs` `618f2ce70df10bbabae7d26db3239cdb7ab1620536a37f81df3242a64540d1c8`.

## Implementation

The topology overview now reports a bounded reachability audit beside screen modularity. For each ordered pair of distinct visible screen nodes, it compares existential source reachability (a path from any represented hierarchy vertex in the source node to any represented vertex in the target node) with reachability in the directed screen quotient. `+N` counts pairs reachable only after compression; `-N` counts source-reachable pairs absent from the compressed graph.

The audit uses unique directed arcs and treats undirected records as reciprocal arcs. Before scanning summaries or allocating adjacency, it estimates work as `G + S × (2 × G + S)`, where `G = V + 2E`, `V` is the full hierarchy vertex-slot count, `E` is the full source interaction-summary count, and `S` is the screen-node count. It returns **not computed** above 250,000 estimated operations; the estimate includes up to two directed arcs per summary, adjacency preparation, source and compressed reachability traversals, and screen-graph scratch work. It also declines incomplete edge pages and summaries whose direction cannot be established. This comparison checks reachability only; it does not assert shortest-path distances or centrality preservation.

## Acceptance results

| Check | Result |
|---|---|
| Exact DAG fixture, identity grouping | **PASS** — all 12 ordered node pairs agree. |
| Contraction counterexample | **PASS** — merging separate entry/exit vertices reports one invented ordered path (`+1`), no missing paths. |
| Missing direction and work-budget cases | **PASS** — returns explicit unavailable states. A 100k-vertex / 1m-summary preflight returns `WorkBudgetExceeded` in 0.003 ms in the retained focused run. |
| Production 10k-vertex folded cycle | **PASS** — the compressed overview computes its audit and asserts zero overstated and understated pairs. |
| Production overview and help integration | **PASS** — the graph overview exposes the audit and help describes its semantics and limits. |
| Full offline debug suite | **PASS** — 328 passed, 0 failed, 26 ignored; 270.09 s. |
| 100k-entity / 1m-link quotient stress, debug | **PASS** — 100k entities, 1m links, 10k communities; 46 overview nodes and 47 painted backbone edges; max warmed frame 11.504 ms. The two-node 10k-cycle fold conserved pair/record totals and passed its zero-disagreement audit. |
| Same 100k/1m stress, optimized release profile | **PASS** — max frame preparation 6.765 ms, cold dense-overview preparation 0.273 ms, max warmed frame 0.866 ms, warmed dense-overview preparation 0.021 ms; 3.60 s test runtime. |
| Native GPU/pointer review | **NOT VERIFIED** — this evidence is headless CPU only. |
| Real Clinton email corpus | **NOT RUN** — the required retained corpus is unavailable in this environment; synthetic Clinton-scale fixtures are not a substitute. |

## Reproduction

From the repository root, with the same Rust toolchain and an offline dependency cache:

```sh
cargo fmt --all
git diff --check
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline -- --test-threads=1
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1
```

The release test executable SHA-256 is `08444453be825acb1c26f6b0436d7ab7cf24c145f54e9ea55d586c3e02e947a0`.

Raw output: [full debug suite](REACHABILITY-AUDIT-FULL-DEBUG-20261217.log), [100k/1m debug stress](REACHABILITY-AUDIT-100K-1M-DEBUG-20261217.log), and [100k/1m release stress](REACHABILITY-AUDIT-100K-1M-RELEASE-20261217.log).
Focused audit output: [reachability audit unit tests](REACHABILITY-AUDIT-UNIT-20261217.log).

## Remaining work

This does not yet compare shortest-path distances or centrality. The small-fixture exact-oracle matrix still needs explicit cases for disconnected component tiles, articulation brokers, two-edge cuts, exact directed twins, and duplicate/reversed records. Clinton-corpus validation and native visual/input acceptance remain separate release gates.
