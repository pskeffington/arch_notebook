# Quotient aggregation, cut preservation, and edge paging recheck — 2026-12-16

**Task / owner:** graph compression topology QA / Codex orchestrator  
**Branch / tested source:** `codex/ui-00-chart-nested-conditions` / `5f33c51630dcefd7794c415c3753d41845e7485f` (later commits changed docs only)  
**Profile:** optimized release test harness; deterministic synthetic quotient graphs

Test executable SHA-256: `b9616f19fb09998591165179cab2fe3cd592276ec272be11c6e81b111ecf4a03`.

## Commands and results

All commands exited 0; each exact test passed (1 passed, 0 failed):

```sh
BIN=/tmp/arch-notebook-target/release/build/arch-notebook/61d7f5861b49ab99/out/arch_notebook-61d7f5861b49ab99
$BIN --exact --nocapture --test-threads=1 tests::dense_quotient_graph_coarsens_nodes_and_aggregates_intercommunity_edges
$BIN --exact --nocapture --test-threads=1 tests::dense_screen_compression_conserves_aggregate_counts_across_edge_pages
$BIN --exact --nocapture --test-threads=1 tests::dense_screen_compression_preserves_quotient_bridge_cuts
$BIN --exact --nocapture --test-threads=1 tests::dense_screen_compression_preserves_low_strength_multi_edge_cut_signal
$BIN --exact --nocapture --test-threads=1 tests::community_interaction_pages_prioritize_cut_ties_from_coarser_levels
```

The regressions check that viewport compression retains distinct nearby groups, combines internal and external records and endpoint-pair counts with direction intact, conserves totals while paging 300 quotient ties, and preserves both formal quotient bridges and low-strength multi-edge-cut signals. A coarse-level bridge is prioritized when choosing the visible detail page.

This validates deterministic graph fixtures and headless view construction. It does not claim every source-graph minimum cut survives base-community aggregation, and it is not native visual or Clinton-corpus validation.
