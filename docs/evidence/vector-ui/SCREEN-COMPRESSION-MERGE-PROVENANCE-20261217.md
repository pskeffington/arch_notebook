# Per-node graph-theory merge provenance — 2026-12-17

## Handoff

- **Task / owner:** expose the graph-theory basis of each screen-compressed node in hover details / Codex.
- **Baseline:** local source `480c2d63ad9ac7b6d222dad0bf33fb325da278c3` on `codex/ui-00-chart-nested-conditions`.
- **Changed paths:** `src/main.rs`, this report, and its raw interaction log.
- **Scope:** track accepted directed-modularity adjacency contractions and their cumulative ΔQ per quotient root; display those values separately from exact directed-role folds; exercise the actual headless canvas-hover path at large scale.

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
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::production_quotient_overview_condenses_one_way_sccs_and_discloses_mixed_groups -- --ignored --exact --nocapture --test-threads=1` | **PASS**, debug 10k-SCC / 100k-arc production canvas interaction. Bounded chart shows 4 nodes, strict chart 10,000 nodes with 9,999 reachability-backbone edges, and zoomed viewport 2,180 / 10,000 nodes. Actual canvas hover reports both reachability aggregation and per-node accepted merge provenance. Log SHA-256: `5704525006b76ab4ed655f3b11058b78ba0ec0d01fbd3fae381ecb3121ba61ef`. |
| `git diff --check` | **PASS** on the implementation and final documentation patch. |

Raw logs: [focused screen tests](SCREEN-COMPRESSION-PROVENANCE-FOCUSED-DEBUG-20261217.log), [full suite](SCREEN-COMPRESSION-PROVENANCE-FULL-DEBUG-20261217.log), [optimized 100k/1m graph stress](SCREEN-COMPRESSION-PROVENANCE-100K-1M-RELEASE-20261217.log), and [10k/100k actual canvas hover](SCREEN-COMPRESSION-PROVENANCE-10K-100K-HOVER-DEBUG-20261217.log).

## Limits / next work

The visible Q step history does not imply that quotient paths or centrality are preserved. The application continues to report its separate reachability/hop audit and scope-level screen ΔQ. The actual headless canvas hover is verified, but native desktop pointer/readability acceptance and Clinton-corpus rank retention remain **NOT VERIFIED** because display interaction and the retained corpus/share are unavailable in this session.
