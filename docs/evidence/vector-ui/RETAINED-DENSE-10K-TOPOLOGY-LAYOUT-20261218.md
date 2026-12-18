# Retained dense 10k topology layout replay — 2026-12-18

**Task / owner:** Resume large-import graph readability QA and integrate graph structure with screen layout / Codex
**Baseline:** `71bf3f5cac42c7097685196b014ad8e615d7ce53` (`codex/screen-centrality-rank-retention-20261217`)
**Input:** `/home/sysadmin/.cache/arch-notebook-dense-10k.case.json`, retained fictional UI workload, 10,000 entities / 100,000 relationships. SHA-256 `8f7127eee91ab5ea912e0865755202f3b05b35d0347012774c056ddd948318a8`.
**Scope:** Read-only replay of production community analysis and headless chart rendering, with current worktree changes to topology layout. The case is synthetic and is not the Clinton corpus.

## Compression applied to nodes

The chart uses successive graph reductions, rather than embedding-distance clustering:

1. **Source graph to hierarchy quotient:** entity communities are aggregated into hierarchy vertices. Directed arcs and distinct endpoint-pair weights are retained between quotient vertices; internal ties are counted on their represented node.
2. **Hierarchy selection:** zoom selects a coarser or finer graph partition. Auto-LOD prefers the coarsest level that still contains a non-tile weak component when such a component exists; this avoids opening a large connected case as component tiles with no visible ties. The UI shows the selected hierarchy level and represented group counts.
3. **Screen contraction:** viewport candidates are contracted only under the graph-aware rules documented in `docs/notebook-workflows.md` and `docs/roadmaps/vector-community-exploration-roadmap.md`: adjacency, directed modularity gain, conductance, and structural guardrails. Exact weighted in/out contact-profile twins can be folded without inventing an edge.
4. **Display edge reduction/paging:** selected interaction ties have a bounded detail budget. On an incomplete page, the overview graph uses a complete hierarchy-summary scaffold: distinct-pair weighted spanning forest plus certified two-edge-cut ties. The canvas labels it as a weak-connectivity overview and states that it does not guarantee directed reachability. The detail page remains separately navigable. Compression accounting distinguishes hierarchy-internal, screen-folded, and selected visible external ties.
5. **Graph-derived placement:** for large screen quotients, weighted contacts drive a deterministic force layout. A bounded marker-collision pass then preserves pickable spacing.

Graph theory therefore governs the quotient partition, edge weights, connectivity, and layout. The readouts disclose scope and distortion; screen compression still does not promise preservation of shortest paths, betweenness, or other centrality.

## Replay results

Production analysis on this input produced 5,000 base groups and hierarchy levels `[5000, 2215, 1300, 900]`.

| View | Groups | Screen nodes | Visible external edges | Notes |
|---|---:|---:|---:|---|
| Coarse candidate level 3/4 | 1,300 | 28 | 0 | Component-tile-only overview; correctly skipped by the revised auto-LOD rule. |
| Auto-selected level 2/4 | 2,215 | 576 | 63 detail-page ties | Complete source summaries contain 526 quotient pairs; all 526 are marked certified two-edge-cut ties and retained in the overview scaffold. |

At auto-selected level 2/4, the complete source-summary scaffold contains 526 ties, equal to the 526 quotient pairs. All 526 have the certified two-edge-cut flag, so none can be omitted by the current structural-preservation rule. Across the 63 currently visible detail ties, geometric proper crossings changed from **506 before layout** to **31 after layout**. Across the full overview scaffold, crossings changed from **24,717** to **1,380**. Median nearest-node distance changed from **10.817 px** to **12.000 px** after collision clearance. The layout expanded occupied area from `367857.1 px²` to `648793.1 px²`.

**Acceptance:**

- **PASS:** incomplete edge pages are no longer used as if they define full connectivity; the full scaffold is built from hierarchy summaries and rendered with a clear directed-reachability limitation.
- **PASS:** auto-LOD skips the 28-node, zero-tie tile-only candidate and opens at level 2/4 with 576 screen nodes and 63 visible external ties.
- **PASS:** deterministic topology layout and marker spacing run on the retained 576-node case.
- **PASS:** crossing counts fell for the 63 detail ties (506 → 31) and the full overview scaffold (24,717 → 1,380); the overview SVG was rasterized and visually inspected. Marker clearance is 12 px median.
- **FAIL:** 576 nodes still need stronger visual hierarchy and analyst interaction for quick interpretation. All 526 overview ties are cut separators in this case, so graph theory correctly prevents further edge removal; node/cluster-level reduction and focused drill-down remain the next improvement. Graph UI QA remains active and launch readability is not accepted yet.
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

The opt-in retained-case replay passed (`1 passed; 0 failed; 371 filtered out; finished in 9.84s`). The edge-budget UI disclosure test passed (`1 passed; 0 failed; 371 filtered out; finished in 0.13s`), the auto-LOD contract test passed (`1 passed; 0 failed; 371 filtered out; finished in 0.00s`), and the existing 821-node topology/component-separation test passed after a collision-scope correction (`1 passed; 0 failed; 371 filtered out; finished in 0.52s`). These are debug tests, not release benchmarks.

The full offline suite passed after drawing the labeled overview scaffold and updating its UI contract test: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` → exit 0, `345 passed; 0 failed; 27 ignored`, finished in `101.37s`.

The 100k-entity / 1m-link quotient canvas stress test also passed after the visible scaffold change: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` → exit 0, `1 passed; 0 failed; 371 filtered out; finished in 47.95s`. It rendered 46 screen nodes and 47 overview edges; the bounded dense-overview preparation measured `1.421 ms`, maximum initial preparation frame `29.115 ms`, and maximum warmed frame `12.215 ms`. This is a headless debug CPU stress run, not a GPU/native desktop measurement.

Unlabeled SVG/PNG layout previews were generated in `/tmp/arch-notebook-topology-layout/`. After SVG rasterization, PNG SHA-256 values were:

- Before: `1e406748e287c0503f08d91e4580e2ed578412f37f732172160064559421cb06`
- After: `c6dbe9dab5a83897fd707a34ae013161842837d17ef9ac80ed929d98256f7859`

## Handoff

**Changed paths:** `src/main.rs`, `docs/notebook-workflows.md`, and this evidence report.
**Unresolved risk:** the force layout reduces visible-edge crossings and auto-LOD now exposes ties, but 576 nodes still need substantial visual hierarchy and analyst interaction. Avoid describing this view as launch-ready.
**Next action:** improve progressive visual LOD and interaction on this case, then verify against 100k/1m synthetic and Clinton corpus inputs, without changing source-level graph claims.
