# Dense chart topology compression — 2026-12-12

## Task and source

- **Task / owner:** Large-scale chart Q/A and topology-aware node compression; implementation session.
- **Repository / branch:** `arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline commit:** `99f36d29f6a69ce4d145387bf3deb24e243cad4d`.
- **Scope:** Explain and extend dense chart node compression; add chart-level entry to community detection and regression coverage.
- **Build output:** `/tmp/arch-notebook-target`.

## How compression works

Before this change, dense node compression binned visible entities into fixed 32-pixel screen cells. A cell rendered as a count-scaled mark; links were sampled in a separate pass. The chart did not use detected graph structure.

The chart now exposes **Detect communities** beside a dense chart. Community detection remains an explicit worker action. Once available, visible entities in each screen cell are partitioned by the existing exploratory community assignment. Up to four marks are drawn per cell; when more communities occupy a cell, the three largest remain distinct and the rest are combined into a mixed mark. Mark color represents the community, marker size/count represents the entities, and amber rings mark proxy entities that contact multiple detected communities. Individually selected entities remain individually painted. The community summary and exact interactions remain in Analysis.

The current detector is a heuristic partition of recorded links. These colors and proxy rings do not assert real-world affiliation or betweenness centrality. **This is not yet a quotient graph:** the dense chart still samples original relationship routes separately and does not render aggregated edges between compressed groups. That is the next graph-theoretic integration step; the UI currently reports cross-community link totals while Analysis provides exact interaction details.

## Changes

- Added a dense-chart community detection action and compact status summary.
- Kept detection asynchronous and existing worker invalidation clears stale dense summaries when community results arrive.
- Extended cell marks to retain community counts, proxy counts, and bounded mixed-group behavior.
- Added regression coverage for community/proxy encoding, the per-cell cap, and chart-level action visibility.
- Documented semantics and the quotient-graph limitation in `README.md`.

## Validation

Commands run from the source tree, before committing these changes:

```sh
cargo fmt --all
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline --tests
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_entity_ -- --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline large_entity_only_chart_condenses_overview_and_reveals_selected_entity -- --nocapture
```

- `cargo fmt --all`: **PASS**, exit 0.
- `cargo check --locked --offline --tests`: **PASS**, exit 0.
- Dense entity tests: **PASS**, 6 passed, 0 failed. Includes 100k-entity worker churn; observed 951 marks for 100,000 visible entities after selection/focus changes.
- Large entity-only chart action test: **PASS**, 1 passed, 0 failed; confirms the dense chart exposes the community action and does not draw all 10,000 entity labels.
- Optimized release repetition: **BLOCKED / NOT RUN TO COMPLETION**. The command session stopped reporting and its cargo/rustc process was no longer present; it was interrupted with exit 130. Do not treat this as a release-profile pass.
- Native display/GPU review: **BLOCKED**; no successful native app launch or visual inspection was completed in this session.

## Handoff

- **Outcome:** Debug build and focused headless UX checks pass. Quotient-graph aggregation and native graph visual review remain open.
- **Risk:** This change improves structural encoding of compressed nodes but does not yet solve the user's concern that the large chart reads as a matrix. Aggregated inter-group ties, edge weights, and a hierarchical/coarsenable graph layout are still needed to make topology drive the overview.
- **Next action:** Build an aggregated graph keyed by compressed group (community plus spatial cell), sum parallel link records and distinct endpoint pairs per inter-group edge, preserve direction, then render a bounded weighted quotient graph with drill-down to source records. Measure it on 100k entities / 1m links before claiming large-scale topology visualization readiness.
