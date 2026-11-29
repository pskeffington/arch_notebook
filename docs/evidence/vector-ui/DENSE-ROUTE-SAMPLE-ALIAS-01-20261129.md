# Dense route sample aliasing repair — 2026-11-29

- **Task / owner:** Improve route diversity in bounded large-chart rendering / Codex implementation session.
- **Source:** `codex/ui-00-chart-nested-conditions`; candidate source commit `ce4d469cf6b34c7d44d410526706332db3bad8ba`.
- **Scope:** Deterministic dense relationship route selection, periodic-order regression, 10k/100k synthetic case, and Clinton corpus-derived local case. Aggregate metrics only; no entity names, identifiers, message text, or relationship row values are retained here.

## Change

The previous 24-route overview selected evenly spaced relationship indices. When relationship ordering repeated endpoint pairs periodically, those positions aliased and represented only 12 distinct unordered pairs (3 of 25 periodic classes) in the synthetic 100k-record fixture. The revised sampler keeps 12 evenly spaced anchors, fills the remaining route budget from a deterministic SplitMix64-seeded coprime-stride traversal, and sorts the result for stable paint order. Larger zoom budgets extend the same anchor and traversal sequence, so the lower-zoom set remains contained in the higher-zoom set. The existing focus and selected-record prioritization continues to operate within that route budget.

## Acceptance

| Check | Result | Evidence |
| --- | --- | --- |
| Parent regression reproduction | **FAIL as expected** | At `c052fc0e1c157e3eacb35373c85d2f41df439608`, the periodic-order coverage assertion failed; detached test exit code 101. The assertion required at least 12 of 25 periodic classes. |
| Candidate dense route regression | **PASS** | `dense_chart_auto_relationship_labels_preserve_routes_and_picking`; requires at least 12 periodic classes, deterministic output, route-budget bounds, and nested zoom samples. Included in the full Rust suite. |
| Full Rust suite | **PASS** | 124 passed, 0 failed, 3 ignored (commit `ce4d469cf6b34c7d44d410526706332db3bad8ba`). |
| Clinton topology regression | **PASS** | 2 tests passed, 0 failed; 48 sampled groups, 47 contact pairs, 1,315 represented records; aggregate crossings 23→3. |
| Optimized synthetic 10k/100k frame | **PASS** | 5 measured iterations per culling variant; median frame build 71.3 ms and 71.1 ms, median CPU tessellation 1.12 ms and 1.11 ms. |
| Optimized Clinton 2,813/6,173 frame | **PASS** | 5 measured iterations per culling variant; median frame build 17.0 ms and 17.1 ms, median CPU tessellation 0.87 ms for both variants. |
| Current installed build | **PASS** | Installed executable SHA-256 matches release build: `4df439b1ddcdd68ab4c392626f7ce6acdc0839e70cfe87d9d825dee928376f61`. Existing menu/Desktop launcher and icon acceptance remains passing. |
| Native screenshot and input review | **BLOCKED / not measured** | This execution context has no usable native capture/input bridge. Headless frame and tessellation measurements do not establish GPU presentation, compositor behavior, input latency, or FPS. |

## Aggregate route coverage

Each candidate has a 24-route budget at 1× zoom. Metrics are calculated locally from fixture endpoint references and report only counts.

| Fixture | Sampler | Distinct unordered pairs | Distinct endpoint entities | Top-10 degree entities represented | Periodic classes (mod 25) |
| --- | --- | ---: | ---: | ---: | ---: |
| Synthetic, 10,000 entities / 100,000 records | Evenly spaced parent | 12 | 24 | 2 | 3/25 |
| Synthetic, 10,000 entities / 100,000 records | Hybrid candidate | 18 | 36 | 2 | 12/25 |
| Clinton, 2,813 entities / 6,173 records | Evenly spaced parent | 24 | 40 | 7 | 13/25 |
| Clinton, 2,813 entities / 6,173 records | Hybrid candidate | 23 | 42 | 6 | 15/25 |

The synthetic periodic fixture gains six distinct endpoint pairs and nine periodic classes. Clinton retains one fewer unique pair and one fewer top-10 hub, while exposing two more endpoint entities. The route sample is deterministic and bounded; it is not a proxy-ranking algorithm. The separate topology analysis remains responsible for grouping and proxy summaries.

## Reproduction commands

```sh
CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target cargo test --locked --offline
ARCH_NOTEBOOK_CLINTON_CASE_PATH=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target cargo test --release --locked --offline clinton_case_topology -- --ignored --nocapture
ARCH_NOTEBOOK_CHART_RENDER_BENCH_CASE=/tmp/arch-notebook-dense-10k.case.json ARCH_NOTEBOOK_CHART_RENDER_BENCH_DATASET_LABEL='synthetic 10k/100k balanced sample release QA' ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=5 ARCH_NOTEBOOK_CHART_RENDER_BENCH_WARMUPS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target cargo test --release --locked --offline benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --nocapture
ARCH_NOTEBOOK_CHART_RENDER_BENCH_CASE=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json ARCH_NOTEBOOK_CHART_RENDER_BENCH_DATASET_LABEL='Clinton corpus-derived local case; balanced sample release QA' ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=5 ARCH_NOTEBOOK_CHART_RENDER_BENCH_WARMUPS=2 ARCH_NOTEBOOK_CHART_RENDER_BENCH_SHOW_ALL_LABELS=1 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target cargo test --release --locked --offline benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --nocapture
```

Commands and measured outputs are preserved outside the repository under `/tmp/arch-notebook-10k-hybrid-release.out` and `/tmp/arch-notebook-clinton-hybrid-release.out`; fixture hashes and aggregate evidence are in [the companion artifact](artifacts/LARGE-IMPORT-SHOW-ALL-LABEL-CAP-01-20261129.json).
