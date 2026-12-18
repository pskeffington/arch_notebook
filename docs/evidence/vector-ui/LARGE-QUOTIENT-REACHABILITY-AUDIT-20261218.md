# Large-quotient reachability and hop audit — 2026-12-18

## Handoff

- **Task / owner:** verify graph-theory diagnostics on the rendered 100k-entity / 1m-link quotient and require the large-case audit to remain available / Codex.
- **Baseline:** `18a63cb718c819e5f53c2deba822c248a75ce345` on `codex/screen-centrality-rank-retention-20261217`.
- **Scope:** run the optimized production viewport stress, verify the screen Q, reachability, and hop-distortion readout is computed, and retain its performance and result evidence.
- **Changed paths:** `src/main.rs`, `README.md`, this report, and the raw release log.

## Results

The 100k-entity / 1m-link generated case produced 10,000 hierarchy communities and 47 nodes in the complete screen quotient (46 canvas nodes visible in the test viewport). All 47 selected quotient edges were painted. The bounded reachability audit completed rather than returning a work-budget “n/a”:

```text
SCREEN Q≈+0.969 · ΔQ +0.969 · 10000/10000 · PAIR EST. · quotient reach +0/-0/2162 · hops ↓2115/↑0/2162 · max Δ9685
```

No ordered node-pair reachability changed in the audited quotient. Hop counts shortened for 2,115 of 2,162 comparable ordered pairs, by as many as 9,685 hops. The UI therefore surfaces the major path-length distortion instead of implying that compressed screen paths are original graph distances. Q is marked as an estimate because this fixture lacks directional arc totals and triggers the reciprocal-pair fallback.

The optimized viewport stress passed its 16.7 ms frame limits: maximum preparation frame 9.532 ms; maximum warmed frame 0.919 ms. This is a synthetic CPU graph test, not a native desktop or Clinton-corpus result.

## Validation

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS** |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 1 passed / 0 failed. The production test asserts the large viewport readout includes computed quotient reachability and hop distortion, as well as scoped Q and the pair-estimate marker. |
| `git diff --check` | **PASS** |

Raw release log SHA-256: `23eaa84088c784f6fd79a65266d52f37e6d2523656887c0b0aedd64362fbac50` ([log](large-quotient-audit-100k-1m-release-20261218.log)).

## Remaining verification

The Clinton PDF and native display remain unavailable in this run. Repeat the same audit against the retained Clinton case and inspect the desktop topology canvas before treating this as complete product acceptance.
