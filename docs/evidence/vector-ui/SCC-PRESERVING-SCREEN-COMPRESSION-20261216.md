# SCC-preserving screen compression — 2026-12-16

**Task / owner:** Integrate a reachability-aware screen compression policy in the topology graph / Codex  
**Baseline:** `75f669ebb84403ea2be9d9ad54142f4a9f9f4201`  
**Scope:** Add a selectable strict policy that does not fold quotient vertices across directed strongly connected components (SCCs), without changing the bounded default or the asynchronous overview architecture.

## Implementation

The topology toolbar now includes **Preserve SCCs**. When enabled, screen compression only considers candidates whose endpoints are in the same SCC at the active hierarchy level. If SCC labels are unavailable, strict mode fails closed and does not contract candidates. Same-SCC merges still need the existing positive live directed-modularity gain, non-worsening conductance, viewport-cell match, and structural guard checks. This policy prevents the screen quotient from combining distinct SCCs; it does not claim to preserve every directed path or other graph property after within-SCC contraction.

The control is off by default. Its state is part of the chart and navigator overview cache keys, and both asynchronous and deferred preparation receive the policy, so a mode change cannot reuse a cached overview from the other mode. The graph hint names the active policy. The existing bounded mode remains available for compact summaries and explicitly warns when its nodes combine SCCs.

## Verification

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` | **PASS**, exit 0 (existing dead-code warnings) |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline` | **PASS**, exit 0 (existing dead-code warnings) |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::production_overview_scc_policy_keeps_cross_component_nodes_separate -- --exact` | **PASS**, 1 passed; optimized production-overview policy check |
| SCC policy unit test | **PASS**, bounded mode can contract a profitable cross-SCC edge; strict mode rejects it and still permits an eligible same-SCC merge |
| Production overview policy test | **PASS**, collocated one-way SCCs merge in bounded mode and remain separate rendered nodes in strict mode; strict nodes report no more than one SCC |
| SCC containment oracle | **PASS**, for every directed simple graph through four vertices, any two vertices contracted together by strict mode share an SCC label |
| Topology quotient suite | **PASS**, 33 passed, 0 failed, 2 opt-in stresses ignored |
| Full debug suite | **PASS**, 302 passed, 0 failed, 25 ignored, 99.67 seconds |
| Full optimized release suite | **PASS**, 302 passed, 0 failed, 25 ignored, 18.29 seconds |
| Optimized 100k-SCC / 1m-arc compression stress, bounded default | **PASS**, 100,000 SCCs condensed to 4 nodes in 1,063.929 ms |
| Native desktop/GPU review | **BLOCKED**, current session cannot inspect or manipulate the notebook display safely |
| Clinton corpus | **BLOCKED**, corpus/share remains unavailable in this host session |

The full debug and optimized suites include graph quotient, SCC, bridge, articulation, modularity, interaction aggregation, and headless UI coverage. The strict mode's release check uses the production overview builder on a collocated one-way quotient; the separate 100k/1m stress above exercises the bounded default. An optimized 100k/1m run with strict mode enabled remains an open scale gate because it intentionally leaves distinct SCCs uncontracted.

**Changed paths:** `src/main.rs`, this report, and `README.md`.  
**Status:** strict mode implementation and debug verification **PASS**; optimized strict-mode scale, named-corpus, and native visual/GPU acceptance remain open.  
**Next action:** run the ignored 100k-entity / 1m-link hierarchy stress in optimized strict mode, then inspect the control and larger-node fallback in the native UI.
