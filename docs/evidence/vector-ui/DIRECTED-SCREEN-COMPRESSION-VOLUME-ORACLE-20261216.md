# Directed screen-compression volume oracle — 2026-12-16

**Task / owner:** Validate directed graph volume accounting through screen contraction / Codex
**Baseline:** `fbe9f18ceef17139e8c2d908498b87e0eca2d582`
**Scope:** Exhaustively compare the compression helper's incremental component and internal volume state with an independent calculation over every directed simple graph through four vertices.

## Oracle

The regression enumerates all 4,096 subsets of the 12 possible non-self directed arcs on four vertices. For every graph, it runs screen compression, canonicalizes the resulting component roots, and recomputes expected quantities directly from the original arcs:

- component volume is the sum of source-arc in-strength and out-strength for all member vertices;
- internal volume is twice the directed arc weight whose endpoints contract to the same component;
- total component volume equals total source graph degree volume.

The oracle asserts each live root's component and internal volume, requires absorbed non-root entries to be zero, and verifies total volume conservation. This exercises the quantities used by directed modularity and symmetrized conductance, beyond the existing large fixture's endpoint-pair and record-count conservation checks.

## Verification

| Command / check | Result |
|---|---|
| `cargo fmt --all` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::directed_screen_compression_matches_volume_oracle_for_all_four_vertex_digraphs -- --exact --nocapture --test-threads=1` | **PASS**, 1 passed, 0 failed; all 4,096 digraphs checked (0.08 s on first run; 0.03 s on warm rerun) |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` | **PASS**, full 325-test suite: 300 passed, 0 failed, 25 ignored, 32.65 s |

These are synthetic graph checks. They prove internal graph-volume accounting for the tested directed simple graphs; they do not establish node-compression reachability preservation across SCC boundaries, native GPU rendering, or behavior on the Clinton email corpus.

## Status

**PASS** for exhaustive four-vertex directed volume accounting and the complete optimized test suite. **OPEN** for large named-corpus validation and native visual/GPU acceptance.

**Changed paths:** `src/main.rs`, `README.md`, this report.
