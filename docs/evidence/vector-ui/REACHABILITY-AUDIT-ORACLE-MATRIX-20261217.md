# Reachability oracle fixture matrix — 2026-12-17

## Handoff

- **Task / owner:** validate compressed-screen reachability audit fixtures / Codex implementer.
- **Baseline:** `b8652e747e8031434bf4d8286dc21efbe2e7fc09` on `codex/ui-00-chart-nested-conditions`.
- **Scope:** test-only extension in `src/main.rs`; no production algorithm changes.
- **Source digest:** `src/main.rs` SHA-256 `779f58c96318331f09fc7aa44da0ac1528410f752ec6f538e397be80aa39de28`.

## Method and result

The new test helper constructs a Floyd–Warshall all-pairs reachability oracle independently over the hierarchy source quotient and the screen quotient. It counts compressed-only and source-only ordered pairs of distinct screen nodes, then compares those values to the production bounded audit and fixture-specific expectations.

| Topology fixture | Structural assertion | Expected audit differences | Result |
|---|---|---:|---|
| Disconnected weak components folded into one component tile, plus a separate component | 3 source components | 0 over / 0 under | PASS |
| Articulation broker chain | Middle vertex is the articulation | 0 / 0 | PASS |
| Reciprocal 4-cycle grouped into adjacent pairs | All 4 cycle edges belong to 2-edge cuts | 0 / 0 | PASS |
| Exact directed twins | Identical incoming and outgoing neighbor sets | 0 / 0 | PASS |
| Duplicate and reversed directed records | Record multiplicity differs while distinct directed-arc summaries match | 0 / 0 | PASS |

Command:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline -- --test-threads=1
```

Observed exit code: **0**. Result: **329 passed, 0 failed, 26 ignored**, 264.63 seconds. Raw output: [full debug suite log](REACHABILITY-AUDIT-ORACLE-FULL-DEBUG-20261217.log). The focused matrix test also passed independently before the suite run.

## Limits and next work

This verifies existential reachability only. It does not measure shortest-path distance distortion, betweenness/closeness centrality change, or analyst-visible comprehension. Existing 100k-entity / 1m-link release stress evidence remains unchanged because this patch is test-only. Native GPU/pointer review and fresh Clinton corpus validation are **NOT VERIFIED**. Next algorithmic comparison should quantify path and centrality distortion across the same protected-topology fixtures before describing the compression as fidelity-preserving.
