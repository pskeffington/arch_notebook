# Runtime screen quotient geodesic audit — 2026-12-17

## Handoff

- **Task / owner:** report shortest-hop distortion in the bounded screen audit / Codex implementer.
- **Baseline:** `3de950b6e99efaffdffe2e6f182db992ff82debc` on `codex/ui-00-chart-nested-conditions`.
- **Scope:** runtime audit and its visible summary in `src/main.rs`; merge policy is unchanged.
- **Source digest at full-suite run:** `src/main.rs` SHA-256 `7e34f4b0b9fc69ba224a540bc6f288f4a24de76b7fd253e883e0048009f36b2a`.
- **Final source digest:** `src/main.rs` SHA-256 `f98890c12c5e52bee3578d76db9751f3e5e14cb0202e601b4ebc60fb03f11bca`.

## Behavior

The bounded audit now computes BFS minimum hop distances from each visible source node in both the hierarchy graph and screen quotient. Source distance to a target screen node is the minimum over all represented hierarchy vertices. The summary reports reachability over/understatement, then counts pairs reachable in both graphs whose quotient path is shorter or longer and the maximum absolute hop difference. Unreachable pairs and reachability mismatches are excluded from the geodesic comparison. Edges are unweighted and directed according to the existing source summaries.

The audit keeps its 250,000 estimated-work refusal behavior. It reuses per-source traversal and aggregates source distances to screen nodes in one pass; it does not add a separate all-pairs distance matrix.

## Verification

The one-hop transit fixture now checks both the Floyd–Warshall oracle and production audit: 3 reachable ordered screen pairs compared, 1 shortened, 0 lengthened, maximum absolute difference 1 hop. A 10,000-vertex / 9,999-summary directed chain is also audited across 3 screen groups: 3 reachable pairs compared, 1 shortened, maximum absolute difference 7,999 hops, with **3.468 ms** measured elapsed in the focused debug run. Uncompressed DAG identity, invented reachability, and five protected/summarized topology fixtures also pass exact expectations. The overview summary test checks that the UI label exposes both reachability and geodesic fields.

Full command:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline -- --test-threads=1
```

Observed exit code: **0**. Result: **332 passed, 0 failed, 26 ignored**, 264.45 seconds. Raw output: [full debug suite log](GEODESIC-RUNTIME-AUDIT-FULL-DEBUG-20261217.log). Focused output for the 10k case: [10k audit log](GEODESIC-RUNTIME-AUDIT-10K-DEBUG-20261217.log). The help-text and unit-hop confidence regression tests each passed in focused runs. Formatting and diff checks pass.

## Limits and next work

The metric is minimum unweighted hop distance between visible groups, not source-entity pair distance distribution. There is no weighted path-cost model in the current product contract: shortest-path analysis charges one hop per eligible relationship and explicitly ignores confidence, type, and date. Confidence levels are displayed as line styles; treating the ordinal 1–3 confidence field as a numeric traversal cost would invent semantics. A regression now confirms a confidence-1 direct edge wins over a two-hop route of confidence-3 edges, and changing that direct edge to confidence 3 does not change the chosen path. This does not measure centrality shifts, alternate-path counts, or analyst task outcomes. Large views above the existing audit budget remain **not computed**; Clinton corpus validation and native GPU/pointer review remain **NOT VERIFIED**. Screen compression is still not guaranteed to preserve shortest paths or centrality. A weighted shortest-path feature needs an explicit, meaningful cost field and documented transformation before it can be evaluated.
