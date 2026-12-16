# Current-source production community hierarchy stress — 2026-12-16

**Task / owner:** graph partition, quotient, and parent drill-down scale QA / Codex orchestrator  
**Branch / tested source:** `codex/ui-00-chart-nested-conditions` / `5f33c51630dcefd7794c415c3753d41845e7485f` (subsequent commits changed docs only)  
**Profile:** optimized release test harness; generated 100,000-entity / 1,000,000-link graph

Test executable SHA-256: `b9616f19fb09998591165179cab2fe3cd592276ec272be11c6e81b111ecf4a03`.

## Command and result

```sh
/tmp/arch-notebook-target/release/build/arch-notebook/61d7f5861b49ab99/out/arch_notebook-61d7f5861b49ab99 --ignored --exact --nocapture --test-threads=1 tests::community_hierarchy_worker_handles_100k_entities_and_1m_links
```

**PASS**, exit code 0; 1 passed, 0 failed, 0 ignored; 20.80 seconds.

```text
COMMUNITY_HIERARCHY_LAYOUT_FIT coarse_groups=8 span_x=43545 span_y=47185 normalized_span=0.720
COMMUNITY_HIERARCHY_100K entities=100000 links=1000000 levels=2 community_counts=[50000, 8] quotient_nodes=8 quotient_edges=19 quotient_entities=100000 quotient_proxies=100000 quotient_articulation_entities=0 quotient_articulation_communities=0 clicked_focus_communities=4938 clicked_focus_entities=9876 clicked_boundary_ties=36394 clicked_boundary_pairs=43460 clicked_boundary_records=43460 cold_quotient_frame_ms=9.213 warm_quotient_frame_ms=3.103 exact_dirty_check_max_ms=1274.222 fast_dirty_check_max_us=0.113 ui_action_guard_ms=0.040 elapsed_ms=14361 rss_after_fixture_kib=658468 rss_after_app_setup_kib=659240 rss_before_worker_kib=660396 rss_during_worker_max_kib=1403524 rss_after_analysis_kib=1156700 rss_after_focus_kib=1168652 peak_rss_before_worker_kib=660396 peak_rss_after_worker_kib=1414384
```

The production detector covered every entity, emitted 50,000 base groups and 8 parent groups, and rendered the parent quotient with 19 ties. Selecting a parent opened 4,938 communities / 9,876 entities with 36,394 boundary ties. Pair, record, and entity totals were checked by the test. The 0.720 normalized coarse-layout span exceeds the 0.70 minimum. Cold/warm graph frames were 9.213 / 3.103 ms, below the 16.7 ms frame budget.

**Performance observation:** the test's explicit exact saved-state fingerprint took 1,274.222 ms at maximum, while the cached dirty hint took 0.113 μs and the guarded analyst actions together took 0.040 ms. For large cases, File action routing checks the scale-confirmation threshold before exact dirty comparison; the explicit exact fingerprint measurement is not a normal UI frame. Normal automation action guards use the cached hint. Peak RSS was 1,414,384 KiB (~1.35 GiB).

This uses generated synthetic data and headless UI frames. It does not validate the Clinton corpus or native GPU/compositor presentation.
