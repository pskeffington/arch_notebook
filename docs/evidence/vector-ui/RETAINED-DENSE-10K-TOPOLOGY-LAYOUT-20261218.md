# Retained dense 10k topology layout replay — 2026-12-18

**Task / owner:** Resume large-import graph readability QA and integrate graph structure with screen layout / Codex
**Baseline:** `e3f331ae2b47b5a37e9abb1f62766eaafd3ea7b8` (`codex/screen-centrality-rank-retention-20261217`)
**Input:** `/home/sysadmin/.cache/arch-notebook-dense-10k.case.json`, retained fictional UI workload, 10,000 entities / 100,000 relationships. SHA-256 `8f7127eee91ab5ea912e0865755202f3b05b35d0347012774c056ddd948318a8`.
**Scope:** Read-only replay of production community analysis and headless chart rendering, with current worktree changes to topology layout. The case is synthetic and is not the Clinton corpus.

## Compression applied to nodes

The chart uses successive graph reductions, rather than embedding-distance clustering:

1. **Source graph to hierarchy quotient:** entity communities are aggregated into hierarchy vertices. Directed arcs and distinct endpoint-pair weights are retained between quotient vertices; internal ties are counted on their represented node.
2. **Hierarchy selection:** zoom selects a coarser or finer graph partition. Auto-LOD prefers the coarsest level that still contains a non-tile weak component when such a component exists; this avoids opening a large connected case as component tiles with no visible ties. The UI shows the selected hierarchy level and represented group counts.
3. **Screen contraction:** viewport candidates are contracted only under the graph-aware rules documented in `docs/notebook-workflows.md` and `docs/roadmaps/vector-community-exploration-roadmap.md`: adjacency, directed modularity gain, conductance, and structural guardrails. Exact weighted in/out contact-profile twins can be folded without inventing an edge.
4. **Display edge reduction/paging:** selected interaction ties have a bounded detail budget. On an incomplete page, the overview graph uses a complete hierarchy-summary scaffold: distinct-pair weighted spanning forest plus certified two-edge-cut ties. The canvas labels it as a weak-connectivity overview and states that it does not guarantee directed reachability. The detail page remains separately navigable. Compression accounting distinguishes hierarchy-internal, screen-folded, and selected visible external ties.
5. **Graph-derived placement:** for large screen quotients, weighted contacts drive a deterministic force layout. Weak components are placed in separate deterministic slice-and-dice regions whose areas are proportional to quotient volume (`|V| + Σ degree`, with degree counting distinct adjacent quotient nodes). Marker collision resolution is constrained to each component region and checks all placed markers. This visual packing does not claim directed separation or reachability.

Graph theory therefore governs the quotient partition, edge weights, connectivity, and layout. The readouts disclose scope and distortion; screen compression still does not promise preservation of shortest paths, betweenness, or other centrality.

## Replay results — baseline before centrality and tile follow-ups

Production analysis on this input produced 5,000 base groups and hierarchy levels `[5000, 2215, 1300, 900]`.

| View | Groups | Screen nodes | Visible external edges | Notes |
|---|---:|---:|---:|---|
| Coarse candidate level 3/4 | 1,300 | 28 | 0 | Component-tile-only overview; correctly skipped by the revised auto-LOD rule. |
| Auto-selected level 2/4 | 2,215 | 576 | 63 detail-page ties | Complete source summaries contain 526 quotient pairs; all 526 are marked certified two-edge-cut ties and retained in the overview scaffold. |

At auto-selected level 2/4, the complete source-summary scaffold contains 526 ties, equal to the 526 quotient pairs. All 526 have the certified two-edge-cut flag, so none can be omitted by the current structural-preservation rule. The scaffold has **165 weakly connected components** (largest size 5, 50 singletons). After quotient-volume placement, across the 63 currently visible detail ties, geometric proper crossings changed from **506 before layout** to **1 after layout**. Across the full overview scaffold, crossings changed from **24,717** to **73**. Median nearest-node distance changed from **10.817 px** to **14.411 px** after collision clearance. The layout expanded occupied area from `367857.1 px²` to `702585.4 px²`.

## Proxy-anchor retention follow-up

Screen compression now keeps the top proxy in each screen cell and up to four globally highest-ranked visible proxy representatives as standalone nodes. Each of those global anchors retains its source entity identity and source-graph betweenness for hover inspection. The `dense_screen_compression_keeps_top_ranked_proxy_anchors_explicit` regression puts two ranked proxies in one screen cell and verifies the second proxy is not folded into adjacent groups.

The production overview portion of `tests::clinton_scale_dense_quotient_compresses_clusters_and_preserves_boundaries` uses a **generated synthetic fixture**, not the real Clinton corpus. It has 2,813 vertices and 6,173 records. It rendered 18 graph nodes, represented 2,091 proxy entities, retained all seven quotient bridges, and verified four distinct top-ranked proxy representatives remain visible with their own source IDs. The companion compression audit reported 40 nodes, group-rank Spearman ρ `0.819481`, and top-four rank retention `4/4`. These results show anchor visibility and rank behavior separately; they do not prove centrality preservation on a real corpus.

The retained 10k synthetic layout case has no proxy representatives. Its `CENTRALITY RANK` result remains ρ `-0.072`, top-four retention `0/4`; the global proxy-anchor rule was not exercised by that case. A fresh real Clinton email corpus replay remains **NOT VERIFIED**.

## Directed-betweenness anchor follow-up

Hierarchy analysis now computes sampled directed betweenness ranks off the render path. Screen compression protects the four highest non-zero ranked hierarchy vertices, including against the small weak-component tile summary. They remain separate blue-ringed nodes and their source rank is available on hover. The 2,813-vertex generated synthetic Clinton-scale production fixture passed with four distinct brokerage anchors visible.

This is an identity/visibility safeguard, not centrality-score preservation. Before component-tile refinement, the retained 10k replay reported ρ `-0.072` and screen-quotient top-four overlap `0/4` because contraction changes shortest-path brokerage values even when source leaders remain visible. The component-tile follow-up below updates the current UI result.

## Weak-component tile fidelity follow-up

Large-overview component summaries now keep each eligible linked weak component in its own tile instead of combining unrelated linked components in one node. Visible isolates, which have no internal path structure or ties, may share a count tile. A 1,300-vertex regression with 98 two-node components and 1,104 isolates now renders 99 nodes: 98 distinct linked-component tiles plus one isolate tile; there are still zero external edges. It checks that both endpoints of a linked component map to the same tile, different linked components map to different tiles, and the isolate tile reports its exact component count in hover details.

On the retained 10k synthetic replay, the production UI default changed from 576 to 812 nodes. Its displayed centrality diagnostic changed from ρ `-0.072` to `+0.066`, but top-four overlap remains `0/4`; this is a small improvement, not a retention pass. It still has 526 overview scaffold edges, all certified cut ties. Detail-page crossings changed 507 → 2, full scaffold crossings 23,804 → 92, and median nearest-node spacing changed 12.000 px → 15.004 px. An isolated 1468 × 952 viewport sweep produced 4,365 / 787 / 401 / 1 nodes across the four levels; the first two linked levels reported ρ `-0.016` and `-0.024`, while the coarser levels were `n/a` (no signal) and `n/a` (too few nodes). UI and isolated viewport counts differ because the native UI canvas is smaller and viewport-clipped.

The linked-component tile replay generated comparison images: [before](artifacts/RETAINED-10K-COMPONENT-TILES-BEFORE-20261218.png) and [after](artifacts/RETAINED-10K-COMPONENT-TILES-AFTER-20261218.png). Both are unlabeled synthetic topology previews used to inspect component separation; they are not a native desktop screenshot. SHA-256: before `46e439edc7e443e203ea8e0194b74be47128b8b8c35e3ff68a0de522ebcd9078`, after `85c66dcaeddaf876ac5a6b88eca355c42c90f351d6e702d04403872c7e0a1d9a`.

## Twelve-node component-tile experiment (rejected)

Increasing the component-tile limit from 4 to 12 hierarchy vertices reduced the retained UI overview to 417 nodes and 20 ties, but collapsed most 2–5 vertex connected motifs into single marks. The rasterized preview became more matrix-like and hid the internal contact structure that analysts need. This setting was reverted. The test also exposed that the initial LOD could choose a level with zero visible ties after component tiling; the initial-zoom rule now requires a linked component of at least three hierarchy vertices whenever such a level exists.

The rejected 12-node result had 0 reachability disagreements across 173,472 compared ordered node pairs and matched minimum hops for all 80 compared reachable pairs. Despite those path checks and a lower node count, its visual result was not acceptable. Comparison images: [before](artifacts/RETAINED-10K-COMPONENT-TILES-12-BEFORE-20261218.png), [after](artifacts/RETAINED-10K-COMPONENT-TILES-12-AFTER-20261218.png). They are synthetic render previews, not native desktop screenshots. SHA-256: before `a7781feee2fac9a6ef91d60a7c7c5111e96027c98486ec8d8134e3b528cd877b`, after `7b46dbeb10fff42cdd09c12c352a0583ee2afd7e376b6b0062e3c56fad2e3147`.

## Four-node tiles with topology-preserving initial LOD

The linked-component tile limit is back at four hierarchy vertices, so 5-node motifs in this case stay expanded. Initial auto-LOD skips hierarchy levels that would tile all linked components and leave no visible quotient ties. The retained 10k replay reports largest weak-component sizes `[10, 5, 2, 1]` and opens at level 2/4. The native-sized UI frame shows **812 nodes, 63 detail ties, and a 526-edge weak-connectivity scaffold**; all scaffold edges are certified cut ties. Across the four levels the standalone 1468 × 952 viewport renders 4,365 / 787 / 401 / 1 nodes. The first two levels retain 238 / 62 ties and have rank ρ `-0.016` / `-0.024` with top-four overlap `0/4`.

The current UI audit reports 0 overstated and 0 understated reachability pairs across 658,532 compared ordered pairs. Its displayed 63-edge detail page has 118 shortened pairs among 1,922 compared reachable pairs (maximum 2 hops); portal-route audit exceeds its work budget. Centrality rank remains **FAIL** at ρ `+0.066`, top-four `0/4`. On the 63 detail ties, layout reduces proper crossings 507 → 2 and increases median nearest-node distance 12.000 → 15.004 px. Across the full 526-edge scaffold, crossings fall 23,804 → 92. The rasterized view shows connected motifs more clearly than the rejected 12-node tile setting, but 812 nodes and the isolate grid still do not pass analyst readability.

The before/after previews are [before](artifacts/RETAINED-10K-COMPONENT-TILES-BEFORE-20261218.png) and [after](artifacts/RETAINED-10K-COMPONENT-TILES-AFTER-20261218.png), synthetic render previews rather than native desktop screenshots. SHA-256: before `46e439edc7e443e203ea8e0194b74be47128b8b8c35e3ff68a0de522ebcd9078`, after `85c66dcaeddaf876ac5a6b88eca355c42c90f351d6e702d04403872c7e0a1d9a`.

## Structure-ordered component regions

Disconnected component regions are now ordered using complete quotient metrics rather than vertex/root order: components with visible proxy or betweenness anchors come first, followed by quotient volume (component vertices plus distinct neighboring quotient nodes), degree volume, component size, then a stable root tie-break. Region area remains proportional to quotient volume. This affects only component placement; it does not change node membership, edge selection, reachability, or centrality.

The deterministic layout regression places a 128-node cycle before a 128-node path even though the cycle has higher vertex IDs, verifying that structure rather than input order controls region priority. On the retained 10k replay, topology results are unchanged: level 2/4, 812 nodes, 63 detail ties, 526 scaffold ties, ρ `+0.066`, and top-four overlap `0/4`. Detail crossings improve 2 → 1; scaffold crossings change 92 → 98, and median spacing changes 15.004 → 14.782 px. Raster inspection shows connected motifs grouped more coherently ahead of the isolate count region, but the many remaining isolated marks still read as a matrix. This is an incremental layout improvement, not a readability pass. Preview: [structure-ordered layout](artifacts/RETAINED-10K-COMPONENT-STRUCTURE-ORDER-AFTER-20261218.png). It is a synthetic render preview, not a native desktop screenshot. SHA-256: `3a8bfe472d82d85f249b497e95ad897ec4da80366072bf5d15b28c0c75da755f`.

### Compression breakdown diagnostic

The retained-case replay now reports what remains after graph-aware compression rather than only the total node count. At level 2/4, 2,215 hierarchy vertices become 812 screen nodes: 334 nodes represent multiple hierarchy vertices, 286 are disconnected-component tiles, and 478 remain one-to-one. Four visible nodes carry protected betweenness anchors; the source hierarchy has 131 non-zero betweenness ranks, while this fixture has no proxy representatives. The 526-edge overview scaffold consists entirely of certified two-edge-cut ties, so additional edge reduction would discard the only current connectivity-preserving scaffold. This shows that the present readability ceiling comes from node aggregation and component presentation, not from edge pagination alone. At level 3/4, component tiling yields 401 nodes but zero inter-node ties, which is why the initial LOD skips that view.

The focused diagnostic replay passed: `ARCH_NOTEBOOK_TOPOLOGY_LAYOUT_CASE=/home/sysadmin/.cache/arch-notebook-dense-10k.case.json ARCH_NOTEBOOK_TOPOLOGY_LAYOUT_ARTIFACT_DIR=/tmp/arch-notebook-compression-diagnostic CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_screen_layout_replays_retained_10k_case_and_measures_crossings -- --ignored --exact --nocapture --test-threads=1` → exit 0, `1 passed; 0 failed; 373 filtered out; finished in 20.58s`. It printed `represented_hierarchy_vertices=2215 multi_vertex_nodes=334 component_tiles=286 proxy_anchor_nodes=0 betweenness_anchor_nodes=4 articulation_nodes=0 rank_protected_hierarchy_vertices=131 quotient_nodes_still_separate=478`.

## Repeated directed graphlet overview

Large overviews with a finer hierarchy level now group eligible weak components of up to four vertices by canonical isomorphism of their weighted directed adjacency matrix. Relabelings of a motif share a count tile; one-way and reciprocal dyads stay in separate motif classes. Component-level anchors remain explicit, component members still map back to their source groups, and focusing a group disables motif aggregation so the component can be inspected. These are disconnected-component summary tiles: they add no cross-component tie, do not assert connectivity between motif instances, and the reachability label and hover text disclose that distinction. The one-level fallback keeps the previous individual linked-component tiles because it has no finer graph level for drill-down.

The retained 10k replay now compresses the selected 2,215-vertex level from 812 to **528 rendered nodes**. The 286 per-component summary nodes reduce to two repeated-motif tiles (one isolate motif and one directed-dyad motif); the 526-edge weak-connectivity scaffold and 63 detail ties remain. The coarser 1,300-vertex level condenses to two motif tiles with no external ties and continues to be skipped at initial zoom. On the selected level, scaffold crossings fall 23,440 → 91, detail-page crossings 536 → 2, and median spacing grows 10.817 → 12.625 px. The displayed rank audit remains **FAIL**: ρ `-0.022`, top-four `0/4`; visible-induced modularity also falls (`Q +0.608`, `ΔQ -0.297`). Path comparison between displayed nodes shows no reachability disagreement, while 118/1,922 compared directed path pairs are shortened by up to two hops. The raster preview still has a regular placement of many disconnected structures, so this is node-count reduction with clearer motif multiplicity, not an analyst-readability pass.

The exact-motif regression passed: 100 one-way dyads with reversed vertex/storage order, 100 reciprocal dyads, and 300 isolates became three distinct motif tiles; counts, canonical directed arcs, source-vertex accounting, disconnectedness disclosure, and focused drill-down were verified. Command: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::repeated_component_graphlets_group_isomorphic_directed_motifs_and_drill_down -- --exact --nocapture` → exit 0, `1 passed; 0 failed; 374 filtered out`.

The retained 10k replay passed: `ARCH_NOTEBOOK_TOPOLOGY_LAYOUT_CASE=/home/sysadmin/.cache/arch-notebook-dense-10k.case.json ARCH_NOTEBOOK_TOPOLOGY_LAYOUT_ARTIFACT_DIR=/tmp/arch-notebook-motif-after CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_screen_layout_replays_retained_10k_case_and_measures_crossings -- --ignored --exact --nocapture --test-threads=1` → exit 0, `1 passed; 0 failed; 374 filtered out; finished in 13.30s`. The headless synthetic preview is [here](artifacts/RETAINED-10K-DIRECTED-MOTIF-GROUPING-AFTER-20261218.png), SHA-256 `0e18302cd17f79ed697047fae30ddf544cc6cfcb2b388df5b6e3d85d1fc0545d`; it is not a native desktop screenshot.

After the UI legend and compression-help assertions were updated, the complete offline suite passed: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` → exit 0, `348 passed; 0 failed; 27 ignored; 0 measured; 0 filtered out; finished in 100.63s`. `cargo fmt --all -- --check` and `git diff --check` exited 0. `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` exited 0 and emitted 18 existing dead-code warnings; no new compiler warning was reported for motif grouping.

The opt-in 100k entity / 1m link production worker stress also passed. It prepared two hierarchy levels (`[50000, 8]`), rendered the bounded quotient at 8 nodes / 19 edges while representing all 100,000 entities and proxies, and reported a cold quotient frame of 31.626 ms and warmed frame of 8.964 ms. The test took 287.92 s and peak RSS was 1,429,528 KiB; these are material deployment costs. The case is generated test data, not the Clinton corpus.

### Centrality audit across hierarchy levels

The retained 10k synthetic replay now measures the same standalone 1468 × 952 canvas rectangle at each hierarchy level. These node counts differ from the full UI canvas, which loses space to its surrounding panels; the controlled rectangle is used to compare the rank audit consistently across levels. The two tie-bearing views have poor compression rank agreement; the two coarsest views have no ties and no non-zero betweenness signal:

| Level | Hierarchy vertices | Screen nodes | Screen ties | Rank audit |
|---|---:|---:|---:|---|
| 1/4 | 5,000 | 4,365 | 238 | ρ `-0.016`, top four `0/4` |
| 2/4 | 2,215 | 787 | 62 | ρ `-0.024`, top four `0/4` |
| 3/4 | 1,300 | 401 | 0 | `n/a · no varying betweenness` |
| 4/4 | 900 | 1 | 0 | `n/a · fewer than 4 groups` |

The no-signal classification fixes a false-perfect result: previously, all-zero scores in an edgeless view could compare as ρ `1.000` and top-four `4/4`. The production default still chooses a tie-bearing level; this audit fix does not repair rank distortion on meaningful views.

Reproduction command, exit 0:

```sh
ARCH_NOTEBOOK_TOPOLOGY_LAYOUT_CASE=/home/sysadmin/.cache/arch-notebook-dense-10k.case.json \
ARCH_NOTEBOOK_TOPOLOGY_LAYOUT_ARTIFACT_DIR=/tmp/arch-notebook-component-threshold-4-redo \
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
cargo test --locked --offline \
  dense_screen_layout_replays_retained_10k_case_and_measures_crossings \
  -- --ignored --nocapture
```

**Acceptance:**

- **PASS:** incomplete edge pages are no longer used as if they define full connectivity; the full scaffold is built from hierarchy summaries and rendered with a clear directed-reachability limitation.
- **PASS:** auto-LOD skips tile-only candidates and opens at level 2/4 with 812 screen nodes, 63 detail ties, and the full 526-tie scaffold.
- **PASS WITH LIMITS:** deterministic topology layout and quotient-volume placement preserve linked-component boundaries; eligible linked components up to 4 hierarchy vertices become separate tiles, while isolates share a count tile. The retained case still has 401 weak components.
- **PASS WITH LIMITS:** component regions are ordered by visible anchors and complete quotient volume, not source vertex order or a paged edge subset. The cycle/path regression and retained replay pass. This changes placement only and does not address centrality retention or the remaining isolate grid.
- **PASS:** current component summaries keep eligible linked weak components in separate tiles and collect visible isolates in one count tile. The 1,300-vertex regression yields 99 nodes (98 linked-component tiles plus one 1,104-isolate tile), with no cross-component edges and distinct node identities for all 98 linked components.
- **PASS WITH LIMITS:** current retained 10k UI replay displays 812 nodes and 63 detail ties; crossings fall 507 → 2 and median spacing is 15.004 px. It reports 0 reachability disagreements on its complete source-summary audit, but 118 detail-page path pairs are shortened and the portal audit exceeds budget.
- **PASS:** the generated Clinton-scale production-overview fixture retains four globally top-ranked visible proxy anchors as separate nodes with their source identities; the two-proxy same-cell regression passes.
- **PASS:** generated Clinton-scale and retained 10k synthetic fixtures retain their highest non-zero sampled directed-betweenness hierarchy vertices as separate blue-ringed nodes. The 100k/1m community-hierarchy worker stress passes at 8 rendered nodes / 19 quotient edges with all entities represented.
- **FAIL:** source-anchor visibility and component-boundary tiles do not yet preserve top brokerage order. The current 10k UI audit reports ρ `+0.066` and `0/4` top-four rank overlap after all four source leaders remain distinct.
- **PASS WITH LIMITS:** 100k/1m stress logged 31.626 ms cold and 8.964 ms warm quotient frames, but took 287.92 s and peaked at 1,429,528 KiB RSS.
- **PASS:** centrality audit now returns `n/a · no varying betweenness` for empty or all-zero views rather than reporting a misleading perfect rank match. The four-level retained 10k sweep records 0/4 top-rank overlap at both tie-bearing levels.
- **FAIL:** rank preservation remains poor on synthetic linked views: the current 10k default reports ρ `+0.066` and `0/4` top-four overlap. The real Clinton corpus remains unverified.
- **PASS WITH LIMITS:** the 63 detail ties have 507 → 2 crossings; all 526 scaffold edges have 23,804 → 92 crossings. The updated SVG was rasterized and visually inspected.
- **FAIL:** the 812-node view still has an isolate grid and excessive visible marks. The rejected 12-node setting showed that hiding small connected motifs is not an acceptable shortcut. Analyst readability is not accepted yet.
- **BLOCKED:** no native GPU/pointer review in this replay; no fresh Clinton corpus run.

This result demonstrates why a connectivity scaffold alone is insufficient. Follow-up should use a graph-theoretic overview selection (for example, meaningful separator / community boundaries and a sparse route-preserving or strength-ranked edge summary) and progressive drill-down, while retaining exact detail access and labeling any reachability guarantees narrowly.

## Evidence and commands

Command, exit code 0:

```sh
cargo fmt --all
git diff --check
ARCH_NOTEBOOK_TOPOLOGY_LAYOUT_CASE=/home/sysadmin/.cache/arch-notebook-dense-10k.case.json \
ARCH_NOTEBOOK_TOPOLOGY_LAYOUT_ARTIFACT_DIR=/tmp/arch-notebook-topology-layout-isolate-tile \
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
cargo test --locked --offline \
  tests::dense_screen_layout_replays_retained_10k_case_and_measures_crossings \
  -- --ignored --exact --nocapture --test-threads=1
```

The opt-in retained-case replay after quotient-volume placement passed (`1 passed; 0 failed; 372 filtered out; finished in 11.48s`). The 165-component regression passed (`1 passed; 0 failed; 372 filtered out; finished in 0.27s`); it verifies a non-overlapping canvas partition, component containment, and area proportionality for unequal weights. The existing 821-node topology/component-separation regression passed previously (`1 passed; 0 failed; 371 filtered out; finished in 0.66s`). These are debug tests, not release benchmarks.

The full offline suite passed after proxy-anchor retention: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` → exit 0, `346 passed; 0 failed; 27 ignored`, finished in `100.78s`. The focused `clinton_scale_dense_quotient_compresses_clusters_and_preserves_boundaries` test passed in `1.61s`, printing the synthetic production overview and four distinct proxy anchors. The focused same-cell proxy test also passed.

After directed-betweenness anchors were added, the complete suite again passed: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` → exit 0, `346 passed; 0 failed; 27 ignored`, finished in `101.51s`. The generated synthetic Clinton-scale quotient test passed and printed `CLINTON_SCALE_BETWEENNESS_ANCHORS ranked_visible=4`. The retained 10k replay passed and printed `RETAINED_DENSE_BETWEENNESS_ANCHORS ranked_visible=4 screen_rank_top_four_retained=0`; this confirms visibility while preserving the `FAIL` status for quotient centrality rank retention. The focused proxy/betweenness ring and hover test passed (`1 passed; 0 failed`). `cargo fmt --all -- --check`, `git diff --check`, and `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` also exited 0.

The opt-in production hierarchy worker stress command `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --nocapture` exited 0 (`1 passed; 0 failed; 372 filtered out; finished in 287.92s`). It printed `elapsed_ms=128011`, `rss_during_worker_max_kib=1429176`, `cold_quotient_frame_ms=31.626`, and `warm_quotient_frame_ms=8.964`. This benchmark creates a generated 100k/1m workload and is not the Clinton corpus.

The no-signal change initially exposed a stale phrase assertion in `topology_compression_help_explains_graph_invariants_and_summary_limits`; the help wording and assertion were aligned. After adding the equal-score / zero-variance guard, the centrality motif matrix and audit-limit tests passed, then the complete offline suite passed: `346 passed; 0 failed; 27 ignored`, exit 0, finished in `103.20s`.

The 100k-entity / 1m-link quotient canvas stress test passed after component tiling: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` → exit 0, `1 passed; 0 failed; 371 filtered out; finished in 46.83s`. It rendered 46 screen nodes and 47 overview edges; bounded dense-overview preparation measured `1.940 ms`, maximum initial preparation frame `30.967 ms`, and maximum warmed frame `8.796 ms`. This is a headless debug CPU stress run, not a GPU/native desktop measurement.

Unlabeled SVG/PNG layout previews were generated in `/tmp/arch-notebook-topology-layout/`. After SVG rasterization, PNG SHA-256 values were:

- Before: `46e439edc7e443e203ea8e0194b74be47128b8b8c35e3ff68a0de522ebcd9078`
- After: `85c66dcaeddaf876ac5a6b88eca355c42c90f351d6e702d04403872c7e0a1d9a`

## Previous handoff (superseded by the five-vertex replay below)

The following follow-up then showed 528 nodes and rank 0/4 at the four-vertex motif limit. The five-vertex result and updated risks are documented below. Earlier replay numbers remain as historical baselines.

After structure-ordered component placement, the focused cycle/path regression passed (`1 passed; 0 failed`) and the retained 10k replay passed (`1 passed; 0 failed; 373 filtered out; finished in 19.53s`). The latest replay reports detail crossings 507 → 1, scaffold crossings 23,804 → 98, and median spacing 12.000 → 14.782 px. `cargo fmt --all -- --check` and `git diff --check` passed. The complete offline suite passed: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` → exit 0, `347 passed; 0 failed; 27 ignored`, finished in 98.30s.

## Initial five-vertex replay before tile-aware audits

The score figures in this initial replay included motif tiles as graph vertices. They are superseded by [the structural audit correction](#structural-audits-exclude-motif-count-tiles) below; the compression and fixture details remain current.

**Task / owner:** Continue large-import graph readability QA; implementation owner `/root`
**Baseline:** `1fa4bf0b501b51833ea3957e2ba3d31f021c35eb` on `codex/screen-centrality-rank-retention-20261217`
**Input:** retained fictional 10k entity / 100k relationship workload, `/home/sysadmin/.cache/arch-notebook-dense-10k.case.json`; this is synthetic, not the Clinton corpus.
**Scope:** extend repeated-component graphlet matching from four to five quotient vertices; record component-structure diagnostics and replay the production overview.

At overview LOD, the matcher canonicalizes each eligible component's complete weighted directed adjacency matrix and groups components only when those matrices are isomorphic under vertex relabeling. The bound is five vertices, so the current brute-force canonicalizer checks at most `5! = 120` relabelings per component. This preserves arc direction and multiplicity, distinguishes different motifs such as a directed five-cycle and that cycle with a chord, and adds no edges between disconnected instances. Components containing selected proxy or betweenness anchors remain explicit. The count tile discloses motif multiplicity and canonical arcs; a finer hierarchy level is required for inspection.

The retained level 2/4 graph has 2,215 hierarchy vertices and 900 weak components: 500 isolates, 285 four-vertex components, and 115 five-vertex components. All 900 are cyclic under the diagnostic's underlying undirected edge count, so tree-specific compression would not fit this workload. With the five-vertex bound, the actual default UI frame displays 23 nodes rather than the prior 528: three motif tiles summarize 500 isolates, 285 four-vertex motifs, and 111 eligible five-vertex motifs. Four five-vertex components remain explicit because they contain protected betweenness anchors. The full displayed quotient has 20 ties and all 20 are available; no edge page is omitted in this frame.

The controlled 1468 × 952 LOD replay produced 21 screen nodes and 18 selected detail ties; the full application frame uses its smaller chart canvas and reports 23 nodes / 20 ties. Reachability and hop comparisons between the displayed groups match, and portal routes report exact hop summaries for the bounded quotient. This result is scoped to the summarized groups and does not make motif interiors visible. Centrality improves but does not pass: the full application frame reports Spearman ρ `-0.050` and top-four retention `2/4`. Visible-induced modularity is `Q +0.591`, with `ΔQ -0.315`. The view still cannot be accepted for analyst centrality interpretation or readability based on these metrics alone.

The focused regression now includes relabeled repeated directed five-cycles and five-cycles with a directed chord. It verifies that each isomorphism class shares one tile, the non-isomorphic classes stay separate, their canonical directed arcs are exposed in hover text, anchors can remain explicit, disconnected components add no ties, and focused inspection returns to source identity. Command: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::repeated_component_graphlets_group_isomorphic_directed_motifs_and_drill_down -- --exact --nocapture` → exit 0 (`1 passed`). The retained replay command and its filtered output are recorded in [the replay log](retained-10k-five-vertex-graphlet-replay-20261218.log) → exit 0 (`1 passed`). Full offline suite: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` → exit 0 (`348 passed; 0 failed; 27 ignored; finished in 101.50s`). `cargo fmt --all -- --check`, `git diff --check`, and `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` also exited 0; the check reports 18 existing dead-code warnings.

**Acceptance:**

- **PASS:** exact directed, weighted isomorphism separates five-vertex cycle and chorded-cycle motifs while recognizing storage relabelings.
- **PASS WITH LIMITS:** the retained synthetic default frame drops from 528 to 23 nodes and keeps protected anchors separate; graphlet tiles intentionally summarize disconnected components and require finer-level inspection.
- **FAIL:** rank retention is only 2/4 and ρ is `-0.050`; visible ΔQ is `-0.315`. These diagnostics do not establish a reliable analyst view.
- **NOT VERIFIED:** Clinton-corpus import/replay, native desktop readability, and GPU rendering.

**Changed paths:** `src/main.rs`, `docs/notebook-workflows.md`, `README.md`, this report, and the captured replay log.

**Next action:** improve connected-component and centrality fidelity without hiding the route structure inside motif tiles; validate on the Clinton corpus and in the native desktop, then rerun the scale and readability gates.

## Structural audits exclude motif count tiles

**Task / owner:** Continue graph-theory integration for large-import overview; implementation owner `/root`
**Baseline:** `99b77ccecf9a5d1afac61de79f3a38c0c13ddf35` on `codex/screen-centrality-rank-retention-20261217`
**Input:** retained fictional 10k entity / 100k relationship workload; not Clinton data.
**Scope:** separate display tile IDs from structural graph-node IDs for graph audits and exact route selection.

The previous replay treated a motif count tile as one vertex in screen modularity, reachability, centrality, and portal-route measurements. That is the wrong graph model: a tile represents multiple disconnected components and has no single vertex identity. The overview now builds a compact structural mapping that excludes disconnected-component count tiles from these audits. Portal paths use structural IDs internally and map each route back to its actual displayed node IDs. Selecting a motif tile for a route returns an explanation that an individual graph node is required. The tile stays visible and its component count and canonical directed motif remain available.

The retained default view still displays 23 items: 20 actual graph nodes and three component-summary tiles (500 isolates, 285 four-vertex motifs, and 111 eligible five-vertex motifs). Structural modularity compares the 20 actual graph nodes and 20 hierarchy vertices represented by them: `SCREEN Q +0.807 · ΔQ +0.000 · 20/2215`. Directed reachability matches across 380 ordered structural-node pairs; 80 reachable pairs have unchanged hop length. Portal routes also report 0 changed hop pairs out of 80. The centrality audit says `n/a · no varying betweenness` for this structural subset rather than assigning a misleading rank score to disconnected motif summaries. At level 1/4, the same correction excludes 500 summary tile nodes from the audit (`4,365` display nodes; `3,865` structural nodes); sampled rank correlation is `+0.041`, but top-four retention remains `0/4`.

The reported zero modularity delta only covers actual graph nodes, not motif tile contents, and it does not prove analyst readability. The level 2 subset is a small collection of directed cycles with no varying betweenness; the centrality result is therefore unavailable, and anchor visibility alone does not guarantee brokerage-order preservation. The synthetic case, not the Clinton corpus, is the evidence source. A current local search found no retained 7,000-email case or requested Clinton release PDF and no SMB/NFS archive mount; the cached `CLINTON-CORPUS-QA-current-232484a.json` is only 2,058 bytes of prior-run summary metadata, not the source case. The Clinton main-QA rerun is therefore still unavailable.

Regressions verify that all-summary views contain zero structural vertices and no portal graph, tile selection is rejected for route queries, and route paths map compact audit nodes back to the correct display nodes around intervening tiles. A five-node directed chain placed between two count tiles retains exact reachability, portal routes, Spearman ρ `1.000`, and top-four retention `4/4`. A second mixed fixture combines two directed diamond branches, a contracted hub/branch pair, a one-way terminal bridge, and count tiles on both sides; its connected graph reports ρ `0.901`, top-four `3/4`, zero reachability disagreements, and an exact three-hop portal route. See [the focused broker/bridge log](STRUCTURAL-TILE-BROKER-FIXTURE-20261218.log). Commands: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::repeated_component_graphlets_group_isomorphic_directed_motifs_and_drill_down -- --exact --nocapture`, `... tests::portal_routes_map_structural_nodes_back_to_display_nodes_around_summary_tiles -- --exact`, `... tests::portal_transfer_summary_preserves_hops_through_a_folded_group -- --exact`, and `... tests::topology_compression_help_explains_graph_invariants_and_summary_limits -- --exact`, and `... tests::structural_audits_exclude_count_tiles_but_preserve_brokerage_on_a_chain -- --exact`, and `... tests::structural_audits_exclude_count_tiles_around_a_contracted_directed_hub_fan -- --exact` → each exit 0 (`1 passed`). The retained production replay is in [the captured log](retained-10k-five-vertex-graphlet-replay-20261218.log) → exit 0 (`1 passed`). Full suite: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` → exit 0 (`351 passed; 0 failed; 27 ignored; finished in 105.96s`); see [raw suite log](FULL-SUITE-STRUCTURAL-MOTIF-AUDIT-20261218.log). `cargo fmt --all -- --check`, `git diff --check`, and `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` exited 0; the check reports 17 dead-code warnings.

**Acceptance:**

- **PASS:** count tiles are excluded from structural modularity, reachability, betweenness, and portal calculations; portal route display IDs remain correct.
- **PASS WITH LIMITS:** on the retained synthetic 10k case, the actual-node subset has ΔQ `+0.000`, matching reachability, and exact 0/80 portal-hop changes.
- **NOT VERIFIED:** analyst readability, non-trivial brokerage rank retention at this LOD, Clinton-corpus QA, and native desktop interaction.

**Changed paths:** `src/main.rs`, `README.md`, this evidence report, `retained-10k-five-vertex-graphlet-replay-20261218.log`, `STRUCTURAL-TILE-BROKER-FIXTURE-20261218.log`, and `FULL-SUITE-STRUCTURAL-MOTIF-AUDIT-20261218.log`.

**Next action:** exercise the same graphlet/count-tile mapping on mixed connected components with non-zero varying betweenness, then compare full-screen ranks, routes, and detail interactions; continue with the Clinton corpus and native graph view when those inputs are available.

## Current 100k / 1m graph-theory compression recheck

**Task / owner:** continue graph-theory integration and large-import topology QA / Codex
**Baseline:** `21b96bc3eb87c645f11cb05b277fadb82eabcf7e` on `codex/screen-centrality-rank-retention-20261217`, plus the uncommitted structural-tile broker fixture and evidence edits in this worktree.
**Input:** deterministic synthetic 100,000-entity / 1,000,000-link stress fixture; not the Clinton corpus.
**Command:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` → **PASS**, exit 0, 1 passed, finished in 4.00 s after a 4m24s initial optimized compile.

The run produced 10,000 hierarchy groups and 47 selected quotient ties; 46 graph nodes fit the viewport and all 47 selected ties were painted. Maximum preparation frame time was 4.923 ms. The screen quotient preserves reachability for all 2,162 compared ordered pairs, but shortens 2,115 comparable shortest-hop distances, by as many as 9,685 hops. The separate portal-route summary reports exact hops for all 2,162 pairs (`Δ 0/2162`). The screen centrality audit reports ρ `+0.135` and top-four retention `2/4`.

**Graph-theory assessment:** compression is governed by directed modularity gain, non-worsening conductance, SCC policy, bridge/cut protections, and exact directed-role equivalence; the overview reports structural Q, reachability, hop distortion, centrality rank, and portal routes. However, the path and centrality audits are diagnostic after contraction. They do not constrain the merge worklist to preserve those quantities. Thus the fast 46-node quotient is a reachability-preserving overview, not a path-distance or broker-ranking-preserving graph. Exact portal summaries can answer bounded route queries, but they do not repair the visual quotient’s misleading hop lengths or weak centrality ranking.

Raw output: [current release recheck log](GRAPH-THEORY-COMPRESSION-RELEASE-RECHECK-20261218.log). **Acceptance:** scale rendering and reachability PASS; path-length fidelity FAIL for direct reading of quotient hops; centrality rank retention FAIL; Clinton corpus and native desktop remain NOT VERIFIED. The next implementation target is to make path/centrality distortion affect contraction acceptance or provide a graph view whose displayed edges carry auditable portal-distance semantics, then rerun the same stress and visual acceptance.

## Betweenness-anchor policy experiment

**Task / owner:** validate whether preserving more source betweenness anchors improves graph-theory fidelity / Codex
**Baseline:** `d75fbb6e3a6eaa07eef6a6ebbe0f37cd89df8af9` on `codex/screen-centrality-rank-retention-20261217`.
**Fixture correction:** the prior 100k stress constructor omitted `hierarchy_betweenness_representative_ranks`, unlike production analysis. It now precomputes those sampled ranks with `hierarchy_directed_betweenness_ranks` and asserts the ranked list contains at least the configured four anchors before rendering. Thus the stress result actually exercises the anchor guard.

The corrected four-anchor run passes mechanically, but reports 50 viewport nodes, centrality ρ `-0.251` and top-four retention `0/4`; 2,804 of 2,862 reachable pairs have shortened quotient hops, with maximum change 9,942. Portal-route summaries remain exact for all 2,862 pairs and maximum preparation frame time is 5.097 ms. Raising the anchor cap from four to 32 was tested and rejected: it produced 79 nodes, ρ `-0.728`, top-four `0/4`, 11,848/11,990 shortened pairs (maximum 9,886), and 7.356 ms maximum preparation. The four-anchor production cap is restored. This experiment shows that keeping source leaders visible alone does not retain their rank in the quotient; adding more anchor nodes increases clutter without fixing rank.

Command: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` → **PASS**, 1 passed, exit 0, 4.18 s test runtime after 4m25s compile. See [anchor experiment evidence](BETWEENNESS-ANCHOR-COMPRESSION-EXPERIMENT-20261218.log). The anchor-count change is **REJECTED**; the test-fixture correction is retained. Direct path and broker-rank fidelity remain **FAIL** on this synthetic topology.

## Matched-source betweenness audit

The rank comparison previously sampled source vertices independently in the source graph and screen quotient. Since a large source graph uses 64 evenly spaced origins while a 50-node screen graph uses all 50 groups, the two ranks included sampling differences as well as compression distortion. `approximate_betweenness_nano_from_sources` now accepts an explicit source list, and the screen audit maps the source graph's sampled origins to screen groups before evaluating quotient betweenness. This makes the comparison use the same origin sample on both graphs. The topology help now describes that method. Centrality ranks remain diagnostics, not a merge constraint.

The corrected release audit on the 100k / 1m synthetic case reports 50 viewport nodes, ρ `-0.492`, top-four `0/4`, and 2,804/2,862 shortened comparable paths (maximum 9,942 hops). Portal-route summaries are exact for all 2,862 audited pairs. Maximum preparation frame is 7.412 ms. The test and command pass, but path-length and broker-rank fidelity remain **FAIL**. Validation: `cargo fmt --all -- --check`, `git diff --check`, and `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` pass (17 existing dead-code warnings); focused screen suite **49 passed / 0 failed / 2 ignored**; full suite **351 passed / 0 failed / 27 ignored**. See [raw full-suite log](GRAPH-THEORY-SAME-PIVOT-CENTRALITY-FULL-SUITE-20261218.log) and [optimized scale log](GRAPH-THEORY-SAME-PIVOT-CENTRALITY-100K-1M-RELEASE-20261218.log). Their SHA-256 values are `4f723d6a9b5ea5ba1d9245a29f21c3ff30f7f870a7e99a1541d0b0cefd773d4b` and `a08c44ce60229d25fe6f6026768d216e6ce1b55fa3fbb52cead5b1f559f86cf7`. These results supersede earlier centrality values in this report that used independent source samples.

The 32-anchor cap was also rerun using this matched-source audit: it produced 79 viewport nodes, ρ `-0.756`, top-four `0/4`, 11,848/11,990 shortened paths (maximum 9,886 hops), and 5.483 ms maximum preparation. The current 4-anchor policy has better rank correlation and a smaller view, though its broker-rank result still fails. The 32-anchor policy is rejected under the corrected measurement; see [matched-source 32-anchor log](BETWEENNESS-ANCHOR-32-MATCHED-SOURCE-20261218.log). The earlier 32-anchor figures in the legacy experiment log used independent source samples and should be treated as historical only.

## Exact route display inside compressed groups

The portal graph already calculates exact internal transfer paths, but the highlighted route previously drew one segment for each displayed group transition and showed only the total source-hop count. The route now separates total hops into hops traversed inside compressed groups and visible ties between groups. A highlighted group displays a small `+Nh` marker for its internal route hops; the route label reports, for example, `3 hops · 1 inside groups + 2 visible ties · 3 groups`. The count is derived from the expanded hierarchy-vertex route, so internal hops and cross-group edges are not double-counted.

The focused portal suite passes **4/4** and verifies per-group hop allocation, the total decomposition, and the badge format. The topology-help regression passes and checks that the interface explains the distinction. Full suite: **351 passed / 0 failed / 27 ignored**. Evidence SHA-256: portal log `19b2b8fcc35cd698e261ce6e3b0e922cd57f80b34dab3267ace8601e99338bb9`; help log `0bb68ef5bfdaab1571e38fd5a66241ba68faca06a2cef9105396b1a5486d7956`; full-suite log `66454961921ed919a1e85e91dafbf66b4bbea0a0cae79b2539e113934529f915`. See [portal route tests](PORTAL-ROUTE-HIDDEN-HOPS-20261218.log), [topology help test](TOPOLOGY-PORTAL-ROUTE-HELP-20261218.log), and [full-suite log](PORTAL-ROUTE-HIDDEN-HOPS-FULL-SUITE-20261218.log).

This makes selected routes easier to interpret without changing the compressed graph. The default quotient still shortens many paths when read as ordinary graph distances; users must select a source and target to see the exact portal route. That direct-path fidelity limitation remains open.

## Portal structure on compressed-node hover

Compressed structural nodes now expose a portal summary in their hover details: the number of boundary vertices, the count of exact directed shortest transfers between portals that stay within the represented group, and the minimum–maximum hop distance for those transfers. Summary tiles have no structural identity and do not receive these values. This makes some of the hidden internal structure inspectable without adding edges or marks to an already dense overview. The summary is descriptive; it does not claim that all internal vertices or paths are rendered.

The folded-chain regression verifies a group with two boundary vertices, one internal directed transfer, and exact hop range `1–1`; it also checks all three values appear in node hover text. `tests::portal_transfer_summary_preserves_hops_through_a_folded_group` → **PASS**, 1 passed. Full offline suite → **PASS**, 351 passed / 0 failed / 27 ignored in 295.72 s. `cargo fmt --all -- --check`, `git diff --check`, `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline`, and `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --locked --offline` all exit 0; check/build emit 17 existing dead-code warnings. The retained real Clinton corpus and native GUI/GPU acceptance were not run. The synthetic 10k diagnostics above remain the relevant scalability evidence, and path-distance plus centrality fidelity still fail their stated goals.

The dedicated release stress test for this source passed on 100,000 entities / 1,000,000 links: 50 nodes, maximum preparation frame 6.047 ms, and exact portal-route hops on all 2,862 compared ordered pairs. It still reports 2,804 shortened quotient paths and betweenness ρ `-0.492`, top-four retention `0/4`, so passing scale/performance does not pass graph readability or centrality fidelity. See [the raw stress log](PORTAL-NODE-SUMMARY-100K-1M-RELEASE-20261218.log), SHA-256 `fb8d1f8fa280a897edbc3095cd7bc1f70bf33b6e1f394480d87ce7dcd7b5495f`.

## Small-component cohort compression and topology layout

Exact-isomorphism-only graphlet grouping left hundreds of unique but small disconnected motifs as separate screen marks. Large overview LOD now groups eligible components of up to five quotient vertices by an exact invariant profile: vertex count, total directed arc weight, reciprocal-pair count, weak cycle rank, and directed SCC count. The members can have different exact topologies; the tile hover and compact `COHORT TILE` legend disclose that. These disconnected-component tiles remain outside the structural Q/reachability/centrality/portal graph, and the finer hierarchy remains available for inspection. No ties are created between distinct disconnected components.

The regression uses two non-isomorphic four-vertex digraphs with the same cohort profile and verifies that they share the cohort key; the production cohort fixture keeps arc direction, reciprocity, cycle rank, SCC count, separate profile classes, count badges, and drill-down. A 1,300-node / 98-tie disconnected-component UI fixture passes with 99 marks, 0 invented external edges, and 0 badge overlaps. The retained fictional 10k case replay passes and reduces the initial view from 812 nodes to 23 (20 graph nodes plus 3 cohort tiles covering 500 isolates, 285 four-vertex components, and 111 five-vertex components). All 20 visible connected-graph ties remain. On the same 1468×952 viewport, crossings drop from 26 to 1, median nearest-node spacing rises from 26.184 px to 93.583 px, and occupied bounds area grows from 143,221 to 644,558 px². Portal-route hops match for all 80 compared reachable pairs; the centrality audit is n/a because this fixture has no varying betweenness on its structural subset. The current graph-only preview is [SVG](artifacts/RETAINED-10K-COMPONENT-COHORT-AFTER-20261218.svg) and [PNG](artifacts/RETAINED-10K-COMPONENT-COHORT-AFTER-20261218.png); it is a headless synthetic render, not a native screenshot. Raw replay output: [log](COMPONENT-COHORT-10K-REPLAY-20261218.log), SHA-256 `ab049960c39e63221b500f44e408286b347acd8278f1360ee9800624cf11038d`.

**Assessment:** synthetic readability improved materially, but this does not establish the same result on the Clinton corpus. The retained corpus is absent in this session. Native display inspection is also **BLOCKED**: the X11 screenshot client cannot connect to `:0`, and launching the app on Wayland returns `NoCompositor`. The fixture has no proxy representatives and its structural centrality audit is n/a, so broker fidelity remains untested here. See [native and corpus status evidence](COMPONENT-COHORT-NATIVE-AND-CLINTON-STATUS-20261218.log), SHA-256 `f8c9c04571b0906af4984339295da99667b17e0eb49b4ec87ed670f86e96efc8`. Continue with a connected proxy-rich scenario and the real corpus when available; do not treat these cohort metrics as Clinton acceptance.

The component-cohort code also passes the optimized 100k-entity / 1m-link quotient stress: 50 visible nodes, maximum preparation frame 5.511 ms, maximum warmed frame 0.767 ms, and exact portal-route hops for 2,862/2,862 reachable pairs. The source-vs-quotient audit still reports 2,804 shortened paths (maximum 9,942 hops) and betweenness ρ `-0.492`, top-four 0/4; these remain **FAIL** for path and broker-rank fidelity. See [release stress log](COMPONENT-COHORT-100K-1M-RELEASE-20261218.log); its final SHA-256 is recorded below.

Validation for this change: `tests::component_cohort_invariants_can_match_nonisomorphic_digraphs`, `tests::small_component_cohorts_group_graph_invariants_and_drill_down`, `tests::large_topology_overview_summarizes_small_components_without_cross_ties`, `tests::topology_compression_help_explains_graph_invariants_and_summary_limits`, `tests::clinton_scale_dense_quotient_compresses_clusters_and_preserves_boundaries`, and `tests::dense_screen_compression_keeps_top_ranked_proxy_anchors_explicit` all pass. Full offline suite: 352 passed / 0 failed / 27 ignored in 296.29 s; see [raw log](COMPONENT-COHORT-FULL-SUITE-20261218.log), SHA-256 `29c9d43a17fbdf777e174743a9dcbbdb214fc01f4a2c3dc07a5ab8737673e8ef`. Formatting, `git diff --check`, offline `cargo check`, and debug/release builds pass; 17 existing dead-code warnings remain. Log SHA-256: release stress `96200e027e613d8b864787ddb1f947de9d8fc083920f915689fb88fcba3acc77`; build evidence `59604b1cc17daba24261c06a9a4c26dac6e0e10f66b656e0ead23479a59f564d`; 10k replay `ab049960c39e63221b500f44e408286b347acd8278f1360ee9800624cf11038d`; native/Clinton status `f8c9c04571b0906af4984339295da99667b17e0eb49b4ec87ed670f86e96efc8`.

## Large-view edge-page selection follow-up

When a compressed view exceeds the aggregate-edge rendering limit, the fallback previously selected a page of source interactions before mapping endpoints to screen nodes. In a large view, most selected ties could then be internal to compressed nodes, leaving only a few external edges on the page. Fallback selection now filters to source interactions whose endpoints map to different screen nodes before applying the page offset and size, and this view-first policy is restricted to views above 5,000 hierarchy groups. Smaller views preserve their existing raw-interaction page accounting.

`tests::dense_external_edge_page_skips_ties_hidden_inside_compressed_nodes` passes and verifies both first-page fill and later-page offset. The three compact graph tests that initially failed under unconditional view-first pagination now pass with the large-view threshold. The initial full-suite attempt recorded 350 passed / 3 failed / 27 ignored; the failures were the compact-page accounting contract, not graph output corruption. After narrowing the behavior, the full offline suite passes **353 / 0 / 27 ignored** in 301.37 s. Offline `cargo check`, formatting, and `git diff --check` pass; the check reports 17 existing dead-code warnings.

The final-patch 100k / 1m headless stress passes, paints all 52 ties in the initial 50-node overview, and takes 55.83 s in debug mode. Its initial 10k-community view reports betweenness ρ `-0.492`, top-four retention `0/4` (**FAIL**). The later 10k-cycle phase is a separate graph: its 10-node folded view preserves portal routes for 90/90 reachable pairs, while ordinary quotient paths shorten for 2,804/2,862 pairs, maximum delta 9,942 (**FAIL**). The two audit results describe different synthetic graphs; neither is Clinton-corpus evidence. The 100k/1m test’s aggregate edge map fits under the rendering limit, so it does **not** exercise the new fallback pagination branch. A new 5,001-node production overview-builder integration forces that fallback and verifies two consecutive 240-edge pages. It exercises the view model; it is not a native-screen inspection. The retained real corpus and native compositor remain unavailable.

The integrated full offline suite now passes **354 / 0 / 27 ignored** in 345.20 s, including the large fallback test. Offline `cargo check` exits 0 with 17 existing dead-code warnings; `cargo fmt --all -- --check` and `git diff --check` pass.

Evidence:

- [Focused page regression](COMPRESSED-EDGE-PAGE-REGRESSION-20261218.log), SHA-256 `0d437616940fb5fba3eadd8a45268c02a4faf90e1d27fc9a63069cdd8a122d3c`.
- [Final full-suite run](COMPRESSED-EDGE-PAGE-FULL-SUITE-20261218.log), SHA-256 `558dfc8a1171ea799566cd7f1ba5da042841c569b8d22d982392600e46a5a77a`.
- [Final-patch 100k / 1m replay](COMPRESSED-EDGE-PAGE-100K-1M-20261218.log), SHA-256 `d5b2293377b4f622d9a65126c2de9d55b9bf108020444a04fd8a1d745193cd2b`.
- [Initial failing full-suite attempt](COMPRESSED-EDGE-PAGE-INITIAL-FAIL-20261218.log), SHA-256 `2d592854f16a88df2201770e9eff9cd54c42d6989d5f964e95426f1cc9362101`.
- [5,001-node fallback integration](COMPRESSED-EDGE-PAGE-5001-INTEGRATION-20261218.log), SHA-256 `c62e79ef637417c2f222536cd84cb07930380d38b9b4b0b922e54c846eff977d`.
- [Integrated full-suite run](COMPRESSED-EDGE-PAGE-INTEGRATED-FULL-SUITE-20261218.log), SHA-256 `56491337d3dc5bc02461b3fa58c0d804935ba5d19b4c4606c00e5fa28863529b`.

## Broker-anchor sensitivity experiment

On the same source commit and deterministic release stress, a temporary increase from 4 to 64 sampled-betweenness anchors was rejected. In the initial 100k-entity / 1m-link graph phase, the display grew from 50 to 110 nodes, Spearman ρ fell from `-0.492` to `-0.809`, and top-four retention stayed `0/4`. In the later, separate 10k-cycle phase, 4 anchors produced 2,804/2,862 shortened paths (97.97%) and a computed portal audit; 64 anchors produced 29,864/30,102 shortened paths (99.21%) and `PORTAL ROUTES · n/a · work budget`. Path comparison denominators differ because the resulting screen partitions differ. The release test itself passed in both runs; the larger-anchor topology candidate failed fidelity acceptance. The production count remains 4. This rules out simply increasing the number of protected brokers as a standalone remedy. See [4-anchor baseline log](BETWEENNESS-ANCHOR-SENSITIVITY-4-BASELINE-100K-1M-20261218.log) and [64-anchor experiment log](BETWEENNESS-ANCHOR-SENSITIVITY-100K-1M-20261218.log).

Evidence SHA-256: 4-anchor baseline `f11898e6b77b5292844f992f2b8794d4ef86a315ed8190c63207e8dc8a350c32`; 64-anchor candidate `f0e245792b5ab4e1d0bfe38cd6b0e0ee9a2604c0418d0e7a40cc512b3a33e1f3`.

## Exact portal route rendering inside compressed groups

**Task / owner:** continue large-import topology UI/UX break-and-fix work / Codex
**Baseline:** `f1bd35e1006283667e77fff2799827073f073488` on `codex/screen-centrality-rank-retention-20261217`
**Input:** deterministic route fixtures and the existing offline test suite; not the retained Clinton corpus.

The route selector already computed an exact expanded hierarchy path, but the chart discarded that path and painted only center-to-center links between compressed screen nodes. The selection now retains the hierarchy vertex sequence. The renderer maps each route section's entry and exit portals to the display-node boundary and draws a bounded eight-segment interior curve through the compressed node. Consecutive group sections connect at their boundary anchors. The route summary and hidden-hop badge continue to report the original exact route counts. If route geometry cannot be mapped, rendering falls back to the existing center-to-center path.

**Focused verification:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline portal_route -- --nocapture` → exit 0, 3 passed; `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline portal_transfer_summary -- --nocapture` → exit 0, 2 passed. The new `tests::portal_route_trace_uses_group_boundary_ports_and_shows_hidden_transfer` verifies boundary anchors, an internal trace through the compressed group's center, and a fixed 9-point trace (8 segments). Route selection coverage also checks that the exact hierarchy vertex sequence is retained.

**Full verification:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline -- --test-threads=1` → exit 0, **355 passed / 0 failed / 27 ignored** in 317.88 s. `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` → exit 0 with 17 dead-code warnings. `cargo fmt --all -- --check` → exit 0. `git diff --check` → exit 0. The two corpus-dependent Clinton tests remain ignored because the source corpus is absent; synthetic Clinton-scale tests passed as part of the suite.

**Acceptance:**

- **PASS:** selected exact route hierarchy vertices survive selection and render with bounded portal-anchored traces through compressed groups.
- **PASS:** full offline suite, focused route checks, Rust formatting check, and whitespace check.
- **NOT VERIFIED:** native desktop visual inspection, the retained Clinton corpus, and GPU presentation. The synthetic test proves generated trace geometry, not native screenshot readability.
- **FAIL / OPEN:** overview path-distance fidelity and broker-rank retention remain as recorded above; selected-route rendering does not fix those quotient-wide distortions.

**Changed paths:** `src/main.rs` and this evidence report. **Next action:** run native viewport inspection and replay the real corpus when the mounted source is available; continue testing connected proxy-rich graphs and quotient path/rank distortion.


## Schematic route interior disclosure and bounded large-path rendering

**Task / owner:** continue graph UI/UX scale testing and correct route-rendering ambiguity / Codex (2026-12-19)
**Baseline:** `4e0a462cea83c82876a614cc8b492f6cf1785830` on `codex/screen-centrality-rank-retention-20261217`
**Fixture:** deterministic directed chain with 10,000 hidden hierarchy vertices, plus the optimized 100k-entity / 1m-link synthetic overview. No Clinton corpus was used.

The prior selected-route trace drew each hidden group interior as a solid continuous curve through the group center. The route calculation is exact, but that curve is not source-node geometry; it could be mistaken for the actual internal topology. Interior route samples now render as dots, while visible inter-group ties remain solid with direction arrows. The selected-route status and topology help explicitly say that interior geometry is schematic and portal paths / hop counts are exact.

A 10,000-hidden-vertex chain (10,001 exact hops) verifies that the route still expands to all hierarchy vertices for exact counts, while trace geometry stays at 11 points total. The painter emits five evenly spaced dots inside the compressed group plus boundary-port marks; visible inter-group ties remain solid. Headless UI acceptance verifies the solid visible tie, route marks, and schematic status; the topology-help text test passes.

**Scale run:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` → exit 0, 1 passed in 3.81 s. The production view has 100,000 entities, 1,000,000 links, 10,000 hierarchy groups, 50 visible nodes, and all 52 selected ties painted; maximum preparation frame is 4.615 ms and warmed frame is 0.744 ms. In a separate 10,000-group cycle phase, portal-route audit matches 90/90 ordered pairs, but ordinary quotient path lengths shorten for 2,804/2,862 comparable pairs (maximum 9,942 hops). The source-vs-screen centrality audit remains **FAIL** at ρ `-0.492` and top-four retention `0/4`. These two phases are separate synthetic graphs.

**Validation:** four portal-route tests pass, including the 10k-hidden-hop bounded trace; the topology-help and headless rendered-route tests pass. `cargo fmt --all -- --check` and `git diff --check` pass. Raw commands and test output: [route rendering and scale log](PORTAL-ROUTE-SCHEMATIC-DISPLAY-100K-20261219.log), SHA-256 `ecbee8bfe46b04ff490f7ec2ad7a2cbc92cfa6defcaa275bc7e66adc3db517ba`.

**Acceptance:** dotted/solid line semantics and explicit schematic disclosure **PASS**; hidden-route drawing remains bounded at 10,000 internal vertices **PASS**; 100k/1m synthetic overview runtime **PASS**; path-distance fidelity and broker-rank retention **FAIL**; real Clinton corpus and native desktop/GPU visual acceptance **NOT VERIFIED**. **Changed paths:** `src/main.rs`, `docs/notebook-workflows.md`, `README.md`, this report, and the raw test log. **Next action:** continue with proxy-rich connected graphs and seek a quotient representation that preserves analyst-relevant path and brokerage structure without overwhelming the screen; inspect natively and validate on the real corpus when available.


## Current native display launch recheck — 2026-12-19

The display session is available to `wayland-info`: it reports `wl_compositor` v6, HDMI-A-1 at 2560×1440 / 143.967 Hz, and DRM device `/dev/dri/card1`. The application still cannot attach through its default Wayland path: launching the current optimized binary with the retained synthetic 10k case and `--open-topology` exits 1 with `WinitEventLoop ... WaylandError(Connection(NoCompositor))`. An XWayland fallback with `WAYLAND_DISPLAY` unset remained alive until the 30-second timeout but did not produce a visible Arch Notebook window. The subsequent desktop capture showed unrelated foreground applications; that capture was not retained in the repository because it included personal desktop content.

**Native visual acceptance: BLOCKED** pending a supported way to launch this winit application in the active user session. This supersedes the earlier assumption that the compositor itself was absent: the compositor is discoverable, but application window initialization remains failing. Probe details: [native display launch log](PORTAL-ROUTE-NATIVE-DISPLAY-ATTEMPT-20261219.log), SHA-256 `c9b6c936de89225f38f204f2fe12022a9539e430100a9285946882b5218c3fcb`.
