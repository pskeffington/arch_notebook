# Directed DAG overview reduction — 2026-12-16

**Task / owner:** Reduce dense directed acyclic topology views while preserving displayed-node reachability / Codex
**Baseline:** `d209a21ac132b0356963e23cec2c83427632306a`
**Scope:** Replace the cyclic graph's undirected forest fallback for bounded DAG views with a directed transitive reduction; keep the cyclic fallback and full tie detail view.

## Change

Dense overview construction now computes and caches an edge selection with the quotient, instead of repeating graph reduction during every UI frame. If the displayed directed graph is acyclic and within bounded workspace limits (at most 16,384 nodes and 250,000 arcs), it computes a topological order and bitset reachability, retaining only edges necessary to preserve all directed paths between the displayed nodes. Certified two-edge-cut ties are then added back. Undirected ties count in both directions and therefore select the cyclic fallback. Cyclic or oversized views keep the existing undirected maximum spanning forest plus certified cut ties. The UI names the active reduction. The full all-ties detail view is unchanged.

This preserves reachability **between the displayed nodes** for the edge reduction only. Screen compression can still merge distinct SCCs into one node and overstate reachability inside that group. The cyclic fallback also does not preserve directed reachability.

## Verification

| Command / check | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_dag_overview_uses_reachability_preserving_transitive_reduction -- --exact` | **PASS**, complete 5-node DAG reduces from 10 arcs to a 4-edge chain; all-pairs reachability matches; undirected input selects cyclic fallback |
| Dense graph test set: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_ -- --test-threads=1` | **PASS**, 47 passed, 0 failed, 3 ignored |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` | **PASS**, 297 passed, 0 failed, 25 ignored; 35.97 s |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_dag_transitive_reduction_scales_and_preserves_chain_reachability -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 10,000-node forward skip-chain, 19,997 input arcs → 9,999 retained chain arcs; exact reduction 25.251 ms |

## Limits / next action

The DAG stress case isolates the edge reducer and does not exercise imported-corpus clustering or native rendering. The 10k-SCC production overview still deliberately groups SCCs and warns about possible reachability overstatement. Native UI/GPU acceptance and fresh Clinton corpus QA remain open. Next compare the DAG mode with a large imported case and visually inspect labels, proxy anchors, and cut ties in a native session.

**Changed paths:** `src/main.rs`, `README.md`, this report
**Status:** **PASS** for bounded directed DAG edge reduction, cached frame selection, the exhaustive small reachability regression, the 10k-node scale check, and the full optimized test suite. **OPEN** for real-corpus and native rendering acceptance.
