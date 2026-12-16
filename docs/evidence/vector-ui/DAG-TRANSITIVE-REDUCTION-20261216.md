# Directed DAG overview reduction — 2026-12-16

**Task / owner:** Reduce dense directed acyclic topology views while preserving displayed-node reachability / Codex
**Baseline:** `d209a21ac132b0356963e23cec2c83427632306a`
**Scope:** Replace the cyclic graph's undirected forest fallback for bounded DAG views with a directed transitive reduction; keep the cyclic fallback and full tie detail view.

## Change

Dense overview construction now computes and caches an edge selection with the quotient, instead of repeating graph reduction during every UI frame. If the displayed directed graph is acyclic and within bounded workspace limits (at most 16,384 nodes and 250,000 arcs), it computes a topological order and bitset reachability, retaining only edges necessary to preserve all directed paths between the displayed nodes. Certified two-edge-cut ties are then added back using a linear membership bitmap, avoiding a quadratic duplicate scan. Undirected ties count in both directions and therefore select the cyclic fallback. Cyclic or oversized views keep the existing undirected maximum spanning forest plus certified cut ties. The UI names the active reduction. The full all-ties detail view is unchanged.

This preserves reachability **between the displayed nodes** for the edge reduction only. Screen compression can still merge distinct SCCs into one node and overstate reachability inside that group. The cyclic fallback also does not preserve directed reachability.

## Verification

| Command / check | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_dag_overview_uses_reachability_preserving_transitive_reduction -- --exact --nocapture` | **PASS**, complete 5-node DAG reduces from 10 arcs to a 4-edge chain; all-pairs reachability matches; the production selector routes reciprocal and mixed-undirected graphs to the cyclic fallback |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dag_transitive_reduction_matches_all_five_vertex_reachability_oracles -- --exact --nocapture` | **PASS**, all 1,023 nonempty DAGs over five vertices retain exact all-pairs reachability after reduction; 0.01 s |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dag_reduction_respects_workspace_bound_and_falls_back_for_large_views -- --exact --nocapture` | **PASS**, 16,385-node / 25,000-edge DAG declined the 16,384-node bitset workspace and selected the 16,384-edge connected forest fallback; 250,001-arc DAG declined the 250,000-arc bound; 0.12 s |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_quotient_canvas_switches_between_backbone_and_all_ties -- --exact --nocapture --test-threads=1` | **PASS**, headless production chart frame screen-compressed 10 communities to 8 nodes (two merged pairs), selected the 7-edge DAG reduction from 28 quotient ties, matched all-pairs reachability before/after reduction, painted all seven weighted edges, and switched to all 28 ties on request |
| Dense graph test set: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_ -- --test-threads=1` | **PASS**, 47 passed, 0 failed, 3 ignored |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` | **PASS**, 299 passed, 0 failed, 25 ignored; 33.87 s |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_dag_transitive_reduction_scales_and_preserves_chain_reachability -- --ignored --exact --nocapture --test-threads=1` | **PASS**, in one run: 10,000-node forward skip-chain, 19,997 input arcs → 9,999 retained in 16.229 ms; 400-node four-layer DAG, 60,000 input arcs → 30,000 adjacent-layer arcs in 18.390 ms, with all-pairs reachability preserved; 708-node DAG with 125,316 certified cut ties retained all 125,316 in 5.185 ms without duplicate output. |

**Timing variance:** Two earlier full-suite attempts each had one unrelated UI timing test fail (GraphML cancellation and Connections staged loading). Both passed when rerun individually; the Connections first-frame measurement was 18.289 ms in the aggregate run and 14.003 ms alone. A subsequent full release suite passed 299/0/25. Treat these strict single-frame thresholds as host-load-sensitive.

## Limits / next action

The DAG stress cases isolate the edge reducer and do not exercise imported-corpus clustering or native rendering. The 10k-SCC production overview still deliberately groups SCCs and warns about possible reachability overstatement. Native UI/GPU acceptance and fresh Clinton corpus QA remain open. Next compare the DAG mode with a large imported case and visually inspect labels, proxy anchors, and cut ties in a native session.

**Changed paths:** `src/main.rs`, `README.md`, this report
**Status:** **PASS** for bounded directed DAG edge reduction, cached frame selection, linear certified-cut membership, exhaustive five-node DAG reachability checks, safe workspace-bound fallback, 10k-node chain, 400-node layered, and 708-node certified-cut scale checks, screen-compressed production headless UI integration, and the subsequent full optimized test suite. **OPEN** for real-corpus and native rendering acceptance.
