# Retained dense 10k topology layout replay — 2026-12-18

**Task / owner:** Resume large-import graph readability QA and integrate graph structure with screen layout / Codex
**Baseline:** `ce36690129b8a310844d66d767a8695970529adc` (`codex/screen-centrality-rank-retention-20261217`)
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

**Acceptance:**

- **PASS:** incomplete edge pages are no longer used as if they define full connectivity; the full scaffold is built from hierarchy summaries and rendered with a clear directed-reachability limitation.
- **PASS:** auto-LOD skips the 28-node, zero-tie tile-only candidate and opens at level 2/4 with 576 screen nodes and 63 visible external ties.
- **PASS:** deterministic topology layout, quotient-volume component placement, and marker spacing run on the retained 576-node case; the 165-component partition and 821-node/two-component regressions pass.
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

The full offline suite passed after quotient-volume placement: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` → exit 0, `346 passed; 0 failed; 27 ignored`, finished in `104.56s`.

The 100k-entity / 1m-link quotient canvas stress test passed after component tiling: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` → exit 0, `1 passed; 0 failed; 371 filtered out; finished in 46.83s`. It rendered 46 screen nodes and 47 overview edges; bounded dense-overview preparation measured `1.940 ms`, maximum initial preparation frame `30.967 ms`, and maximum warmed frame `8.796 ms`. This is a headless debug CPU stress run, not a GPU/native desktop measurement.

Unlabeled SVG/PNG layout previews were generated in `/tmp/arch-notebook-topology-layout/`. After SVG rasterization, PNG SHA-256 values were:

- Before: `1e406748e287c0503f08d91e4580e2ed578412f37f732172160064559421cb06`
- After: `b31c5427bff3e206bc6c71e0a0b71233d2a571252a528835ba6bc65748aad0ed`

## Handoff

**Changed paths for this follow-up:** `src/main.rs`, `docs/notebook-workflows.md`, and this evidence report.
**Unresolved risk:** the force layout and quotient-volume packing reduce crossings, but 576 nodes still need higher-level island summaries and analyst interaction. Avoid describing this view as launch-ready.
**Next action:** expose component-level contact summaries and focused drill-down, then validate this layout against 100k/1m synthetic and Clinton corpus inputs without changing source-level graph claims.
