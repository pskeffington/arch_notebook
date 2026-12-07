# Graphify-Labs optimization review — 2026-12-07

## Handoff

- **Task / owner:** Review Graphify-Labs for optimization ideas relevant to large Arch Notebook charts / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source commit:** `947b64e58cadee93dc17086417d3a37df8ebafc5`.
- **Scope:** Compare current Graphify-Labs release notes and architecture with Arch Notebook's large-chart grouping, rendering, and interaction paths. No dependency or algorithm port.

## Review

Graphify-Labs is a Python code knowledge-graph pipeline, not a desktop social-network analyst or a compatible graph library. Its current release notes describe dense-graph visualization controls including hull suppression, density-aware auto-hide, and alpha scaling. The same release emphasizes output-preserving performance changes and caching/memoization in analysis stages. Its architecture separates extraction, graph construction, clustering, analysis, reporting, and export into distinct stages.

Arch Notebook already has the directly relevant interactive safeguards: dense overview aggregation, deterministic navigator sampling, viewport route culling, prepared route/lane geometry reuse for painting and pointer picking, asynchronous community analysis, and Auto relationship labels that reduce detail above a visible-route threshold while retaining route rendering, picking, and full records in Connections. These are documented in the G4 roadmap and implemented in the chart rendering path. Applying Graphify's static-export controls wholesale would risk hiding multiedges that analysts need to select individually.

## Optimization candidates and decisions

| Candidate | Finding | Decision |
| --- | --- | --- |
| Density-aware route opacity or hull simplification | Graphify's dense-graph alpha/hull controls suggest a possible optional overview mode. Arch Notebook already culls offscreen routes and bounds labels; opacity alone may not lower geometry or hit-test cost. | **DEFER** until a matched visual/CPU benchmark shows a benefit and preserves route picking, crossings, direction markers, and focused records. |
| Hash-based simple-edge deduplication in community detection | Current detector uses `BTreeSet<(usize, usize)>`, which both deduplicates and yields deterministic adjacency order. Replacing it with a `HashSet` then sorting unique edges is only a hypothesis; it adds a sort and may not improve end-to-end worker latency. | **DEFER** pending matched release-profile measurements on sparse, duplicate-heavy, and high-degree 10k/100k and representative Clinton-size inputs. No unmeasured source change retained. |
| Separate/cached graph stages | Graphify's staged pipeline supports explicit cache boundaries. Arch Notebook already caches chart analysis and rejects stale worker results after chart changes. | **KEEP CURRENT DESIGN**; investigate cache invalidation only with a reproducible repeated-analysis profile. |

## Acceptance evidence

| Gate | Result | Evidence |
| --- | --- | --- |
| Current detector behavior under alternate edge order | **PASS** | A temporary candidate regression permuted and duplicated edges; output membership remained stable. Existing detector tests also passed (5 passed, 0 failed). The test-only candidate was not retained because it did not measure performance. |
| Dense worker responsiveness | **PASS** | `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline large_community_analysis_runs_in_worker_for_10k_entities_and_100k_records -- --test-threads=1` exited 0 (1 passed, 4.42 s). This validates the current worker contract, not a before/after speedup. |
| Formatting and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check` exited 0. |
| Current frame CPU/GPU performance | **OPEN** | Existing matched CPU culling evidence is recorded in [G4 culling A/B](G4-CULLING-AB-01-linux.md). GPU/compositor/presentation and native input remain unmeasured in this environment. |

## Recommendation

Do not import Graphify-Labs as a dependency. For the next optimization pass, add a same-binary benchmark around `detected_communities` that reports edge-normalization time separately from the full algorithm and worker completion. Compare current ordered-set deduplication with hash-plus-sort on identical sparse, duplicate-heavy, hub-heavy, and Clinton-sized data. Retain a change only if partition identity and connectivity checks pass and repeated release-profile measurements show a stable improvement. Consider optional density-aware opacity/hull rendering only after native visual and pointer-selection acceptance can run.

## Sources

- Graphify-Labs [v0.9.127 release notes](https://github.com/Graphify-Labs/graphify/releases): dense-graph hull/auto-hide/alpha controls and same-output performance work.
- Graphify-Labs [v8 architecture](https://github.com/Graphify-Labs/graphify/blob/v8/ARCHITECTURE.md): staged Python code-graph pipeline; used here as an architectural reference, not a compatible dependency.
