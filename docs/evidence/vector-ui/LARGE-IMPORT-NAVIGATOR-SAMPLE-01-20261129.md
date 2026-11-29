# LARGE-IMPORT-NAVIGATOR-SAMPLE-01 — dense chart navigator QA

## Handoff

- **Task / owner:** Large-scale chart UI/UX stress and repair / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline source:** `9eaa30c135f99a5173de0b740115f7d5b83f53e1`.
- **Candidate source:** `7d44399a7b86e8e6f89a617bc8adc6b1db637ccb`.
- **Scope:** Bound the dense-chart navigator paint work while keeping the main chart and analysis data complete.
- **Product path:** `src/main.rs`.

## Finding and repair

At 10,000 entities, the navigator painted every entity as a point in a 154×116 overview, even when almost all main-chart entities were outside the viewport. Extreme panning therefore retained 10,000 unnecessary overview shapes on top of the main chart's visible content.

The navigator now paints a deterministic sample capped at 1,200 entities on large charts. Small charts show every entity. The current selected entity, selected entities, and all members of focused groups up to 300 entities receive priority. When the sample omits overview points, the UI says `NAVIGATOR · SAMPLED · CLICK OR DRAG`. This sampling affects only the miniature overview: no chart entities or relationship records are dropped.

## Acceptance results

| Gate | Result | Evidence |
| --- | --- | --- |
| Bounded deterministic sampler and selection priority | **PASS** | `navigator_entity_sample_is_bounded_and_prioritizes_selection`; checks 5,000 entities, 1,200 cap, deterministic choices, priority, all-selected fallback, and complete small-chart display. |
| Production UI disclosure and complete chart | **PASS** | `dense_navigator_discloses_sampling_in_production_chart_ui`; checks sampled label, 1,201 underlying chart entities, and 1,200 navigator entries. |
| Full Rust suite | **PASS** | `cargo test --locked --offline`: 135 passed, 0 failed, 3 ignored. |
| Formatting and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check`, exit 0. |
| Dense 10k-entity / 100k-record headless benchmark | **PASS, CPU-only observation** | Release test profile, 1440×900, deterministic fixture, five warmups and 30 measured iterations per candidate route. Raw inputs and reports are in the [benchmark artifact](artifacts/LARGE-IMPORT-NAVIGATOR-SAMPLE-01-20261129.json), SHA-256 `88be663c84fbf5d0cf3e302f094356f83c3cc02e1111cf683e2df5b4f2bcab72`. |
| Extreme-pan visible shapes | **PASS, reduced work** | 10,250 → 1,450 clipped shapes (8,800 fewer, 85.9%); candidate runs repeat the 1,450 count. |
| Extreme-pan CPU tessellation | **PASS, reduced work** | Baseline median 0.600 ms; candidate medians 0.182 ms and 0.169 ms. These are headless CPU tessellation measurements, not GPU presentation time. |
| Frame-build speed | **INCONCLUSIVE** | Baseline 21.71 ms; candidate runs 23.60 ms and 21.93 ms. Sequential-run variance does not support a speedup or a repeatable regression claim. |
| Native pointer review and GPU/compositor presentation | **BLOCKED / NOT MEASURED** | Current session has no usable native compositor/input path or exposed GPU device. Headless tests do not measure interaction feel or input-to-display latency. |

Fixture hashes: neutral `8f7127eee91ab5ea912e0865755202f3b05b35d0347012774c056ddd948318a8`; extreme pan `96a6c4fcaa192a4f0f0cea83ecc246ecaf92b91df8c5400d5a7541a13df01c4c`.

## Clinton corpus and Qwen evidence status

The repository's [Clinton/Qwen evidence ledger](../sql-automation/CLINTON-CORPUS-QWEN-EVIDENCE-LEDGER-01-20261129.md) records bounded saved-SQL replay and redacted topology acceptance as **PASS**: 6,173 relationship rows, zero skipped rows or deltas, 2,813 entities, 643 communities, 945 cross-community contact rows, and 291 proxy candidates. This UI benchmark used a deterministic fictional dense fixture; it did not rerun or modify the Clinton corpus.

**Current-source topology UI recheck (2026-11-29): PASS.** On product source `7d44399a7b86e8e6f89a617bc8adc6b1db637ccb`, `ARCH_NOTEBOOK_CLINTON_CASE_PATH=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline clinton_case_topology -- --ignored --nocapture` exited 0 (2 passed). The sampled topology remained 48 groups, 47 contact pairs, and 1,315 represented records, with aggregate crossings 23→3. The paired production Chart-frame UI check measured topology-visible versus hidden frame-build medians of 67.15 ms and 63.04 ms, and CPU tessellation medians of 3.43 ms and 2.35 ms, respectively, at 1440×1600 over 20 frames after five warmups. This shows the visible pane's observed CPU cost in this run; it excludes topology computation, GPU, compositor, physical input latency, and FPS. The Clinton case was read for this test and not modified.

Qwen evidence remains scoped: the prior Clinton aggregate-only structural review is **PASS, bounded**, while Clinton PDF email-content inference is **BLOCKED** with no accepted result. The separate ten-document NARA batch is partial evidence and is not Clinton data. PDF extraction completeness and human content review remain unestablished.

## Handoff status

Navigator sampling and bounded CPU rendering work: **PASS** within the measured scope. Frame-build improvement: **INCONCLUSIVE**. Native interaction, GPU/compositor latency, Clinton content inference through Qwen, PDF completeness, and human content review: **OPEN/BLOCKED**. Keep the large chart and record data intact; re-run native and GPU checks when a usable host session is available.
