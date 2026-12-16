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
| Optimized 100k-SCC / 1m-arc paired compression stress | **PASS**, bounded mode condensed 100,000 SCCs to 4 nodes in 1,279.886 ms; strict mode retained 100,000 screen nodes in 239.390 ms |
| Optimized production overview, 10k one-way SCCs / 100k arcs | **PASS**, bounded view rendered 4 nodes in 102.705 ms; strict view rendered all 10,000 SCC nodes in 45.265 ms, with the existing 240-edge detail page disclosed as incomplete |
| Native desktop/GPU review | **BLOCKED**, current session cannot inspect or manipulate the notebook display safely |
| Clinton corpus | **BLOCKED**, corpus/share remains unavailable in this host session |

The full debug and optimized suites include graph quotient, SCC, bridge, articulation, modularity, interaction aggregation, and headless UI coverage. Strict mode was additionally measured through both the screen coarsener at 100k SCCs / 1m arcs and the production overview builder at 10k SCCs / 100k arcs. It retains singleton SCCs as separate nodes while keeping edge detail bounded and disclosed. A first production-overview assertion incorrectly expected complete edge materialization; the rerun confirms the designed 240-edge page fallback and marks aggregate edges incomplete.

**Changed paths:** `src/main.rs`, this report, and `README.md`.  
**Status:** strict mode implementation, debug/release suites, and 100k/1m coarsener plus 10k/100k production-overview stress **PASS**; named-corpus and native visual/GPU acceptance remain open.
**Next action:** inspect the control, 10k-node result, and paged-edge disclosure in the native UI; then validate against the Clinton corpus when it is available.
