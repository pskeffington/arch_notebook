# Distinct-arc topology compression

- **Task / owner:** Align detected communities and viewport compression with distinct-pair graph topology / Codex
- **Branch:** `codex/ui-00-chart-nested-conditions`
- **Baseline:** `65ab1a0109283db217f796990e8df609baeb7bca`
- **Scope:** Make directed modularity at both hierarchy and screen-compression levels use unique ordered entity arcs; preserve relationship-record volume as a separate activity measure.
- **Changed paths:** `src/community.rs`, `src/main.rs`, `README.md`, this report, and the run logs under `artifacts/`.

## Finding

The dense graph already drew edge strength and ranked ties by distinct endpoint pairs, and it kept record totals separately. The community detector and the final screen-cell coarsener still used repeated records as extra modularity weight. Thus repeated messages between the same entities could change community membership and node merges even when the visible structural edge strength did not change.

## Change

Structural weights now count unique directed arcs. A directed endpoint pair contributes one arc; an undirected pair contributes one arc in each direction. Duplicate records, including repeated undirected and reciprocal records, do not increase structural weight. At quotient levels, unique arc weights aggregate across child groups. At the viewport-coarsening level, directed modularity gain and conductance use the same deduplicated directional arc counts.

The interaction summaries retain record counts, direction-specific record counts, unordered distinct endpoint-pair counts, and distinct directed-arc counts separately. Repeated records remain available in activity totals, hover details, and Connections. Community and analysis-method disclosures now describe the distinct-arc model.

This does not replace the deterministic local-move heuristic with Louvain or Leiden, expose a resolution control, or provide a formal sparsifier guarantee. It aligns its structural edge measure with the distinct-pair topology shown in the graph.

## Verification

| Check | Result |
|---|---|
| Directed hierarchy: two dense modules with one bridge repeated 100 times | **PASS**, same partition at every hierarchy level |
| Production analysis: duplicate bridge records preserve groups and layout while cross-community record totals increase | **PASS** |
| Analyst method card and exported report disclose distinct-arc grouping and separate record activity | **PASS**, 2 focused regressions |
| Directed community tests | **PASS**, 13 passed, 0 failed |
| Directed screen-compression tests | **PASS**, 4 passed, 0 failed |
| Full locked/offline debug suite | **PASS**, 284 passed, 0 failed, 22 ignored; 87.39 s |
| Release production hierarchy, 100k entities / 1m links | **PASS**, levels `[50,000, 8]`; all entities represented; cold/warm quotient frames 8.164 / 2.784 ms; 43,460 distinct boundary pairs and records |
| Release duplicate-heavy hub graph, 100k entities / 1m records | **PASS**, 100k unique endpoint pairs plus 900k repeated records; 100 structural communities and 100 visible quotient nodes/edges; all 100 hubs and articulation roles retained; cold/warm frames 14.162 / 3.603 ms; peak RSS 801,600 KiB |
| Release quotient rendering, 100k entities / 1m links / 10k injected groups | **PASS**, 113 visible nodes / 240 edges; maximum preparation frame 7.855 ms and maximum warmed frame 2.114 ms. This is a renderer stress with injected groups, not a detector result. |
| Formatting and whitespace | **PASS**, `cargo fmt --all -- --check` and `git diff --check` |

The first full-suite run after changing the semantics failed two tests whose fixtures still supplied only record counts or expected duplicate records to change membership. The fixtures were updated to specify unique arc weights and to assert that structural groups remain stable while activity counts grow. The complete suite then passed.

## Reproducible commands

```text
cargo fmt --all -- --check
git diff --check
CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-validation-target cargo test --locked --offline
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-validation-target cargo test --release --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-validation-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-validation-target cargo test --release --locked --offline tests::hub_skew_and_parallel_records_preserve_structural_topology_at_scale -- --ignored --exact --nocapture --test-threads=1
```

Run logs: [full suite](artifacts/DISTINCT-ARC-FULL-SUITE-20261215.log), [hierarchy scale](artifacts/DISTINCT-ARC-HIERARCHY-100K-1M-20261215.log), [quotient renderer](artifacts/DISTINCT-ARC-QUOTIENT-100K-1M-20261215.log), and [duplicate-heavy hub scale](artifacts/DISTINCT-ARC-HUB-100K-1M-20261215.log).

SHA-256: full suite `41afccb4e731042c04c3e84ff1ec5dd327dc691a0b87ecac18749464f7a32d3a`; hierarchy `c61f1242b8c75ca8b02f921a1c71ae4b4ffc361e0345ad3465aa1b312de12579`; quotient `f2123295cadf547f9b503db9c4e69b8a3b3e5ea23f5f9c70b673eb52a0d9f981`; hub `1f1fb5b3d0db18ce35c37bf885f53c865f0ce4afe216af4a4e8636a3bb45342d`.

## Acceptance and remaining work

- Structural communities and screen compression use distinct ordered arcs: **PASS**.
- Record frequency remains separately available for analyst review: **PASS** in interaction summaries and duplicate-heavy stress.
- 100k / 1m generated-data scale: **PASS** for hierarchy, quotient rendering, and a 900k-repeat hub case.
- Fresh Clinton-corpus validation: **BLOCKED** because the previously documented PDF, case JSON, and database are absent from the unmounted research share.
- Native visual review and GPU/compositor timing: **UNVERIFIED**.

This closes the distinct-record-weighting mismatch only. It does not complete the broader large-scale UI/UX QA goal or release readiness.
