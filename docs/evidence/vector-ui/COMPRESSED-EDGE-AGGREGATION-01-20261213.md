# Compressed edge aggregation and graph-topology QA

**Task / owner:** Continue large-scale topology compression QA / Codex orchestrator
**Branch:** `codex/ui-00-chart-nested-conditions`
**Baseline:** `c61408c4e3c35929ba6b9cea0130303480d049d2`
**Source SHA-256 (`src/main.rs`):** `3a4b92d0f4370c6a3488fbe56240f45577c9db58d0aa7cab43a520ba7b809e0f`

## Changes

- The worker builds quotient interaction summaries at each hierarchy level. A summary retains endpoint-pair multiplicity, relationship-record volume, directed orientation, undirected volume, and the number of source interactions represented. Ties whose endpoints coarsen into one parent become internal self-loop totals.
- The graph view aggregates summaries across visible screen-compressed nodes. If the complete visible aggregate map fits the 240-edge budget, the view renders all its external ties and internal totals, independent of the selected detail page.
- If the complete map exceeds 240 distinct rendered edges, the renderer discards the partial aggregate and draws the ranked detail-page slice. The UI names this fallback. Complete distinct-neighbor degree and precomputed bridge, articulation, proxy, and core signals remain available on the nodes.
- Tests cover parent-edge orientation and count conservation, bounded dense fallback, cross-page internal-count conservation, and sparse/dense UI status disclosure.

## Graph-theory interpretation

The modularity partition and its weighted quotient levels are the semantic coarsening. Quotient adjacency is based on distinct underlying entity pairs; record count is retained as a separate evidence-volume measure. At the viewport level, vertices coarsen only when they occupy the same screen cell and are connected by a real quotient tie. Bridges, articulation vertices, proxy-bearing groups, and one maximum-core representative per occupied cell are kept distinct. Parent-focus analysis recomputes quotient cuts and core measures in the induced graph.

These measures make compression topology-aware, but the screen quotient is not guaranteed to preserve every cut, path, or centrality value. The 240-edge fallback is a partial edge rendering; analysts must use the complete degree/cut indicators and exact Analysis/Connections records for structural inspection. The community partition is exploratory and does not establish real-world affiliation.

## Verification

Commands and evidence on this source:

| Command / fixture | Result |
|---|---|
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | **PASS** — 252 passed, 0 failed, 21 ignored; 81.71 s |
| Release `dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --nocapture` | **PASS** — 100k entities / 1m links / 10k communities; 56 visible nodes, 240 displayed edges; max prepare 14.441 ms, overview prepare 3.844 ms, max warmed frame 5.278 ms, warmed overview 1.920 ms; 1.72 s |
| Release `community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --nocapture` | **PASS** — 100k / 1m; 2 levels `[50,000,8]`; 8 quotient nodes / 19 edges; 4,938 focused communities / 9,876 entities; 36,394 boundary ties; cold/warm quotient frame 15.502 / 5.615 ms; analysis 9.200 s; peak RSS 1,702,012 KiB |
| Parent edge orientation/conservation, dense compression, complete distinct degree, dense aggregate fallback, sparse/dense headless UI regressions | **PASS** — focused regressions passed |
| `rustfmt --edition 2024 src/main.rs`; `git diff --check` | **PASS** before final documentation edits |
| `cargo fmt --all -- --check && CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline && CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --locked --offline && CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline && git diff --check` | **PASS**, exit 0; release build completed in 2m35s. Build output contains six dead-code warnings. |

An earlier release hierarchy run measured a 21.008 ms cold frame; the latest run passed at 15.502 ms. Timing remains close to the 16.7 ms budget under cold-load variance. The topology worker's peak RSS was approximately 1.70 GB, a material memory cost for large inputs. There are six Rust dead-code warnings in the build output for existing helper paths/types.

Independent review of the edge summary, 240-edge cap, fallback, and UI status assertions: **PASS**, no correctness blocker reported. Review did not execute tests.

## Status and open checks

- Compression and aggregation regression evidence: **PASS**.
- Final format/check/debug build/release build/diff check: **PASS** (exit 0).
- Native GPU rendering and retained Clinton corpus visualization: **BLOCKED / not verified** in this workspace.
- This is branch QA evidence, not release approval.

**Changed paths:** `src/main.rs`, `README.md`, `RELEASING.md`, this evidence note.
**Next action:** Continue GPU and Clinton-corpus acceptance when those inputs/runtimes are available.
