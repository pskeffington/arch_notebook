# Large-quotient reachability and hop audit — 2026-12-18

## Handoff

- **Task / owner:** verify graph-theory diagnostics on the rendered 100k-entity / 1m-link quotient and require the large-case audit to remain available / Codex.
- **Baseline:** `18a63cb718c819e5f53c2deba822c248a75ce345` on `codex/screen-centrality-rank-retention-20261217`.
- **Scope:** run the optimized production viewport stress, verify the screen Q, reachability, and hop-distortion readout is computed, and retain its performance and result evidence.
- **Changed paths:** `src/main.rs`, `README.md`, this report, the raw release log, and focused screen-compression regression log.

## Results

The 100k-entity / 1m-link generated case produced 10,000 hierarchy communities and 47 nodes in the complete screen quotient (46 canvas nodes visible in the test viewport). All 47 selected quotient edges were painted. The optimized large-case acceptance now requires the bounded reachability audit to complete with **zero** changed ordered-pair reachability, rather than returning a work-budget “n/a” or hiding false reachability changes:

```text
SCREEN Q≈+0.969 · ΔQ +0.969 · 10000/10000 · PAIR EST. · quotient reach +0/-0/2162 · hops ↓2115/↑0/2162 · max Δ9685
```

No ordered node-pair reachability changed in the audited quotient. Hop counts shortened for 2,115 of 2,162 comparable ordered pairs, by as many as 9,685 hops. The UI therefore surfaces the major path-length distortion instead of implying that compressed screen paths are original graph distances. Q is marked as an estimate because this fixture lacks directional arc totals and triggers the reciprocal-pair fallback.

The optimized viewport stress passed its 16.7 ms frame limits: maximum preparation frame 9.532 ms; maximum warmed frame 0.919 ms. This is a synthetic CPU graph test, not a native desktop or Clinton-corpus result.

## Validation

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS** |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 1 passed / 0 failed. The production test asserts zero reachability overstatement / understatement, computed hop diagnostics, scoped Q, and the pair-estimate marker. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline screen_ -- --nocapture --test-threads=1` | **PASS**, 43 passed / 0 failed / 1 ignored; includes directed-compression graph oracles, reachability-vs-Floyd checks, and centrality / geodesic regressions. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_screen_compression_conserves_aggregate_counts_across_edge_pages -- --exact --nocapture --test-threads=1` | **PASS**, 1 passed / 0 failed; screen totals remain conserved across edge pages. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` | **PASS**, 337 passed / 0 failed / 26 ignored on the current source. Full-suite log SHA-256: `17480d68fadda121b217f04956c0c0c30a0e2f0fc8a412f5a8a94dd04d97304e`. |
| `git diff --check` | **PASS** |

Raw large-case log SHA-256: `3c639da13599982892d46b903af29c431e0a2d6e27b94ff132e8c5d6d6126ba1` ([log](large-quotient-audit-100k-1m-release-20261218.log)). Focused screen regressions log SHA-256: `8c0be040c61b955f06b14b9306448896867fe3684413c02e49ee395b6f46cf2d` ([log](screen-compression-oracle-regressions-release-20261218.log)). Full-suite log: [337 passed / 0 failed / 26 ignored](FULL-RELEASE-SUITE-20261218.log).

## Remaining verification

The Clinton PDF and native display remain unavailable in this run. Repeat the same audit against the retained Clinton case and inspect the desktop topology canvas before treating this as complete product acceptance.
