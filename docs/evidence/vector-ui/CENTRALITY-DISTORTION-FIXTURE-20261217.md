# Screen quotient centrality distortion fixture — 2026-12-17

## Handoff

- **Task / owner:** characterize proxy centrality change after screen contraction / Codex implementer.
- **Baseline:** `b45072f62b23139c095743f42c5a898b0c0b2a06` on `codex/ui-00-chart-nested-conditions`.
- **Scope:** test-only fixture in `src/main.rs`; runtime ranking, node display, and compression policy are unchanged.
- **Source digest:** `src/main.rs` SHA-256 `911f754a32086f3b25d076be7d53b700d899907a41c27ec04f63f5db76ef1f2b`.
- **Method:** run the product's exact all-source directed Brandes helper on the source graph and the unit-edge directed quotient. Compare one singleton vertex that remains outside the merged group.

## Fixture and result

The source is a five-vertex directed chain. The quotient merges its two middle vertices into one group, leaving a four-vertex chain. The downstream singleton's normalized directed betweenness changes from **250,000,000 (0.25)** on the source graph to **333,333,333 (approximately 1/3)** on the quotient. Its raw role is unchanged, but the quotient graph and normalization denominator have changed.

Targeted command:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::screen_quotient_fixture_exposes_betweenness_shift_on_unmerged_proxy -- --exact --nocapture
```

Observed exit code: **0**, 1 passed. `cargo fmt --all` completed successfully.

## Limits and next work

This small fixture establishes that quotient centrality is not source centrality. It is not a large-graph ranking stability study and does not compare sampled estimates, undirected scores, weighted paths, or analyst selections. Proxy rankings continue to refer to the source graph; screen summaries must not imply otherwise. A follow-up [rank-retention fixture](CENTRALITY-RANK-STABILITY-20261217.md) now measures one broker mesh. Broader topology families, sampled estimates, Clinton-scale rank retention, and analyst selections remain open.
