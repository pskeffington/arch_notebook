# Graphify-Labs optimization review — 2026-12-07

## Handoff

- **Task / owner:** Review Graphify-Labs for optimization ideas relevant to large Arch Notebook charts / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Review baseline:** `d0b64f0c1d8a77814ed984ad9bca9aafbaf9d79a`.
- **Scope:** Compare current Graphify-Labs release notes and architecture with Arch Notebook's large-chart grouping, rendering, and interaction paths. No dependency or algorithm port.

## Review

Graphify-Labs is a Python code knowledge-graph pipeline, not a desktop social-network analyst or a compatible graph library. Its current release notes describe dense-graph visualization controls including hull suppression, density-aware auto-hide, and alpha scaling. The same release emphasizes output-preserving performance changes and caching/memoization in analysis stages. Its architecture separates extraction, graph construction, clustering, analysis, reporting, and export into distinct stages.

Arch Notebook already has the directly relevant interactive safeguards: dense overview aggregation, deterministic navigator sampling, viewport route culling, prepared route/lane geometry reuse for painting and pointer picking, asynchronous community analysis, and Auto relationship labels that reduce detail above a visible-route threshold while retaining route rendering, picking, and full records in Connections. These are documented in the G4 roadmap and implemented in the chart rendering path. Applying Graphify's static-export controls wholesale would risk hiding multiedges that analysts need to select individually.

## Optimization candidates and decisions

| Candidate | Finding | Decision |
| --- | --- | --- |
| Density-aware route opacity or hull simplification | Graphify's dense-graph alpha/hull controls suggest a possible optional overview mode. Arch Notebook already culls offscreen routes and bounds labels; opacity alone may not lower geometry or hit-test cost. | **DEFER** until a matched visual/CPU benchmark shows a benefit and preserves route picking, crossings, direction markers, and focused records. |
| Hash-based simple-edge deduplication in community detection | Replaced ordered `BTreeSet` normalization with `HashSet` canonical-pair deduplication. No edge sort is needed: community neighbor counts are integer aggregated, candidate community IDs are explicitly sorted before scoring, and output groups are sorted before return. A permutation/duplicate regression checks stable membership and connected groups. | **IMPLEMENTED** after a release microbenchmark showed lower normalization medians across all three named 10k/100k fixtures. Full detector timing remains unmeasured against the prior implementation. |
| Per-node community scratch allocation | Reuse the neighbor-count `HashMap` and candidate `Vec` across nodes and sweeps instead of constructing fresh buffers for every non-isolate node. Capacity is retained for the largest neighborhood seen during the run. | **IMPLEMENTED**; full correctness and scale suites pass. No isolated allocation or end-to-end speedup is claimed yet. |
| Separate/cached graph stages | Graphify's staged pipeline supports explicit cache boundaries. Arch Notebook already caches chart analysis and rejects stale worker results after chart changes. | **KEEP CURRENT DESIGN**; investigate cache invalidation only with a reproducible repeated-analysis profile. |

## Acceptance evidence

| Gate | Result | Evidence |
| --- | --- | --- |
| Current detector behavior under alternate edge order | **PASS** | `community::tests::duplicate_heavy_edge_permutations_keep_partition_stable` joins the existing graph normalization, connectivity, and deterministic tie tests. `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline community::tests:: -- --test-threads=1` exited 0 (5 passed). |
| 10k / 100k worker responsiveness, debug | **PASS** | `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline large_community_analysis_runs_in_worker_for_10k_entities_and_100k_records -- --test-threads=1` exited 0 (1 passed, 4.07 s). |
| 10k / 100k worker responsiveness, release | **PASS** | `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline large_community_analysis_runs_in_worker_for_10k_entities_and_100k_records -- --test-threads=1` exited 0 (1 passed, 0.21 s test time; 3m41s compile). This exercises the changed production detector but is not a before/after comparison. |
| Edge normalization release microbenchmark | **PASS, isolated stage** | Reproducible standalone harness: `rustc -C opt-level=3 -C lto -o /tmp/community-edge-dedup scripts/benchmark-community-edge-dedup.rs && /tmp/community-edge-dedup`. 15 samples; medians: sparse 100k unique edges 8.094 ms tree / 7.066 ms hash (**1.146×**); 100k records / 10k unique reversed-duplicate edges 4.860 / 2.229 ms (**2.181×**); 100k hub records / 9,999 unique edges 5.199 / 2.017 ms (**2.578×**). It measures collection construction and dedup only, not UUID lookup, adjacency, partition sweeps, or UI. |
| Full release suite, hash dedup | **PASS** | `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` exited 0 (200 passed, 0 failed, 7 ignored; 21.47 s). |
| Full release suite, scratch reuse | **PASS** | Same command exited 0 (200 passed, 0 failed, 7 ignored; 20.90 s). This is a suite regression check, not a performance comparison. Ignored cases include two that require the Clinton case, absent at `/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json` in this session. |
| Formatting and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check` exited 0. |
| Current frame CPU/GPU performance | **OPEN** | Existing matched CPU culling evidence is recorded in [G4 culling A/B](G4-CULLING-AB-01-linux.md). GPU/compositor/presentation and native input remain unmeasured in this environment. |

## Recommendation

Do not import Graphify-Labs as a dependency. The hash-based simple-edge deduplication is retained based on the matched normalization microbenchmark and deterministic partition regressions. Reused scratch buffers are retained after full correctness and scale-suite checks, with allocation savings not yet quantified. The next optimization step is to instrument full `detected_communities` time separately from edge normalization on representative Clinton-sized and larger cases, then compare against the baseline commit. Consider optional density-aware opacity/hull rendering only after native visual and pointer-selection acceptance can run.

## Sources

- Graphify-Labs [v0.9.127 release notes](https://github.com/Graphify-Labs/graphify/releases): dense-graph hull/auto-hide/alpha controls and same-output performance work.
- Graphify-Labs [v8 architecture](https://github.com/Graphify-Labs/graphify/blob/v8/ARCHITECTURE.md): staged Python code-graph pipeline; used here as an architectural reference, not a compatible dependency.
