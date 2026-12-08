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
| Per-node community scratch allocation | Reuse the neighbor-count `HashMap` and candidate `Vec` across nodes and sweeps instead of constructing fresh buffers for every non-isolate node. Capacity is retained only while it is within four times the current node degree (minimum 16); oversized buffers reset before processing smaller neighborhoods. | **IMPLEMENTED**; full detector A/B and full release suite pass. The capacity guard avoids the hub-specific regression observed with unconditional reuse. |
| Separate/cached graph stages | Graphify's staged pipeline supports explicit cache boundaries. Arch Notebook already caches chart analysis and rejects stale worker results after chart changes. | **KEEP CURRENT DESIGN**; investigate cache invalidation only with a reproducible repeated-analysis profile. |
| Dense drag-start hit testing | egui begins a drag after the pointer crosses its threshold, so using the current pointer location for drag-start picking can miss the item under the original press. | **IMPLEMENTED**: hit-test at `press_origin()` and use the cached UUID index for entity lock lookup. The 100k/1m pointer stress now exercises press, threshold movement, drag, release, and neighbor stability; see [follow-up QA](GRAPHIFY-LABS-DRAG-100K-1M-QA-01-20261208.md). |
| Graphify v0.9.128 watch/reconcile caching | Latest upstream notes report one parse of the existing graph during reconcile, skipping Markdown link reconciliation when Markdown did not change, and indexing prior community membership during saved-label checks. | **KEEP CURRENT DESIGN**: Arch Notebook has revision-tagged worker results and chart/entity/analysis caches, but the Graphify work is in file-based incremental extraction. No equivalent hot path has been shown here; profile repeated case-load or saved-label work before changing cache boundaries. |

## Acceptance evidence

| Gate | Result | Evidence |
| --- | --- | --- |
| Current detector behavior under alternate edge order | **PASS** | `community::tests::duplicate_heavy_edge_permutations_keep_partition_stable` joins the existing graph normalization, connectivity, and deterministic tie tests. `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline community::tests:: -- --test-threads=1` exited 0 (5 passed). |
| 10k / 100k worker responsiveness, debug | **PASS** | `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline large_community_analysis_runs_in_worker_for_10k_entities_and_100k_records -- --test-threads=1` exited 0 (1 passed, 4.07 s). |
| 10k / 100k worker responsiveness, release | **PASS** | `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline large_community_analysis_runs_in_worker_for_10k_entities_and_100k_records -- --test-threads=1` exited 0 (1 passed, 0.21 s test time; 3m41s compile). This exercises the changed production detector but is not a before/after comparison. |
| Edge normalization release microbenchmark | **PASS, isolated stage** | Reproducible standalone harness: `rustc -C opt-level=3 -C lto -o /tmp/community-edge-dedup scripts/benchmark-community-edge-dedup.rs && /tmp/community-edge-dedup`. 15 samples; medians: sparse 100k unique edges 8.094 ms tree / 7.066 ms hash (**1.146×**); 100k records / 10k unique reversed-duplicate edges 4.860 / 2.229 ms (**2.181×**); 100k hub records / 9,999 unique edges 5.199 / 2.017 ms (**2.578×**). It measures collection construction and dedup only, not UUID lookup, adjacency, partition sweeps, or UI. |
| Full detector release A/B, scratch reuse | **PASS, synthetic** | Same reproducible harness against baseline commit `4eac26637a5d04a941a6646a41e0ed35468959c2` and candidate; 7 samples per run, 10 back-to-back runs per variant. Median-of-run-medians improved **10.2%** sparse 10k/100k, **3.8%** duplicate-heavy 10k/100k, **1.0%** hub-heavy 10k/100k, and **24.6%** synthetic Clinton-sized 2,813/6,173. Raw values and limitations: [JSON artifact](artifacts/COMMUNITY-DETECTION-SCRATCH-AB-20261207.json). The [benchmark harness](../../../benchmarks/community-detection/) was copied unchanged into a clean worktree at the baseline commit. |
| Full release suite, hash dedup | **PASS** | `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` exited 0 (200 passed, 0 failed, 7 ignored; 21.47 s). |
| Full release suite, capacity-aware scratch reuse | **PASS** | `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` exited 0 (201 passed, 0 failed, 7 ignored; 21.68 s). Ignored cases include two that require the Clinton case, absent at `/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json` in this session. |
| Formatting and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check` exited 0. |
| Current frame CPU/GPU performance | **OPEN** | Existing matched CPU culling evidence is recorded in [G4 culling A/B](G4-CULLING-AB-01-linux.md). GPU/compositor/presentation and native input remain unmeasured in this environment. |
| Dense pointer drag, 100k / 1m | **PASS, headless CPU** | [Pointer stress evidence](GRAPHIFY-LABS-DRAG-100K-1M-QA-01-20261208.md): drag update 6.702 ms; same run completed navigator pan/zoom/selection and 1m-link expansion with a 10.024 ms maximum progress frame. Full suite: 202 passed, 0 failed, 9 ignored. Native presentation and Clinton-corpus behavior remain open. |

## Current upstream check — 2026-12-08

Graphify-Labs v0.9.128 is the current upstream release at this check. Its performance notes focus on avoiding repeated work in incremental file-graph reconciliation. The visually relevant dense-graph controls remain in v0.9.127: a self-contained Canvas 2D export for large graphs was introduced earlier in v0.9.121, while v0.9.127 added optional hull suppression, density-based auto-hide, and alpha scaling. These are code-graph export features; Arch Notebook is a local interactive relationship analyst whose multiedges and record provenance must remain individually inspectable. Retain the current Rust/egui renderer and measure native presentation before considering a rendering-mode change.

## Recommendation

Do not import Graphify-Labs as a dependency. Hash-based simple-edge deduplication and capacity-aware scratch reuse are retained based on matched release measurements and deterministic partition regressions. The synthetic full-detector A/B shows improvement across sparse, duplicate-heavy, hub-heavy, and Clinton-sized workloads; the actual Clinton case must still be rerun when its file is mounted. Consider optional density-aware opacity/hull rendering only after native visual and pointer-selection acceptance can run.

## Sources

- Graphify-Labs [v0.9.128 release notes](https://github.com/Graphify-Labs/graphify/releases): current incremental reconcile caching and same-output performance work.
- Graphify-Labs [v0.9.127 release notes](https://github.com/Graphify-Labs/graphify/releases/tag/v0.9.127): dense-graph hull/auto-hide/alpha controls.
- Graphify-Labs [v0.9.121 release notes](https://github.com/Graphify-Labs/graphify/releases/tag/v0.9.121): large-graph Canvas 2D export with deterministic community packing, viewport culling, and sparse low-zoom labels.
- Graphify-Labs [v8 architecture](https://github.com/Graphify-Labs/graphify/blob/v8/ARCHITECTURE.md): staged Python code-graph pipeline; used here as an architectural reference, not a compatible dependency.
