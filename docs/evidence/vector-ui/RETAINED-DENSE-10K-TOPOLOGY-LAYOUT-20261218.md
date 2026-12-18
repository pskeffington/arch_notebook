# Retained dense 10k topology layout replay — 2026-12-18

**Task / owner:** Resume large-import graph readability QA and integrate graph structure with screen layout / Codex  
**Baseline:** `d1838df09199fc1998ded2e2b92ce96c52b3f6d8` (`codex/screen-centrality-rank-retention-20261217`)  
**Input:** `/home/sysadmin/.cache/arch-notebook-dense-10k.case.json`, retained fictional UI workload, 10,000 entities / 100,000 relationships. SHA-256 `8f7127eee91ab5ea912e0865755202f3b05b35d0347012774c056ddd948318a8`.  
**Scope:** Read-only replay of production community analysis and headless chart rendering, with current worktree changes to topology layout. The case is synthetic and is not the Clinton corpus.

## Compression applied to nodes

The chart uses successive graph reductions, rather than embedding-distance clustering:

1. **Source graph to hierarchy quotient:** entity communities are aggregated into hierarchy vertices. Directed arcs and distinct endpoint-pair weights are retained between quotient vertices; internal ties are counted on their represented node.
2. **Hierarchy selection:** zoom selects a coarser or finer graph partition. The UI shows the selected hierarchy level and represented group counts.
3. **Screen contraction:** viewport candidates are contracted only under the graph-aware rules documented in `docs/notebook-workflows.md` and `docs/roadmaps/vector-community-exploration-roadmap.md`: adjacency, directed modularity gain, conductance, and structural guardrails. Exact weighted in/out contact-profile twins can be folded without inventing an edge.
4. **Display edge reduction/paging:** visible ties have a bounded budget. This list may be incomplete and is explicitly identified as a detail page. Compression accounting distinguishes hierarchy-internal, screen-folded, and currently visible external ties.
5. **Graph-derived placement:** for large screen quotients, weighted contacts drive a deterministic force layout. On a paged view, complete hierarchy summaries now provide a maximum-spanning weak-connectivity scaffold for placement; the scaffold is not substituted for visible detail edges or their counts. A bounded marker-collision pass then preserves pickable spacing.

Graph theory therefore governs the quotient partition, edge weights, connectivity, and layout. The readouts disclose scope and distortion; screen compression still does not promise preservation of shortest paths, betweenness, or other centrality.

## Replay results

Production analysis on this input produced 5,000 base groups and hierarchy levels `[5000, 2215, 1300, 900]`.

| View | Groups | Screen nodes | Visible external edges | Notes |
|---|---:|---:|---:|---|
| Auto-selected level 3/4 | 1,300 | 28 | 0 | Component-tile summaries; useful as a coarse component overview but not an interaction graph. |
| One level finer, 2/4 | 2,215 | 536 | 62 | 240-edge detail budget is incomplete; complete source summaries contain 490 quotient pairs. |

At level 2/4, the complete source-summary scaffold selected 379 weighted edges for layout. Across the 62 currently visible detail ties, geometric proper crossings changed from **430 before layout** to **45 after layout**. Median nearest-node distance changed from **10.817 px** to **12.000 px** after collision clearance. The layout expanded occupied area from `298739.6 px²` to `640007.6 px²`.

**Acceptance:**

- **PASS:** incomplete edge pages are no longer used as if they define full connectivity; the complete hierarchy summary scaffold provides layout connectivity.
- **PASS:** deterministic topology layout and marker spacing run on the retained 536-node case.
- **PASS:** crossing count for the visible ties fell (430 → 45); the SVG preview was rasterized and visually inspected. Marker clearance is 12 px median.
- **FAIL:** the auto-selected coarse level still has 28 tile nodes and no external ties; the next level has a highly compressed 536-node view and still requires analyst drill-down for interpretation. The graph presentation remains under active readability QA rather than being declared launch-ready.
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

The opt-in retained-case replay passed (`1 passed; 0 failed; 371 filtered out; finished in 9.64s`). The existing 821-node topology/component-separation test also passed after a collision-scope correction (`1 passed; 0 failed; 371 filtered out; finished in 0.52s`). These are debug tests, not release benchmarks.

The full offline suite passed after the correction: `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` → exit 0, `345 passed; 0 failed; 27 ignored`, finished in `98.29s`.

Unlabeled SVG/PNG layout previews were generated in `/tmp/arch-notebook-topology-layout/`. After SVG rasterization, PNG SHA-256 values were:

- Before: `63d03553d3d146fe4261f8df2b33dbf1bb3174d7ef0ae3e99623bba20f338da7`
- After: `a675a9f0acd391ba5c9c7e1b79619d6dacebd63cb660a03c107793d8653e2343`

## Handoff

**Changed paths:** `src/main.rs`; this evidence report.  
**Unresolved risk:** the force layout improves bounds and marker separation but does not yield analyst-readable topology at 536 nodes. Avoid describing this view as launch-ready.  
**Next action:** design and verify a graph-theoretic visible-edge/LOD policy against this case and the 100k/1m synthetic workload, with no change to source-level graph claims. Clinton source validation remains a separate task.
