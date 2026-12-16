# Current-source release topology stress — 2026-12-16

**Task / owner:** Large-scale graph and UI verification / Codex  
**Branch / source commit:** `codex/ui-00-chart-nested-conditions` / `284e76e98ae58dd06127cb8db91713ce18461344`  
**Scope:** Full release suite plus production-scale quotient rendering and skewed-topology checks. All stress cases are generated synthetic graphs.

## Build provenance

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline --no-run
```

**PASS**, exit 0; release test executable built in 2m51s. SHA-256: `aa58889f5ce2b5ac0c37e794a08e36b25784a4c06ae9df058bc1d9f01e749aa6`. Source SHA-256: `src/main.rs` `10357001093211f0f8534fe4e3b994fce658d912c0f0c38becbd729fe328d384`; `src/community.rs` `1b6369b214ece68645b09a1f660eeaf69b74bb409af191f9e1982e81483d6a5c`.

## Results

| Check | Result |
|---|---|
| Full release suite, `--test-threads=1` | **PASS**, 285 passed, 0 failed, 22 ignored; 34.09 s; exit 0 |
| `tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links` (`--ignored --exact --nocapture --test-threads=1`) | **PASS**, 100k entities / 1m links / 10k quotient communities; 113 visible nodes and 240 edges; maximum preparation frame 8.692 ms, dense-overview phase 0.319 ms, maximum warmed frame 3.239 ms. A forced single-cell 10k-cycle contraction produced 3 nodes / 3 edges and conserved all 100,000 distinct pairs and 50,005,000 records across screen-folded and visible totals (99,970 pairs / 49,989,999 records folded; 30 pairs / 15,001 records visible). |
| `tests::hub_skew_and_parallel_records_preserve_structural_topology_at_scale` (`--ignored --exact --nocapture --test-threads=1`) | **PASS**, 100k entities / 1m records, 100 hubs, 900k duplicates, 100k unique pairs; hub 0 retains 1,001 distinct neighbors; 100 quotient nodes / 100 edges; all entities, proxy counts, articulation counts, endpoint pairs, and records accounted; cold/warm frames 10.631 / 3.472 ms; peak RSS 801,208 KiB. |
| `tests::community_hierarchy_worker_handles_100k_entities_and_1m_links` (`--ignored --exact --nocapture --test-threads=1`) | **PASS**, production analysis built 50,000 base communities → 8 parents from 100k entities / 1m links; parent focus exposed 4,938 communities, 9,876 entities, 36,394 boundary ties, 43,460 distinct pairs / records; cold/warm quotient frames 12.200 / 4.217 ms; analysis-to-focus 14.180 s; peak RSS 1,414,740 KiB. |

The 10k-cycle result retains the coarse cyclic boundary as three visible aggregate edges. These tests establish bounded rendering and aggregate-count conservation on the named synthetic graph shapes. They do **not** prove arbitrary minimum-cut, path, or centrality preservation. The hub-skew case exercises a different production detector path and confirms repeated record volume does not erase structural hub degree.

**Not verified:** the named August 31 Clinton corpus, native pointer/visual review, and GPU/compositor performance.  
**Next action:** obtain the retained corpus, run its current-source analysis, and inspect the topology hierarchy and cut/proxy summaries in the native application.
