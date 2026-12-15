# Directed brokerage centrality for topology proxy ranking

- **Task / owner:** Extend graph theory in large-import topology QA / Codex
- **Branch:** `codex/ui-00-chart-nested-conditions`
- **Baseline:** `ed3c1718a263c24a0df1f2a8e63867da1ce4789e`
- **Scope:** Directed Brandes betweenness in proxy ranking, analyst display, and packet report; production-scale cost check.

## Change

Proxy ranking now uses normalized directed betweenness on the simple directed-arc graph, followed by normalized undirected betweenness, directional community reach, participation, neighbor counts, and incident records. Directional Brandes follows link orientation; an undirected relationship adds reciprocal arcs. Parallel records on an already represented directed arc do not inflate centrality. Small graphs (up to 64 entities) use all-source Brandes; larger graphs use 64 deterministic UUID-ordered sources. The preexisting undirected score remains visible for comparison.

The analyst panel labels the scores **B→** and **B↔** and explains their path definitions. The exported evidence report includes both columns and the sampling method. Directional in/out neighbor and community counts remain available beside them.

## Verification

| Check | Result |
|---|---|
| Directed three-node chain versus outward star | **PASS**; chain broker B→ = 0.5, star broadcaster B→ = 0; undirected scores tie |
| 12-entity three-community directed proxy fixture | **PASS**; directed and undirected betweenness are nonzero and repeated records leave both scores unchanged |
| Proxy ordering gives directed betweenness precedence | **PASS** |
| OUT/IN reversal, report columns, and headless UI labels / explanation | **PASS** |
| `cargo fmt --all -- --check && git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` | **PASS**, exit 0; existing dead-code warnings remain |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | **PASS**, 282 passed, 0 failed, 22 ignored; 89.67 s |

## Production hierarchy scale

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0. On generated 100,000-entity / 1,000,000-link input, the production worker produced 50,000 base groups → 8 parent groups. Parent focus selected 4,938 communities / 9,876 entities and retained 36,394 boundary ties / 43,460 endpoint pairs. The quotient represented all 100,000 proxies. Focused quotient frames were 9.524 ms cold / 3.371 ms warm; the analysis/focus workflow elapsed 14.663 s. Peak RSS was 1,300,236 KiB (about 1.24 GiB). The source graph is synthetic, not the Clinton mailbox corpus.

Compared with the immediately preceding directed-count build's run, the measured peak RSS increased from 1,252,316 KiB to 1,300,236 KiB and the focus workflow from 14.330 s to 14.663 s. These are single-run observations, not a controlled benchmark; they disclose the added cost without claiming a statistically significant delta.

## Hub-skew and repeated-record stress

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::hub_skew_and_parallel_records_preserve_structural_topology_at_scale -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0. The production analysis completed on 100,000 entities / 1,000,000 relationship records with 100,000 unique endpoint pairs and 900,000 duplicate records. It retained 100 hub proxies, 100 articulation entities, 100 quotient nodes and 100 quotient edges, representing all 100,000 entities. Cold/warm graph frames were 8.389 / 2.619 ms; workflow elapsed 1.484 s; peak RSS was 800,908 KiB. This workload exercises the distinct-arc directional inventory under heavy record duplication.

## Acceptance

- Directed/undirected path measures exposed distinctly: **PASS**.
- Analyst and report integration: **PASS**.
- Offline suite and compile check: **PASS**.
- Production 100k/1m worker and frame gate: **PASS**; focused frames below 16.7 ms.
- Native visual / GPU rendering and fresh Clinton corpus: **UNVERIFIED**.

Betweenness describes shortest paths in this constructed graph; it does not establish real-world control, intent, or causal influence. Above 64 entities the estimate is deterministic but sampled. This report is branch QA, not release readiness.
