# Directed modularity in community and screen compression

**Task / owner:** large-scale topology graphing / Codex orchestrator  
**Branch:** `codex/ui-00-chart-nested-conditions`  
**Baseline:** `8517ce1867965cd00b6ca522f08368bcd2e9fb0f`
**Source SHA-256:** `src/community.rs` = `265134d846041191dd14f43f9a500ad9a4dcb868f775fd604698ddf774025f25`; `src/main.rs` = `4fee32c4fa313c91c75aee09a81b7b8a81a84921f4750c8c5935fc6b6a49b84c`

## Change

The active chart community hierarchy now uses deterministic directed modularity with separate in-strength and out-strength terms. Each relationship record contributes one unit to its directed arc. An undirected record contributes a reciprocal pair of arcs. Repeated records therefore strengthen a sender/recipient tie; dates, confidence, and relationship type remain outside the partition model. Self-links and missing endpoints are excluded, isolates remain singleton communities, and disconnected fragments are split by weak connectivity after local moves.

Parent quotient arcs sum record weights and retain self-loops for internal volume. The chart's screen-cell compression uses the same directed modularity null model and record-weighted directional aggregates. A contraction still requires adjacency and same-cell placement, positive gain, and no protected cut. Quotient bridges and low-relative-strength ties remain incompatible; proxy, articulation, and maximum-core protections remain active.

The implementation is a dependency-free local-move heuristic, not Louvain or Leiden and not a globally optimal partition. It uses resolution γ = 1.0, UUID-ordered traversal, at most 50 sweeps, and deterministic tie resolution. Entity-level proxy betweenness, articulation vertices, k-core, bridge detection, quotient edge width, and edge-pair counts remain undirected / distinct-pair measures. Consequently, repeated-record volume changes modularity grouping and screen contraction but does not inflate those separate structural statistics or the edge-width encoding.

## Verification

| Check | Result |
|---|---|
| `cargo fmt --all -- --check && git diff --check` | **PASS**, exit 0 |
| Directed modularity tests | **PASS** — one-way star differs from undirected partition; transpose is stable; weighted bridge changes the grouping; duplicate record and insertion-order cases are deterministic |
| Directed screen tests | **PASS**, 3 tests — in/out null-model gain, zero-gain one-way tie stays separate, reciprocal positive-gain tie contracts, protected quotient bridge remains separate |
| Existing screen compression tests | **PASS**, 12 passed, 0 failed — disconnected components, cuts, weak ties, proxies, articulations, cores, edge-page conservation, and live-gain recheck |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | **PASS**, 268 passed, 0 failed, 21 ignored; 96.29 s on the final algorithm and analysis-packet / chart method wording. After the final legend copy change, `dense_quotient_graph_coarsens_nodes_and_aggregates_intercommunity_edges` also passed. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` | **PASS**, exit 0; four existing dead-code warnings. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --locked --offline` | **PASS**, exit 0; four existing dead-code warnings. |
| Release hierarchy stress: `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1` | **PASS** on a run: 100k entities / 1m directed relationship records; levels `[50,000, 8]`; 8 quotient nodes / 19 edges; all 100k entities and proxies accounted for; cold frame 16.119 ms, warm 3.917 ms; analysis-to-focus elapsed 11.477 s; peak RSS 1,212,156 KiB. |
| Same release stress, repeat | **INTERMITTENT** — two subsequent cold-frame samples missed the 16.7 ms gate at 18.349 ms and 17.676 ms. Dense overview phases were 3.02–4.10 ms; the test remains sensitive to whole-frame load. Do not report the cold-frame gate as stable. |

The named Clinton corpus and native GPU/compositor path were not available in this worktree/environment and are not validated by this synthetic stress run.

**Changed paths:** `src/community.rs`, `src/main.rs`, `README.md`, `RELEASING.md`, this evidence note.  
**Next action:** improve repeatable cold-frame margin, then run the real Clinton corpus through the directed hierarchy and inspect the rendered topology, proxy ranking, and cut behavior.
