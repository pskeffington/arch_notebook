# Dense topology overview backbone — 2026-12-16

**Task / owner:** Reduce dense quotient edge clutter using an explicit graph-theoretic overview / Codex  
**Baseline:** `8441ed27604e7e7ebdc58070b14b7795a08882b2` on `codex/ui-00-chart-nested-conditions`  
**Scope:** Keep node contraction and complete aggregate accounting intact while drawing a readable structural edge summary and offering an all-ties view.

## Change

The graph view already aggregates each pair of displayed groups to one directed edge, weighted by distinct source entity pairs. The native 100k-entity / 1m-record example still became visually dense because every external aggregate edge (up to the 240-edge rendering budget) was painted at overview scale.

When the visible aggregate graph has more than 1.5 edges per node, the default overview now draws a **maximum spanning forest on the undirected projection**, weighted by distinct endpoint-pair count. It also retains every edge certified as a member of a two-edge quotient cut. Sparse graphs continue to show all their aggregate edges. The `Show all ties` / `Show backbone` control lets analysts switch views; arrows and weights remain on displayed ties, and every aggregate edge remains reachable in all-ties mode. The existing 240-edge paging path remains available for larger quotient views. Since a maximum spanning forest contains each vertex's strongest unique-weight incident edge, a proxy node retains its strongest distinct-pair contact; other proxy ties may be omitted from the summary.

This provides an undirected connectivity and maximum-bottleneck summary. It does **not** preserve directed reachability, every cycle, arbitrary cuts, shortest paths, or centrality. The all-ties view is required for complete directional inspection. It is a visual overview reduction, not a formal directed graph sparsifier.

## Verification

| Check | Result |
|---|---|
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_quotient_overview_uses_maximum_spanning_forest_and_keeps_cut_ties -- --nocapture` | **PASS**, debug and release; dense K6 chooses the maximum-weight spanning tree by distinct pairs and retains every node's strongest incident tie; sparse input keeps every tie; two dense K4 modules joined by a certified two-edge cut retain both cut ties in addition to their spanning forest. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_quotient_canvas_switches_between_backbone_and_all_ties -- --nocapture` | **PASS**, debug and release; the headless canvas paints 9 of 45 K10 ties in backbone mode, an actual click on `Show all ties` switches the mode, and the canvas paints all 45 ties. The toolbar then offers `Show backbone`. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_chart_paints_community_quotient_edges_instead_of_sampled_routes -- --nocapture` | **PASS**, debug and release. |
| Final-source optimized `tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links` | **PASS**, 100,000 entities / 1,000,000 source links / 10,000 communities. A dense 24-neighbor band produces 112 screen nodes and 183 complete aggregate ties; the actual headless canvas paints 111 maximum-spanning-forest/cut ties, and `Show all ties` paints all 183. Maximum preparation frame 5.704 ms; maximum warmed frame 2.339 ms. A separate forced 10k-ring contraction yields 3 nodes / 3 edges and conserves all endpoint pairs, records, and cut-member counts. The initial ring-only warm check sampled before its asynchronous overview cache completed; the corrected current-source test waits for that cache and, in three optimized runs, matched all 113 selected edges to 113 rendered segments. See [the current-source paint recheck](CURRENT-100K-QUOTIENT-PAINT-RECHECK-20261216.md). |
| Native display | **BLOCKED for post-change interaction evidence.** A rebuilt release app opened the synthetic 100k/1m fixture and was captured before starting topology analysis. `import` could capture the window, but `xdotool` subsequently failed to connect to `:0`; a fresh `xdpyinfo` and `xdotool` probe still cannot open the display, so this run did not verify the new toggle or backbone rendering in a post-change native frame. |
| Clinton corpus | **NOT RUN.** The source corpus and case file are not available in the current mounted filesystem; see the source availability recheck. |

The K6 selector regression verifies strongest incident distinct-pair ties and certified-cut retention. The K10 and 100k/1m rendered-canvas tests directly count selected graph-edge segments before and after the all-ties action. The release 100k/1m measurements are headless CPU timings, not native GPU/compositor evidence. The reduction does not preserve directed reachability.

## Handoff

- **Changed paths:** `src/main.rs`, this evidence note, and the README evidence index.
- **Status:** debug and optimized graph-theoretic selection regression **PASS**; debug and optimized headless canvas render/click toggle **PASS**; 100k/1m dense-band rendered-backbone and all-ties counts **PASS**; 100k/1m ring compression conservation **PASS**; final-source native click-through **NOT VERIFIED**; Clinton run **NOT RUN**.
- **Next action:** rerun native 100k/1m topology rendering with working pointer input, inspect backbone and all-ties toggle, then repeat on the Clinton case when its source is mounted.
