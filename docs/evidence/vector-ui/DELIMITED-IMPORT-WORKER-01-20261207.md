# DELIMITED-IMPORT-WORKER-01 · Desktop large CSV/TSV import — 2026-12-07

## Handoff

- **Task / owner:** Large-import UI/UX responsiveness repair and scale QA / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline source:** `8017038697488c10623b1cc4557bbd05bc2e6426`.
- **Scope:** Desktop CSV/TSV row processing and case construction, progress, cancellation, stale-chart protection, and acceptance tests. CLI and bounded document-packet/import-exchange flows retain synchronous paths for now.
- **Measurement boundary:** Optimized headless native app update path. Does not measure physical display presentation or GPU/compositor performance.

## Finding and repair

After the import wizard inspection completed, clicking **Import** synchronously parsed every row, validated mappings and identities, built entity and relationship records, indexed duplicates, and checked the final imported identity set on the UI thread. Large files could freeze the desktop after the preview appeared ready.

The preparation stage is now isolated from `App` state and runs in a worker for desktop CSV/TSV imports. The menu reports processed rows, offers cancellation, and prevents overlapping imports. Cancellation and parse failures leave the current chart unchanged. A successful result applies only while the initiating case path, chart ID, and graph revision still match; otherwise the worker result is discarded. The mutation step remains on the UI thread so the case changes atomically after validation.

## Acceptance

| Check | Result | Evidence |
| --- | --- | --- |
| Desktop import keeps the case unchanged while preparation runs, then applies validated data | **PASS** | `desktop_delimited_import_runs_in_worker_and_keeps_case_until_accepted` |
| Stale chart result is rejected | **PASS** | Same test switches to another chart before completion and verifies the new chart remains empty |
| Cancellation during large processing preserves the case | **PASS** | `desktop_delimited_import_cancel_keeps_large_case_unchanged`, 100,000 relationship rows |
| 50k entity / 500k relationship desktop import | **PASS** | Opt-in optimized acceptance processed 550,000 rows; 29,427,833-byte CSV; 50,000 entities and 500,000 links; worker plus apply 1,948 ms; progress reached 550,000; maximum measured headless update frame 13.541 ms. Raw output: [`delimited-import-50k-500k-desktop-20261207.log`](artifacts/delimited-import-50k-500k-desktop-20261207.log). |
| Full locked offline suite | **PASS** | Follow-up run after dialog reachability fix: exit 0; 192 passed, 0 failed, 7 ignored; 83.46 s. Raw checks: [`import-wizard-regression-checks-20261207.log`](artifacts/import-wizard-regression-checks-20261207.log). |
| Existing-chart merge snapshot cost | **SUPERSEDED / PASS** | The follow-up moved merge snapshots into bounded UI update batches. See [existing-chart merge snapshot QA](EXISTING-CHART-MERGE-SNAPSHOT-01-20261207.md) and its [50k/500k run log](artifacts/existing-chart-merge-50k-500k-20261207.log). |
| Interchange import final materialization | **OPEN** | GraphML/KML/ANX currently call the shared importer synchronously after parsing; this worker change covers direct desktop CSV/TSV import. |
| Native display/GPU/compositor | **NOT MEASURED** | Headless UI only. |

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline desktop_delimited_import_applies_50k_entities_and_500k_links_from_worker -- --ignored --nocapture
```

The test generates a fictional CSV under the system temp directory and removes it after acceptance. Artifact SHA-256: `e4a0cb7007a8d21f49b2d4da40f2087dd9b01edf891e69bf01c7816fb723505c`.

## Next action

Validate the wizard using real native display and pointer input when a compositor session is available; headless checks do not confirm compositor presentation or GPU performance.

## Import wizard reachability follow-up — 2026-12-07

The 50k/500k acceptance now drives the visible **Import… → Import CSV/TSV** menu action, waits for asynchronous inspection, scrolls the import design dialog to **Import into new chart**, clicks it, and renders the processing frames. This caught a genuine 900px viewport defect: the dialog had no bounded scrollable content, leaving the final action below the visible window. The dialog now caps its height to the available screen and provides vertical scrolling, keeping the final controls reachable.

| Check | Result | Evidence |
| --- | --- | --- |
| Toolbar menu opens CSV import inspection | **PASS** | `desktop_delimited_import_applies_50k_entities_and_500k_links_from_worker` |
| Import wizard action can be reached by scrolling at 1000×650 | **PASS** | Same test; the wizard renders at compact size, and the scroll pointer is positioned over a visible mapping field |
| Full 50k entity / 500k relationship import through visible UI actions | **PASS** | 29,427,833-byte CSV; 550,000 rows scanned; 50,000 entities and 500,000 links applied; 2,053 ms worker plus apply; maximum measured headless update 14.368 ms. Raw log: [`import-wizard-compact-50k-500k-20261207.log`](artifacts/import-wizard-compact-50k-500k-20261207.log). |
| Native display presentation | **NOT MEASURED** | Headless rendering does not measure physical display presentation or GPU/compositor performance. |
| Release build check after dialog fix | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --release --locked --offline`: exit 0; 6.19 s. Raw checks: [`import-wizard-regression-checks-20261207.log`](artifacts/import-wizard-regression-checks-20261207.log). |
| Full optimized suite after chart and import UX changes | **PASS** | `cargo test --release --locked --offline`: 192 passed, 0 failed, 7 ignored; 13.55 s. The release check passed in 6.06 s. See [current candidate checks](artifacts/chart-startup-full-release-20261207.log). |

Reproduction is the release-mode command above. The test creates and removes its fictional CSV under the system temporary directory.

## Current branch large-import rerun

The release-mode 50k/500k acceptance was rerun on the current branch. It passed with a 29,427,833-byte CSV, 550,000 rows processed, 50,000 entities, and 500,000 links. Worker plus UI apply took 2,025 ms; worst measured complete headless poll frame was 9.648 ms. See the [current run log](artifacts/import-wizard-large-run-20261207.log). The test covers new-chart import; this rerun does not include existing-chart merge snapshot time or native display/GPU presentation.
