# CASE-OPEN-BROWSER-ASYNC-01 — asynchronous case browser and 100k/1m open QA

## Handoff

- **Task / owner:** Stress and repair File → Open case UX for large folders and large case files / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline source:** `1997d7253ed9d88994cbe6ff6359625ad6466269`.
- **Candidate source:** pending code commit for this evidence update.
- **Changed product path:** `src/main.rs`.
- **Large fixture:** generated deterministically by the ignored acceptance test; 100,000 entities, 1,000,000 links, 455,593,839 bytes; SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`. The test removes its temporary case directory through a drop guard.
- **Measurement boundary:** headless desktop UI and CPU work. GPU, compositor, native window interaction, and physical frame pacing are not established by these results.

## Reproduced issue and repair

The File → Open case picker synchronously enumerated folders, checked each entry’s directory metadata, checked whether the selected path was a file during every UI frame, and probed the current path before opening. On a busy or network-mounted directory these operations could block the UI before the asynchronous case loader started.

Folder scanning and directory checks now run on a worker. The picker shows a loading indicator, reports folder errors, and discards stale results if the folder field changes during a scan. Listing remains bounded to 20,000 scanned entries and 2,000 displayed matches. The picker chooses its initial folder from the current path shape without filesystem metadata probes. The Open button checks only the `.json` extension in the UI; the case-load worker validates and reads the selected path.

The first complete chart frame also built a 100,000-entry entity-ID index synchronously even though the dense geometry worker was already visiting those entities. That index and the condensed entity overview are now assembled by the same worker and installed with its position result, moving the large aggregation off the UI thread.

## Acceptance results

| Gate | Result | Evidence |
| --- | --- | --- |
| Large directory scan stays off the UI thread and bounds output | **PASS** | `case_picker_scans_large_folders_off_the_ui_thread_and_bounds_results`: 2,100 JSON entries; request immediately dispatches a worker; result contains 2,000 entries and marks truncation. |
| Stale scan does not leave the spinner active | **PASS** | `case_picker_discards_stale_folder_results_without_leaving_spinner_active`: changing the folder field before applying a scan discards stale entries and clears loading. |
| Dense geometry worker publishes index and overview | **PASS** | The geometry worker now returns both values; full suite and the dense overview interaction regression pass. The optimized 100k timing is not yet verified. |
| File menu, unsaved-change, compact-window, cancellation, invalid-file, and loading-overlay behaviors | **PASS** | Existing headless interaction regressions passed in the full suite. |
| Full Rust suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`: exit 0; 182 passed, 0 failed, 4 ignored; 65.26 s. |
| Release workspace check | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --release --locked --offline`: exit 0 on the current source. |
| Formatting and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check`: exit 0. |
| 100k / 1m File → Open, optimized | **BLOCKED** | The corrected test times the first frame containing the dense overview. The release test process disappeared without returning a result while `/tmp` was 93% full (1.3 GB free). No current-candidate stress result is claimed. Earlier 16.341 ms and 7.99–9.11 ms “complete frame” readings are withdrawn because they timed a later warm repaint. |
| Chart phase diagnostics | **STALE / NOT EVIDENCE FOR CANDIDATE** | [Retained raw phase trace](artifacts/CASE-OPEN-100K-1M-20261207.jsonl), SHA-256 `94ea21db5750e618ba920848635e18bfad69c95473dc452036853571b14a934d`. It predates the overview-worker change and records CPU work only. |
| Native display / GPU / compositor | **NOT MEASURED** | Headless UI output does not substitute for native visual review or physical presentation timing. |

## Reproduction

The opt-in test generates a deterministic fictional case, opens it through File → Open, waits for dense chart geometry, measures the first complete frame, and removes the generated case directory.

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --release --locked --offline
```

Optimized end-to-end run with phase diagnostics:

```sh
ARCH_NOTEBOOK_CHART_DIAGNOSTICS=/tmp/case-open-100k-1m.jsonl \
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
cargo test --release --locked --offline \
  file_menu_opens_and_renders_100k_entity_1m_link_case -- --ignored --nocapture
```

## Handoff status

Large-folder browser responsiveness, bounded listing, stale-result handling, and worker-side index/overview preparation: **PASS** at unit/full-suite scope. Corrected optimized 100k/1m File → Open timing is **BLOCKED** by the incomplete test process and constrained temporary storage; rerun after recovering build space. The prior first-complete-frame timing is withdrawn. Native input, GPU, and compositor review remain **OPEN / NOT MEASURED**. The separate large focused-group render benchmark still records a cold first update above target; see [focused-chart stress QA](LARGE-FOCUS-GROUP-OVERVIEW-01-20261207.md).
