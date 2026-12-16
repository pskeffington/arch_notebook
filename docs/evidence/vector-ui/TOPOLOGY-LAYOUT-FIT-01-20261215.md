# Topology hierarchy layout fit

**Result: PASS for source, unit, and synthetic scale checks. Native visual and Clinton-corpus validation remain unverified.**

## Change

At baseline `7611fa363c5fd676885ca98222fb0eaa0ac69eb6`, each force-directed quotient level was normalized around its center but could occupy only a small central area. Added `fit_quotient_layout_to_viewport`, which scales each non-singleton level uniformly to 84% of normalized canvas span (8% margin on each side), preserving aspect ratio. Singletons are centered. The finer level is subsequently nested under its parent anchors as before. The chart action now reads “Build topology graph”; the dense entity overview states that its spatial marks are condensed and points to the topology graph for group links.

This is a presentation/layout refinement. It does not alter the detected partition, quotient edges, edge weights, bridge/cut metrics, or the meaning of a group. The grouping remains the existing deterministic directed-modularity local-move heuristic, and the screen coarsener remains governed by directed modularity, protected cut structure, and conductance.

## Evidence

| Check | Command/result |
|---|---|
| Full debug suite | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline --bin arch-notebook` — exit 0; 285 passed, 0 failed, 22 ignored; 95.58 s. |
| Formatting and whitespace | `cargo fmt --all -- --check && git diff --check` — exit 0. |
| Dense parent canvas fit | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline --bin arch-notebook dense_parent_quotient_layout_uses_the_available_graph_canvas -- --nocapture` — exit 0; 8 parent groups, normalized span 0.720. |
| Production hierarchy stress | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline --bin arch-notebook community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --nocapture` — exit 0; 100k entities, 1m links, 50k base groups → 8 parent groups, 100k entities conserved, 19 quotient edges; normalized coarsest span 0.720; quotient frame 11.671 ms cold / 4.049 ms warm; peak worker RSS 1,434,532 KiB; 21.56 s. |

All measurements are synthetic, release-profile CPU/headless tests. They do not establish GPU rendering performance or visual legibility in the native window. The corpus-specific Clinton tests were not run because the original corpus was unavailable locally; no alternate document was treated as a substitute. Native visual validation remains open because this session could not access the desktop display.

## Changed paths

- `src/main.rs`
- `README.md`
- `docs/evidence/vector-ui/TOPOLOGY-LAYOUT-FIT-01-20261215.md`

## Next action

When the research share and native display are available, run the original Clinton corpus and inspect the overview → topology graph → parent drilldown flow. Confirm that boundary links, proxies, bridges, and group labels remain legible at each level. Revisit the layout based on that visual evidence.
