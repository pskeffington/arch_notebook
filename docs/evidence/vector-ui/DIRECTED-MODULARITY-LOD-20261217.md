# Directed modularity score by hierarchy level — 2026-12-17

**Task / owner:** Connect topology LOD to its graph-theory objective / Codex  
**Baseline:** `8e404a340dffc8e007321f3f5bd94c5214e7439a` on `codex/ui-00-chart-nested-conditions`
**Scope:** Directed modularity calculation for emitted hierarchy levels and parent-focused induced graphs, chart disclosure, known-value tests, and 100k/1m worker/frame stress.

## Change

The hierarchy now computes directed Leicht–Newman modularity for every emitted partition. For a level with (M) distinct directed arcs, the score is

`Q = Σ_c (L_c / M - Kout_c × Kin_c / M²)`

where `L_c` is the arc weight internal to group `c`; `Kout_c` and `Kin_c` are that group's outgoing and incoming arc strengths. Undirected records contribute one arc each way. Repeated records do not inflate this structural score. Coarser-level scores use the exact weighted quotient arcs, which preserve the source arc totals.

The chart labels the value **HIERARCHY MODULARITY** and shows three decimals beside the source-to-screen LOD counts. At the source overview, Q is calculated on the complete source graph. After a parent is selected, Q is recomputed from the parent's induced graph (internal arcs plus arcs between selected hierarchy vertices); it is labeled “focused graph.” It remains pending until the asynchronous focus worker has complete data, and the score is suppressed when the selected vertices do not cover the selected base communities exactly. A regression checks that two reciprocal pairs score Q=-0.250 together while one selected pair scores Q=-0.500 in its own induced graph. No score is shown for graphs with no structural arcs. Help text describes Q as fit to the directed configuration null model and warns that it is not a confidence score or affiliation claim; modularity has resolution limits. Q does not score viewport folds or claim that screen compression preserves shortest paths or centrality.

## Verification

All commands ran in `/tmp/arch-notebook-remote-candidate`; build artifacts used `/tmp/arch-notebook-target`.

| Check | Result |
|---|---|
| `community::tests::directed_modularity_matches_disconnected_reciprocal_pairs` | **PASS**; two isolated reciprocal pairs score Q=0.5, one merged group Q=0, and an edgeless graph has no score |
| `community::tests::directed_hierarchy_reports_modularity_from_distinct_arcs` | **PASS**; the hierarchy reports Q=0.5 for the fixture and duplicate records leave both partition and score unchanged |
| `tests::large_topology_overview_summarizes_small_components_without_cross_ties` | **PASS**; the 920 × 738 production frame paints the hierarchy score and fits the score, LOD, tie, and tile labels |
| `tests::focused_hierarchy_modularity_uses_induced_arcs_and_labels_scope` | **PASS**; the source and parent-induced scores differ as expected, and the chart scope label follows the selected graph |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | **PASS**, 321 passed, 0 failed, 26 ignored, 101.64 s (before the focused-score follow-up) |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline focused_hierarchy_modularity_uses_induced_arcs_and_labels_scope -- --nocapture` | **PASS**, 1 passed, 0 failed; run after focused-score follow-up |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 100k entities / 1m links, two levels (50,000 → 8 groups), 8 quotient nodes / 19 edges; 10.221 ms cold / 3.839 ms warm quotient frame; 1,415,212 KiB peak RSS |

The debug version of the same opt-in 100k/1m test passed at the prior source commit; its frame timing was 39.139 ms cold / 12.767 ms warm, which is not used as a release performance gate. A release rerun after parent-focused modularity was added was **BLOCKED** before test execution: an isolated target build exhausted `/tmp` storage while recompiling dependencies (exit 101). The temporary target was removed. The release timing above belongs to the earlier source commit and has not been reconfirmed against the focused-score follow-up.

## Acceptance and remaining work

- **PASS:** score calculation matches known directed modularity values and is invariant to duplicate records.
- **PASS:** the selected hierarchy score appears in the production chart, with a narrow-window fit regression.
- **PARTIAL:** optimized 100k/1m analysis and quotient rendering completed below the 16.7 ms frame target at the preceding source commit; the focused-score follow-up needs a release rerun.
- **PARTIAL:** scale data is synthetic. The real Clinton mailbox corpus and native desktop display remain unavailable, so analyst readability on those inputs is unverified.
- **OPEN:** continue dense-import readability and topology review against the actual Clinton case when available; do not interpret Q as evidence of real-world affiliation.
