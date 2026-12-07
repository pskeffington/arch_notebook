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
| Full locked offline suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`: exit 0; 189 passed, 0 failed, 6 ignored; 81.23 s |
| Existing-chart merge snapshot cost | **OPEN / NOT MEASURED** | For merge mode, current entities and links are cloned before worker dispatch. The stress run selects a new chart and therefore does not measure that synchronous copy cost. |
| Interchange import final materialization | **OPEN** | GraphML/KML/ANX currently call the shared importer synchronously after parsing; this worker change covers direct desktop CSV/TSV import. |
| Native display/GPU/compositor | **NOT MEASURED** | Headless UI only. |

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline desktop_delimited_import_applies_50k_entities_and_500k_links_from_worker -- --ignored --nocapture
```

The test generates a fictional CSV under the system temp directory and removes it after acceptance. Artifact SHA-256: `e4a0cb7007a8d21f49b2d4da40f2087dd9b01edf891e69bf01c7816fb723505c`.

## Next action

Run the full Rust suite and release check. Then test existing-chart merge with a large preloaded case and move interchange-format materialization onto the same asynchronous preparation path without changing its metadata/label behavior.
