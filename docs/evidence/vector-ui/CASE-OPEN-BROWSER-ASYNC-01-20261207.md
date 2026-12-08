# CASE-OPEN-BROWSER-ASYNC-01 — asynchronous case browser and 100k/1m open QA

## Handoff

- **Task / owner:** Stress and repair File → Open case UX for large folders and large case files / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline source:** `1997d7253ed9d88994cbe6ff6359625ad6466269`.
- **Candidate source:** `48fc86f7ae47d21d284109c4e52b9c1d1263613f` (includes compact-window picker recovery and large-case open-confirmation regressions).
- **Changed product path:** `src/main.rs` (commits `fc3550f`, `6561a4f`, `d73080d`, `7e33e28`, and `6cf457a`).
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
| Compact File → Open error and recovery | **PASS** | `compact_case_picker_reports_bad_folder_and_recovers_after_go`: opens through File menu at 1000×650, displays missing-folder error with Cancel available, then navigates with Go and lists an uppercase `.JSON` case inside the viewport. |
| Compact large-case open confirmation | **PASS** | `compact_file_open_confirmation_keeps_large_unsaved_case_reachable`: end-to-end File menu and picker flow with 10,000 active entities and an unsaved edit at 1000×650. The warning text, Continue, and Cancel remain in viewport; Cancel preserves the case and unsaved note. |
| Full Rust suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`: exit 0; 184 passed, 0 failed, 4 ignored; 63.45 s on candidate `48fc86f`. |
| Release workspace check | **PASS** | `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target cargo check --release --locked --offline`: exit 0 on candidate `786d61d`. |
| Formatting and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check`: exit 0. |
| 100k / 1m File → Open at 1440×900 | **PASS, four runs under target** | Self-contained ignored test, generated 455,593,839-byte fictional case (SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`). Four optimized runs passed, each enforcing <16.7 ms: load 1,995/2,035/1,985/1,890 ms; loading frame 3/3/3/3 ms; first canvas 15.457/12.618/12.806/15.338 ms; geometry wait 41/24/24/23 ms; first frame containing `DENSE OVERVIEW` 10.912/12.275/11.811/11.087 ms. Earlier 16.341 ms and 7.99–9.11 ms readings are withdrawn because the prior test timed a warm repaint. |
| 100k / 1m File → Open at 1000×650 | **PASS, two repeat runs under target** | Full picker, loading, and first-overview flow was exercised in the compact viewport. Load 1,902/1,924 ms; loading frame 3/3 ms; first canvas 12.526/12.948 ms; geometry wait 23/24 ms; first complete overview frame 11.037/12.385 ms. Both runs enforce <16.7 ms. This is a headless layout/input flow, not a native screenshot review. |
| Chart phase diagnostics | **PASS, CPU only** | [Six current-candidate raw phase traces](artifacts/CASE-OPEN-100K-1M-20261207.jsonl), SHA-256 `a433db52738f630314b0553cbc14be4295152b3dda58b3d8b7ba06978eef9c3a`. Across all six: chart preparation max 1.373 ms, canvas submit max 4.742 ms, entity paint max 0.383 ms. Diagnostics describe CPU work, not physical frame presentation. |
| Native display / GPU / compositor | **BLOCKED / NOT MEASURED** | The Codex sandbox cannot connect to the Linux display (`wayland-info`: “failed to create display: Operation not permitted”; `xwininfo` cannot open `:0`). Native visual inspection, actual menu input, GPU use, and physical presentation timing remain unverified. |

## Reproduction

The opt-in test generates a deterministic fictional case, opens it through File → Open, waits for dense chart geometry, measures the first complete frame, and removes the generated case directory.

## Current-head picker recovery rerun — 2026-12-07

- **Source:** `57e0b4db06853a85ed542557f42e7bedef0ab80b` (`codex/ui-00-chart-nested-conditions`; local and origin tracking refs matched before these checks).
- **Large-folder, stale-scan, worker-failure, and compact recovery coverage:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline case_picker_ -- --nocapture` — exit 0, 6 passed, 0 failed.
- **Compact-window large active case with unsaved changes:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline compact_file_open_confirmation_keeps_large_unsaved_case_reachable -- --nocapture` — exit 0, 1 passed.
- **Cancelled load preserves active case and path:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline case_load_ -- --nocapture` — exit 0, 1 passed.
- These checks exercise headless UI state and input. They do not replace native display interaction or visual review.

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

Large-folder browser responsiveness, bounded listing, stale-result handling, worker-side index/overview preparation, and corrected optimized first-overview frame timing: **PASS** within the measured headless scope. All four 100k/1m first-overview frames were below 16.7 ms and the acceptance test now enforces that limit. Native input, GPU, and compositor review remain **OPEN / NOT MEASURED**. See [focused-chart stress QA](LARGE-FOCUS-GROUP-OVERVIEW-01-20261207.md).

## Exact-head rerun on `bb47dea`

The opt-in File → Open flow was rerun at a compact 1000×650 viewport with continuous loading-frame rendering. The generated 455,593,839-byte, 100k-entity/1m-link fixture opened successfully: load worker 2,164 ms, 413 loading updates with a maximum of 0.581 ms, first canvas update 11.144 ms, geometry wait 22 ms, and first complete dense overview update 11.560 ms. **PASS**, 1 passed, 0 failed; every measured loading update and the first complete overview update passed the 16.7 ms CPU target. See the [exact-head run report](FILE-OPEN-MILLION-EXACT-HEAD-01-20261207.md) and [raw output](artifacts/file-open-million-exact-head-20261207.log). Native presentation remains unmeasured; see [native launch probe](artifacts/native-desktop-launch-probe-20261207.log).


## Current branch follow-up — cancel control and optimized 100k/1m rerun

The loading overlay now includes **Cancel opening case**, with a regression confirming that cancellation preserves the active case and restores its active path. The full offline suite passed (193 passed, 0 failed, 7 ignored). The exact 100k/1m stress flow was repeated at 1000×650 in the optimized profile: 2,074 ms load, 397 loading updates (maximum 0.740 ms), first canvas 7.886 ms, first dense overview 9.711 ms; **PASS**, each measured update below 16.7 ms. The same opt-in test in debug mode measured 51.482 ms for the first dense overview and failed the performance assertion; the supported performance evidence uses the optimized release profile. See [cancel and optimized rerun report](FILE-OPEN-MILLION-CANCEL-01-20261207.md) and [raw output](artifacts/file-open-million-cancel-20261207.log). Native desktop visual review, GPU, and compositor presentation remain unmeasured.

## Compact malformed-file recovery check

The additional `compact_file_open_failure_keeps_case_and_exposes_recovery_controls` flow runs File → Open at 1000×650, selects a malformed JSON fixture, waits for the background loader to fail, and confirms the active case/path remain intact while the File/Open controls and `LOAD FAILED` feedback stay visible. It passed (1 passed, 0 failed). The existing malformed-open and loading-overlay regressions also passed separately; release check and whitespace validation passed. The generated fixture is removed by the test cleanup guard.
