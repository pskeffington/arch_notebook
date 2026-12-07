# CASE-OPEN-BROWSER-ASYNC-01 — asynchronous case browser and 100k/1m open QA

## Handoff

- **Task / owner:** Stress and repair File → Open case UX for large folders and large case files / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline source:** `1997d7253ed9d88994cbe6ff6359625ad6466269`.
- **Candidate source:** `7e33e28a884b1df50005444c735118af78a10fc5`.
- **Changed product path:** `src/main.rs` (commits `fc3550f`, `6561a4f`, `d73080d`, and `7e33e28`).
- **Large fixture:** generated deterministically by the ignored acceptance test; 100,000 entities, 1,000,000 links, 455,593,839 bytes; SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`. The test removes its temporary case directory through a drop guard.
- **Measurement boundary:** headless desktop UI and CPU work. GPU, compositor, native window interaction, and physical frame pacing are not established by these results.

## Reproduced issue and repair

The File → Open case picker synchronously enumerated folders, checked each entry’s directory metadata, checked whether the selected path was a file during every UI frame, and probed the current path before opening. On a busy or network-mounted directory these operations could block the UI before the asynchronous case loader started.

Folder scanning and directory checks now run on a worker. The picker shows a loading indicator, reports folder errors, and discards stale results if the folder field changes during a scan. Listing remains bounded to 20,000 scanned entries and 2,000 displayed matches. The picker chooses its initial folder from the current path shape without filesystem metadata probes. The Open button checks only the `.json` extension in the UI; the case-load worker validates and reads the selected path.

The first complete chart frame also built a 100,000-entry entity-ID index synchronously even though the dense geometry worker was already visiting those entities. That index and the condensed entity overview are now assembled by the same worker and installed with its position result, moving the large aggregation off the UI thread. Dense route lane geometry previously scanned every entity position to detect coincident routes although only a small sampled route set is painted; it now checks the endpoints in that route sample. Existing coincident-route and exact-picking regressions remain green.

## Acceptance results

| Gate | Result | Evidence |
| --- | --- | --- |
| Large directory scan stays off the UI thread and bounds output | **PASS** | `case_picker_scans_large_folders_off_the_ui_thread_and_bounds_results`: 2,100 JSON entries; request immediately dispatches a worker; result contains 2,000 entries and marks truncation. |
| Stale scan does not leave the spinner active | **PASS** | `case_picker_discards_stale_folder_results_without_leaving_spinner_active`: changing the folder field before applying a scan discards stale entries and clears loading. |
| Dense geometry worker publishes index and overview | **PASS** | Geometry worker, dense overview, selection, and focus cache regressions pass. The worker returns both the index and overview; stale selection/focus snapshots are discarded. |
| Dense route collision detection stays within rendered sample | **PASS** | Coincident-position route and exact-picking regression passes after endpoint-only collision detection. |
| File menu, unsaved-change, compact-window, cancellation, invalid-file, and loading-overlay behaviors | **PASS** | Existing headless interaction regressions passed in the full suite. |
| Full Rust suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`: exit 0; 182 passed, 0 failed, 4 ignored; 66.68 s on candidate `d73080d`. |
| Release workspace check | **PASS** | `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target cargo check --release --locked --offline`: exit 0 on candidate `7e33e28`. |
| Formatting and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check`: exit 0. |
| 100k / 1m File → Open, optimized | **PASS, three runs under target** | Self-contained ignored test, generated 455,593,839-byte fictional case (SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`). Three optimized runs passed, each enforcing a <16.7 ms target: load 1,995/2,035/1,985 ms; loading frame 3/3/3 ms; first canvas 15.457/12.618/12.806 ms; geometry wait 41/24/24 ms; first frame containing `DENSE OVERVIEW` 10.912/12.275/11.811 ms. Earlier 16.341 ms and 7.99–9.11 ms readings are withdrawn because the prior test timed a warm repaint. |
| Chart phase diagnostics | **PASS, CPU only** | [Three current-candidate raw phase traces](artifacts/CASE-OPEN-100K-1M-20261207.jsonl), SHA-256 `9888c1742712c9b70b1bd55c1b58567e7357c0bde13ef9007fa8480ea14eac63`. Across all three: chart preparation max 1.373 ms, canvas submit max 4.741 ms, entity paint max 0.383 ms. Diagnostics describe CPU work, not physical frame presentation. |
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

Large-folder browser responsiveness, bounded listing, stale-result handling, worker-side index/overview preparation, and corrected optimized first-overview frame timing: **PASS** within the measured headless scope. All three 100k/1m first-overview frames were below 16.7 ms and the acceptance test now enforces that limit. Native input, GPU, and compositor review remain **OPEN / NOT MEASURED**. The separate large focused-group render benchmark still records a cold first update above target; see [focused-chart stress QA](LARGE-FOCUS-GROUP-OVERVIEW-01-20261207.md).
