# Directed SCC-band compression stress — 2026-12-17

## Handoff

- **Task / owner:** verify screen-compression behavior on a 100k-vertex, million-arc directed graph / Codex.
- **Source baseline:** `a5f07a93a6e7a901483566964f491966e568649e` on `codex/ui-00-chart-nested-conditions`.
- **Changed paths:** this report and its raw test log; no runtime algorithm changes.
- **Scope:** exercise bounded modularity/conductance compression against strict SCC-preserving mode on a synthetic forward DAG band.

## Fixture and observed behavior

The opt-in production-helper test creates 100,000 vertices, each with forward arcs to the next ten vertices, plus 55 additional arcs from vertex 0. This yields exactly 1,000,000 directed arcs. An iterative SCC pass verifies 100,000 singleton SCCs.

All vertices share one synthetic screen cell and are unprotected, deliberately maximizing eligible merges:

- **Bounded mode:** positive directed-modularity contractions produce 4 screen roots, a 25,000:1 vertex-to-root ratio, in 948.102 ms.
- **Strict mode:** cross-SCC merges are disabled, so all 100,000 roots remain separate; compression completes in 689.009 ms.

## Verification

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::directed_scc_screen_compression_condenses_one_way_100k_node_band -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed, 0 failed, 361 filtered out, 1.66 seconds. Raw output SHA-256: `7f200ca547a2328ca791d10d88818bfb9912e12384494ffb0a571bf7b15314d4` in [the release log](TOPOLOGY-DIRECTED-SCC-BAND-100K-FINAL-RELEASE-20261217.log).

## Limits

This is a synthetic algorithm stress, not a rendered 100k-node canvas test. It measures SCC labeling and screen-root formation; it does not audit pairwise reachability, shortest paths, centrality rank, record provenance, or analyst readability. The separate current-source UI evidence covers a 10k-SCC production canvas and a 100k-entity / 1m-link quotient canvas. Clinton-corpus semantics and native desktop presentation remain unverified in this session.
