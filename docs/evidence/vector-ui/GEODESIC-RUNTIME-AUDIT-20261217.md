# Runtime screen quotient geodesic audit — 2026-12-17

## Handoff

- **Task / owner:** report shortest-hop distortion in the bounded screen audit / Codex implementer.
- **Baseline:** `3de950b6e99efaffdffe2e6f182db992ff82debc` on `codex/ui-00-chart-nested-conditions`.
- **Scope:** runtime audit and its visible summary in `src/main.rs`; merge policy is unchanged.
- **Source digest at full-suite run:** `src/main.rs` SHA-256 `7e34f4b0b9fc69ba224a540bc6f288f4a24de76b7fd253e883e0048009f36b2a`.
- **Final source digest:** `src/main.rs` SHA-256 `47414ffe94fc5948aca1d5931bfbe2e6d8eeddbb32f3882fe745a3c35bff1fc0`. The post-suite edit clarified the help text and added an assertion for that wording; the focused help test passed afterward.

## Behavior

The bounded audit now computes BFS minimum hop distances from each visible source node in both the hierarchy graph and screen quotient. Source distance to a target screen node is the minimum over all represented hierarchy vertices. The summary reports reachability over/understatement, then counts pairs reachable in both graphs whose quotient path is shorter or longer and the maximum absolute hop difference. Unreachable pairs and reachability mismatches are excluded from the geodesic comparison. Edges are unweighted and directed according to the existing source summaries.

The audit keeps its 250,000 estimated-work refusal behavior. It reuses per-source traversal and aggregates source distances to screen nodes in one pass; it does not add a separate all-pairs distance matrix.

## Verification

The one-hop transit fixture now checks both the Floyd–Warshall oracle and production audit: 3 reachable ordered screen pairs compared, 1 shortened, 0 lengthened, maximum absolute difference 1 hop. Uncompressed DAG identity, invented reachability, and five protected/summarized topology fixtures also pass exact expectations. The overview summary test checks that the UI label exposes both reachability and geodesic fields.

Full command:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline -- --test-threads=1
```

Observed exit code: **0**. Result: **331 passed, 0 failed, 26 ignored**, 267.79 seconds. Raw output: [full debug suite log](GEODESIC-RUNTIME-AUDIT-FULL-DEBUG-20261217.log). After a follow-up help-text clarification, `tests::topology_compression_help_explains_graph_invariants_and_summary_limits` also passed (1 passed). Formatting and diff checks pass.

## Limits and next work

The metric is minimum unweighted hop distance between visible groups, not source-entity pair distance distribution. It does not measure weighted path cost, centrality shifts, alternate-path counts, or analyst task outcomes. Large views above the existing audit budget remain **not computed**; Clinton corpus validation and native GPU/pointer review remain **NOT VERIFIED**. Screen compression is still not guaranteed to preserve shortest paths or centrality.
