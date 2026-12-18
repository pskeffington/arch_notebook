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

## Replay results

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

This is an identity/visibility safeguard, not centrality-score preservation. The retained 10k replay still reports ρ `-0.072` and screen-quotient top-four overlap `0/4` because contraction changes shortest-path brokerage values even when source leaders remain visible. Its default LOD remains 576 nodes; crossings remain 506 → 1 on the detail page and 24,717 → 73 on the complete scaffold. Graph-theoretic anchors do not resolve the dense overview's readability or rank distortion by themselves.

The opt-in 100k entity / 1m link production worker stress also passed. It prepared two hierarchy levels (`[50000, 8]`), rendered the bounded quotient at 8 nodes / 19 edges while representing all 100,000 entities and proxies, and reported a cold quotient frame of 31.626 ms and warmed frame of 8.964 ms. The test took 287.92 s and peak RSS was 1,429,528 KiB; these are material deployment costs. The case is generated test data, not the Clinton corpus.

### Centrality audit across hierarchy levels

The retained 10k synthetic replay now measures the same standalone 1468 × 952 canvas rectangle at each hierarchy level. These node counts differ from the full UI canvas, which loses space to its surrounding panels; the controlled rectangle is used to compare the rank audit consistently across levels. The two tie-bearing views have poor compression rank agreement; the two coarsest views have no ties and no non-zero betweenness signal:

| Level | Hierarchy vertices | Screen nodes | Screen ties | Rank audit |
|---|---:|---:|---:|---|
| 1/4 | 5,000 | 3,895 | 238 | ρ `-0.067`, top four `0/4` |
| 2/4 | 2,215 | 543 | 62 | ρ `-0.109`, top four `0/4` |
| 3/4 | 1,300 | 26 | 0 | `n/a · no varying betweenness` |
| 4/4 | 900 | 14 | 0 | `n/a · no varying betweenness` |

The no-signal classification fixes a false-perfect result: previously, all-zero scores in an edgeless view could compare as ρ `1.000` and top-four `4/4`. The production default still chooses a tie-bearing level; this audit fix does not repair rank distortion on meaningful views.

Reproduction command, exit 0:

```sh
ARCH_NOTEBOOK_TOPOLOGY_LAYOUT_CASE=/tmp/arch-notebook-native-dense-10k-100k.case.json \
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
cargo test --locked --offline \
  dense_screen_layout_replays_retained_10k_case_and_measures_crossings \
  -- --ignored --nocapture
```

**Acceptance:**

- **PASS:** incomplete edge pages are no longer used as if they define full connectivity; the full scaffold is built from hierarchy summaries and rendered with a clear directed-reachability limitation.
- **PASS:** auto-LOD skips the 28-node, zero-tie tile-only candidate and opens at level 2/4 with 576 screen nodes and 63 visible external ties.
- **PASS:** deterministic topology layout, quotient-volume component placement, and marker spacing run on the retained 576-node case; the 165-component partition and 821-node/two-component regressions pass.
- **PASS:** the generated Clinton-scale production-overview fixture retains four globally top-ranked visible proxy anchors as separate nodes with their source identities; the two-proxy same-cell regression passes.
- **PASS:** generated Clinton-scale and retained 10k synthetic fixtures retain their highest non-zero sampled directed-betweenness hierarchy vertices as separate blue-ringed nodes. The 100k/1m community-hierarchy worker stress passes at 8 rendered nodes / 19 quotient edges with all entities represented.
- **FAIL:** source-anchor visibility does not fix quotient betweenness. The 10k screen audit remains ρ `-0.072` and `0/4` top-four rank overlap after all four source leaders remain distinct.
- **PASS WITH LIMITS:** 100k/1m stress logged 31.626 ms cold and 8.964 ms warm quotient frames, but took 287.92 s and peaked at 1,429,528 KiB RSS.
- **PASS:** centrality audit now returns `n/a · no varying betweenness` for empty or all-zero views rather than reporting a misleading perfect rank match. The four-level retained 10k sweep records 0/4 top-rank overlap at both tie-bearing levels.
- **FAIL:** rank preservation remains unproven for the actual corpus. In the retained 10k no-proxy case, the sampled screen centrality readout is ρ `-0.072` with `0/4` top-four overlap; preserving source proxy anchors does not itself repair quotient betweenness distortion.
- **PASS:** crossing counts fell for the 63 detail ties (506 → 1) and the full overview scaffold (24,717 → 73); the overview SVG was rasterized and visually inspected. Median nearest-node spacing is 14.411 px.
- **FAIL:** 576 nodes still need stronger visual hierarchy and analyst interaction for quick interpretation. The retained graph has 165 small components, so many island motifs remain compact. All 526 overview ties are cut separators in this case, so graph theory correctly prevents further edge removal; meaningful component summaries and focused drill-down remain the next improvement. Graph UI QA remains active and launch readability is not accepted yet.
- **BLOCKED:** no native GPU/pointer review in this replay; no fresh Clinton corpus run.

This result demonstrates why a connectivity scaffold alone is insufficient. Follow-up should use a graph-theoretic overview selection (for example, meaningful separator / community boundaries and a sparse route-preserving or strength-ranked edge summary) and progressive drill-down, while retaining exact detail access and labeling any reachability guarantees narrowly.

## Evidence and commands

Command, exit code 0:

```sh
cargo fmt --all
git diff --check
ARCH_NOTEBOOK_TOPOLOGY_LAYOUT_CASE=/home/sysadmin/.cache/arch-notebook-dense-10k.case.json \
ARCH_NOTEBOOK_TOPOLOGY_LAYOUT_ARTIFACT_DIR=/tmp/arch-notebook-topology-layout \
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

- Before: `1e406748e287c0503f08d91e4580e2ed578412f37f732172160064559421cb06`
- After: `b31c5427bff3e206bc6c71e0a0b71233d2a571252a528835ba6bc65748aad0ed`

## Handoff

**Changed paths for this follow-up:** `src/main.rs`, `docs/notebook-workflows.md`, and this evidence report.
**Unresolved risk:** the force layout and quotient-volume packing reduce crossings, but 576 nodes still need higher-level island summaries and analyst interaction. Betweenness anchors retain source leaders visually, but they do not correct quotient rank distortion; the 10k fixture remains ρ `-0.072` and `0/4`. The 100k/1m worker run uses 1.43 GiB peak RSS and took 287.92 s. The real Clinton corpus has not been replayed.
**Next action:** change merge selection or centrality semantics so brokerage rank is meaningfully retained in the rendered quotient, then benchmark CPU/RSS and readability at 100k/1m and replay the actual Clinton corpus when available.
