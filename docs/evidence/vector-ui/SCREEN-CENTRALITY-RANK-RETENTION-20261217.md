# Screen-compression broker-rank audit — 2026-12-17

## Handoff

- **Task / owner:** connect screen-node compression to graph-theory broker centrality and record rank distortion / Codex.
- **Baseline:** `f3c9fd3825580b7f86b8359076560051855fb41c` on `codex/ui-00-chart-nested-conditions`.
- **Scope:** compare source-graph directed betweenness with the quotient produced by the screen coarsener on the existing deterministic 2,813-entity / 6,173-record synthetic topology fixture.
- **Changed paths:** `README.md`, `src/main.rs`, this report, and both raw test logs.

## Method and result

The fixture builds a directed adjacency list from its relationship records, applies production screen compression, and remaps the resulting roots to a compact quotient. It computes approximate directed betweenness on both graphs using the application implementation. For each screen node, it takes the maximum source betweenness among that node's members and compares the resulting group ordering with quotient-node betweenness. This max-member comparison asks whether a strong source broker is represented by a highly ranked quotient node; it does not define a group centrality measure.

| Measurement | Result |
|---|---:|
| Input fixture | 2,813 entities / 6,173 records |
| Compressed screen nodes | 39 |
| Protected proxy vertices / preserved bridge ties | 8 / 7 |
| Singleton-only rank audit | Spearman ρ = 0.989796; top 4 retained 4/4 across 21 singletons |
| All-screen-group max-member audit | Spearman ρ = 0.824797; top 4 retained 4/4 across 39 groups |
| Production overview exercised in same fixture | 1,251 detected base communities → 18 rendered nodes; 2,091 proxy entities represented; 4 quotient bridges visible |

The synthetic stress test now asserts that all four highest-ranked source-member groups remain in the quotient top four and that Spearman ρ is at least 0.80. The separate hub/articulation motif matrix also passes; its hub-fan case retains 3/4 top singleton ranks, demonstrating that rank changes still occur under contraction.

## Validation

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS** |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::clinton_scale_dense_quotient_compresses_clusters_and_preserves_boundaries -- --exact --nocapture --test-threads=1` | **PASS**, 1 passed / 0 failed. Raw log SHA-256: `a501af1945c7f289c8ba1f5fa510f9c35c57baecdc4241bde2b5f335a57d0128`. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::screen_centrality_rank_matrix_covers_hub_and_articulation_motifs -- --exact --nocapture --test-threads=1` | **PASS**, 1 passed / 0 failed, covering four directed motifs. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::headless_ui_drives_geodesic_and_detected_community_actions -- --exact --nocapture --test-threads=1` | **PASS**, 1 passed / 0 failed; the rendered analysis pane exposes the compression-induced proxy-rank caveat. Raw log SHA-256: `16a4996a480db920185f25b03db6dd30cae19024a1bfe1d75087a3742a1425cf`. |
| `git diff --check` | **PASS** |

Raw focused-test logs: [clinton-scale-centrality-quotient-audit-20261217.log](clinton-scale-centrality-quotient-audit-20261217.log) and [centrality-compression-warning-ui-20261217.log](centrality-compression-warning-ui-20261217.log).

## Limits / next work

The fixture is generated and fictional; “Clinton-scale” is a legacy test name and does **not** mean the Clinton email corpus was loaded. Rank retention is only one aspect of compression quality and does not prove path, centrality-value, or real-corpus rank preservation. Native desktop readability and the actual Clinton corpus remain unverified. Repeat this audit against the real retained case when that source is available, and inspect proxy identity/rank retention through the native topology UI.
