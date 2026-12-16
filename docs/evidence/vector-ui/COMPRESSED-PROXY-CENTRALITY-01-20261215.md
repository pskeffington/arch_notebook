# Proxy centrality carried into compressed topology nodes

- **Task / owner:** Keep graph-theory evidence visible after screen compression / Codex
- **Branch:** `codex/ui-00-chart-nested-conditions`
- **Baseline:** `4bd76af677f9cb19586ce85248bab7ea1f4b5329`
- **Scope:** Carry centrality scores for the visible top-ranked proxy anchor into compressed-node hover details.

## Change

The screen compressor already protects a top-ranked proxy representative per occupied cell and draws it with a gold ring. The compressed node model now retains the anchor's directed and undirected normalized betweenness values. Hover text displays B→ and B↔ beside the anchor name, so the reason for preserving that representative remains inspectable after quotient condensation. Aggregated proxy counts and all existing community, entity, cut, core, conductance, and record summaries remain available.

## Verification

| Check | Result |
|---|---|
| Clinton-scale synthetic production quotient compression | **PASS**; 1,253 base quotient vertices → 33 rendered nodes; 2,813 entities and 2,092 proxy counts retained; 4 quotient bridges visible |
| Top-ranked proxy remains a standalone anchor and carries both centrality scores | **PASS** |
| Compressed-node hover formats the anchor name, B→, and B↔ values | **PASS** |
| Production chart headless pointer hover renders both centrality labels after the pointer settles | **PASS** |
| Proxy anchor identity and aggregate proxy-ring regression | **PASS** |
| `cargo fmt --all -- --check && git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | **PASS**, 282 passed, 0 failed, 22 ignored; 88.12 s |

This is a synthetic graph fixture using Clinton-scale counts; it is not the Clinton email corpus. It verifies headless production model/render data, not native visual readability or GPU output.

## Acceptance

- Compressed node retains the centrality values that determine its highlighted proxy anchor: **PASS**.
- Existing entity, proxy, and bridge conservation: **PASS**.
- Native visual/GPU validation and fresh Clinton corpus: **UNVERIFIED**.

This is branch QA, not release readiness. Centrality remains a structural summary, not evidence of real-world influence or causality.
