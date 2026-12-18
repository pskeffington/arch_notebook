# Proxy score provenance in compressed topology UI — 2026-12-17

## Handoff

- **Task / owner:** clarify which graph the proxy-anchor centrality describes / Codex implementer.
- **Baseline:** `c00aa451a1144b66200f41173cb6e87c9d8ce9ce` on `codex/ui-00-chart-nested-conditions`.
- **Scope:** copy and test assertions in `src/main.rs`; scores, ranking, and compression behavior are unchanged.

## Change and verification

The cross-community proxy panel now says rankings are computed on the source entity graph before hierarchy and screen compression, and that a compressed node displays a representative anchor rather than group centrality. The compressed node hover labels the anchor's directed and undirected betweenness as source-graph values.

Focused headless UI tests:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::quotient_proxy_anchors_are_distinct_from_aggregated_proxy_counts -- --exact --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::headless_ui_drives_geodesic_and_detected_community_actions -- --exact --nocapture
```

Observed exit code: **0** for each; **1 passed** per command. `cargo fmt --all` and `cargo fmt --all -- --check` completed successfully; `git diff --check` passes.

## Limits and next work

This clarifies provenance; it does not quantify how well source proxy rankings survive compression. Rank correlation and top-k retention across topology motifs and realistic dense imports remain unmeasured. No native GPU or pointer review was performed.
