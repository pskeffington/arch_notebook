# Topology compression graph-theory help — 2026-12-16

**Task / owner:** Explain graph-theoretic compression behavior in the analyst topology UI / Codex  
**Baseline:** `3799f070a1d1ac4eef8ed3f6f3b5f57655a66d78`  
**Scope:** Add explanatory hover help to the `TOPOLOGY COMPRESSION` header and a focused regression test. No graph algorithm or compression behavior changed.

The help describes the two reductions in the displayed graph: the directed-modularity community hierarchy and screen-space merges that require positive directed modularity gain without worsening conductance. It lists bridge, articulation, non-trivial k-core, weak-tie, and uniquely paired two-edge-cut constraints. It explains that folded tie and record counts remain inspectable in node details. It also identifies the dense overview backbone as an undirected maximum spanning forest with certified two-edge-cut ties restored, and explicitly says this does not preserve directed reachability, all cycles, shortest paths, or every centrality value. The final instruction directs analysts to zoom or click for finer structure.

## Verification

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::topology_compression_help_explains_graph_invariants_and_summary_limits -- --exact` | **PASS**, 1 passed, 0 failed, exit 0 |

The first test invocation used an unqualified name and matched zero tests; it was corrected and the qualified command above ran the intended test.

**Changed paths:** `src/main.rs`, `README.md`, and this evidence note.  
**Status:** PASS for the explanatory UI text regression. Native desktop review and fresh named-corpus analysis remain unverified.  
**Next action:** Continue topology interaction QA on a large real case and verify the text against a rendered native graph when display access is available.
