# Screen quotient geodesic distortion oracle — 2026-12-17

## Handoff

- **Task / owner:** add a graph-theoretic shortest-path distortion fixture / Codex implementer.
- **Baseline:** `287e4d3c5a4e2623fcae999445f241786c2f8ccb` on `codex/ui-00-chart-nested-conditions`.
- **Scope:** test-only change in `src/main.rs`; no runtime behavior or compression policy changed.
- **Source digest:** `src/main.rs` SHA-256 `34abf126183a2caa14bee7b8f4232ed3e95ca9661edc7e8e06101220fc728568`.
- **Method:** independent Floyd–Warshall calculations on the directed source hierarchy graph and its unit-edge screen quotient. For each distinct screen-node pair reachable in both graphs, source distance is the minimum distance over represented source vertex pairs. The fixture reports compared pairs, pairs shortened by compression, pairs lengthened, and maximum absolute hop delta.

## Fixture and result

Source chain `X → a → b → Y` has three arcs. The screen partition merges `a` and `b`, producing `X → [a,b] → Y` with two arcs. The screen quotient allows entry through `a` and exit through `b`, measuring the known transit artifact directly.

| Reachable ordered screen pairs compared | Shortened | Lengthened | Maximum absolute delta |
|---:|---:|---:|---:|
| 3 | 1 | 0 | 1 hop |

The targeted test `tests::screen_geodesic_oracle_measures_distance_shortening_from_quotient_transit` passed. Full verification command:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline -- --test-threads=1
```

Observed exit code: **0**. Result: **330 passed, 0 failed, 26 ignored**, 266.77 seconds. `cargo fmt --all` and `git diff --check` also pass.

## Limits and next work

This is a small test oracle, not a production metric or a broad bound on distortion. It uses unweighted directed hop distance on a hand-built graph and does not measure weighted travel cost, centrality shifts, large-graph distortion distributions, or analyst task outcomes. Product labels must continue to disclose that screen compression can alter shortest paths and centrality. Next, extend measurement across the protected topology matrix and representative dense imports, then decide whether a bounded distance summary belongs in the interface.
