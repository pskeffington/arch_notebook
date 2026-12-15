# Directional cross-community proxy inventory

- **Task / owner:** Integrate directed graph measures into proxy ranking / Codex
- **Branch:** `codex/ui-00-chart-nested-conditions`
- **Baseline:** `b83abf2f0871ddfc96fc8bb1048e06a255f8b6a7`
- **Scope:** Distinct incoming/outgoing neighbor and cross-community counts; ranking, analyst UI, and packet report.

## Graph measures and interpretation

The proxy inventory now reports four directional counts:

- **Outgoing neighbors / incoming neighbors:** distinct adjacent entities across all communities.
- **Outgoing communities / incoming communities:** distinct other detected communities contacted in that direction.

An undirected relationship contributes to both directions. Repeated records on the same ordered endpoint arc count once in neighbor/reach measures; they remain represented by the separate incident-record total. Existing normalized betweenness is still undirected Brandes on distinct endpoint pairs, and participation remains the undirected distinct-neighbor community-spread measure. Ranking keeps betweenness first and breaks ties with maximum directional community reach, total directional reach, participation, and remaining structural summaries. These features distinguish outbound broadcasters, inbound collectors, and bidirectional brokers without treating direction as causality.

## Verification

| Check | Result |
|---|---|
| Directed three-clique fixture, then reverse all directed boundary arcs | **PASS**; outbound broker becomes inbound collector, and undirected betweenness remains unchanged |
| Undirected proxy count regression | **PASS**; reciprocal OUT/IN counts agree |
| Equal-betweenness ranking regression | **PASS**; broader directional community reach breaks the tie |
| Packet report columns and explanatory text regression | **PASS** |
| Headless analyst panel exposes OUT/IN inventory and interpretation | **PASS** |
| `cargo fmt --all && git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | **PASS**, 281 passed, 0 failed, 22 ignored; 110.09 s |

The full-suite run first exposed a stale 30-second test helper deadline: the 100k-entity/100k-link worker took 30.22 s and the helper failed before retrieving its result. The helper now uses the 60-second production-worker acceptance window. The test then passed on its own and in the final full-suite run.

## Production scale check

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0. The production worker processed generated 100,000-entity / 1,000,000-link data, producing 50,000 base groups → 8 parent groups. The focused parent represented 4,938 communities / 9,876 entities with 36,394 boundary ties and 43,460 endpoint pairs. The quotient retained all 100,000 proxy counts. Observed cold/warm quotient frames were 7.561 / 3.404 ms; the worker/focus workflow took 14.330 s. Peak RSS rose from 660,228 KiB before worker start to 1,252,316 KiB after. Input links are synthetic, not Clinton corpus data.

## Acceptance

- Directional inventory and ranking: **PASS**.
- Headless UI and exported report integration: **PASS**.
- Offline suite: **PASS**.
- Production 100k/1m worker and focus: **PASS**.
- Native visual/interactive validation, GPU rendering, and named Clinton corpus behavior: **UNVERIFIED**.

This evidence is branch QA. It does not certify true influence, causal roles, ground-truth communities, or cut-preserving graph sparsification.
