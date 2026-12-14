# Topology compression rationale in node details

- **Task / owner:** Large-scale graph Q/A and topology UX / Codex implementation session
- **Baseline:** `cd8e447caadfe507d0ace5101e1ff5dfff0697fd` on `codex/ui-00-chart-nested-conditions`
- **Changed scope:** Rust topology-node hover summary and focused regression; README evidence ledger.

Compressed topology nodes now report how many quotient vertices they represent, separately from the number of detected base communities represented at the chosen hierarchy level. For a screen-compressed node, the hover states the compression criteria: the vertices are connected in the quotient graph, the directed modularity merge gain is positive, and conductance does not worsen. A single quotient vertex is identified as such. This makes the existing graph-theoretic compression rule visible to analysts instead of leaving it implicit in the renderer.

## Verification

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_quotient_graph_coarsens_nodes_and_aggregates_intercommunity_edges -- --nocapture --test-threads=1` | **PASS**, exit 0; 1 passed, 0 failed |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline dense_quotient_graph_coarsens_nodes_and_aggregates_intercommunity_edges -- --nocapture --test-threads=1` | **PASS**, exit 0; 1 passed, 0 failed |
| Initial `--exact` filter without the `tests::` module prefix | **Not a verification**; 0 tests matched. Corrected by rerunning with Cargo's substring filter. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, exit 0; 1 passed, 0 failed. 100k entities / 1m links / 10k configured communities; 57 visible nodes, 240 edges; 8.004 ms max preparation frame, 2.725 ms max warmed frame. |

The focused regression confirms the compressed node displays the quotient-vertex count and rule alongside existing conductance and record summaries. The production quotient paint stress stayed under the 16.7 ms frame target in this optimized headless run. Native visual legibility and Clinton-corpus validation remain open.
