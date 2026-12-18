# Per-node graph-theory merge provenance — 2026-12-17

## Handoff

- **Task / owner:** expose the graph-theory basis of each screen-compressed node in hover details / Codex.
- **Baseline:** local source `a8c65dfcfe87856ef4e0238a94ad8304d207879f` on `codex/ui-00-chart-nested-conditions`.
- **Changed path:** `src/main.rs`.
- **Scope:** track accepted directed-modularity adjacency contractions and their cumulative ΔQ per quotient root; display those values separately from exact directed-role folds.

## Behavior

Screen-node hover now distinguishes:

- exact directed-role-equivalent quotient vertices represented;
- accepted connected directed-modularity adjacency merge steps;
- cumulative ΔQ from those accepted steps;
- final screen-partition modularity ΔQ, which remains the net comparison for the complete visible grouping.

For each accepted merge at total directed arc weight `M`, the accumulated per-node contribution is

`ΔQ = (cross_arcs / M) - ((out_i × in_j + out_j × in_i) / M²)`.

The implementation accumulates the live merge gain divided by `M`, after all prior contractions in that merge sequence. Merged roots carry the sum of their prior contributions plus the new merge's contribution. Exact role-equivalence folds add **zero** to this adjacency-merge count and ΔQ; they can still change the final screen-partition Q, which is why both readouts stay separate. The displayed per-node ΔQ rounds to three decimals. It is a history of accepted ordinary merges for this node, not a centrality, path-preservation, or attribution claim.

## Verification

| Check | Result |
|---|---|
| `cargo fmt --all` | **PASS** |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` | **PASS**, 17 existing dead-code warnings. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --locked --offline` | **PASS**, 17 existing dead-code warnings. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline` | **PASS**, 17 existing dead-code warnings. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline screen_ -- --test-threads=1` | **PASS**, 43 passed / 0 failed / 1 ignored; includes the production proxy-anchor hover assertion, merge-ΔQ partition oracle, and reachability/modularity regression set. Log SHA-256: `66a037a470feee5ecf2e5f470ac568551a0697f5034588f24e56c722bbc3fb81`. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline -- --test-threads=1` | **PASS**, 336 passed / 0 failed / 26 ignored, 262.13 seconds. Log SHA-256: `2a754eab96dd8ade9c5763b6b977a0ff2f0b44c3c72989897ae889ef9d09cb0c`. |
| Optimized `tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links` | **PASS**, 100k entities / 1m links / 10k communities; 46 visible nodes and all 47 selected quotient edges rendered. Forced 10k-group contraction conserved 99,980 endpoint pairs, 49,999,996 records, and 9,998 cut members; max preparation frame 5.518 ms, warmed frame 1.379 ms. Log SHA-256: `8e5a7ff7395ee7fd6bebff17476773bb3da5301c6f0745b82061b96b23802e26`. |
| `git diff --check` | **PASS** on the implementation and final documentation patch. |

Raw logs: [focused screen tests](SCREEN-COMPRESSION-PROVENANCE-FOCUSED-DEBUG-20261217.log), [full suite](SCREEN-COMPRESSION-PROVENANCE-FULL-DEBUG-20261217.log), and [optimized 100k/1m graph stress](SCREEN-COMPRESSION-PROVENANCE-100K-1M-RELEASE-20261217.log).

## Limits / next work

The visible Q step history does not imply that quotient paths or centrality are preserved. The application continues to report its separate reachability/hop audit and scope-level screen ΔQ. Clinton-corpus rank retention and native desktop hover readability remain **NOT VERIFIED** because the retained corpus/share and usable native interaction evidence are unavailable in this checkout.
