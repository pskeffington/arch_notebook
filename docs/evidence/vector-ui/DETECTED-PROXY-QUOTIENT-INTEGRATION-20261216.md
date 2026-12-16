# Detected proxy metrics through quotient compression — 2026-12-16

**Task / owner:** Verify proxy graph-theory metrics from detected communities survive quotient screen compression and reach analyst hover / Codex.
**Baseline:** `163a9b228a049da865aea85e142e194a163f6855`
**Scope:** Exercise production-prepared quotient coordinates, proxy-anchor selection, compressed node metadata, and hover text using a generated three-community broker graph.

## Integration finding

An initial version of the regression test passed a bare `detected_community_analysis` snapshot to the renderer. That function prepares community and proxy metrics but, like the production worker before layout preparation, does not populate graph coordinates. The renderer correctly produced no visible node for that unlaid-out snapshot. The test now mirrors the production worker by running `community_quotient_layout` and `community_hierarchy_quotient_layout` before rendering.

The generated input has three four-entity cliques and one cross-community broker. Detected proxy ranking selects the broker. The quotient renderer preserves its anchor and all six distinct contact measures: total, outgoing, and incoming neighboring entities, plus total, outgoing, and incoming contacted communities. Hover text reports `5 entities (5 out / 5 in) across 2 communities (2 out / 2 in)`. This verifies metric propagation into the compressed view; the source contacts and counts are not fabricated by screen-cell compression.

## Verification

| Command / check | Result |
|---|---|
| `cargo fmt --all` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::detected_community_proxy_counts_only_other_communities -- --exact --nocapture --test-threads=1` | **PASS**, 1 passed, 0 failed |
| Same release command selecting `tests::dense_chart_paints_community_quotient_edges_instead_of_sampled_routes` | **PASS**, 1 passed, 0 failed; rendered proxy identity/name and directional contact hover is covered |
| Same release command selecting ignored `tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links` | **PASS**, 1 passed, 0 failed; 100k entities / 1m links, 112 screen nodes, all 113 selected quotient edges center-matched to painted segments; 5.563 ms maximum preparation frame and 1.671 ms maximum warmed frame |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` | **PASS**, complete 324-test suite: 299 passed, 0 failed, 25 ignored, 31.96 s |
| `cargo fmt --all -- --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --locked --offline` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline` | **PASS**, exit 0 |

These checks use synthetic graph input and headless CPU rendering. They verify metric integration and quotient paint behavior, not native GPU presentation or the Clinton email corpus. Native visual review and current-branch named-corpus analysis remain open.

The check and build commands completed with six pre-existing dead-code warnings for topology helpers and `DenseEntityOverview` fields. No new dependency or warning suppression was added.

## Status

**PASS** for detected proxy computation → production-style layout preparation → compressed quotient node anchor → hover contact summary, and for the cited current-source scale paint check. **OPEN** for Clinton-corpus and native GPU acceptance.

**Changed paths:** `src/main.rs`, `README.md`, this evidence report.
