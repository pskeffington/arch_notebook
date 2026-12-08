# Current-head large import and inspector stress QA — 2026-12-08

## Handoff

- **Task / owner:** Revalidate large desktop import, merge, and one-million-record inspector paths after recent UI work; Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source commit:** `280585647ca87082d32140cb9fd1340116b5a56c`.
- **Scope:** Existing optimized opt-in acceptance tests; no product code changed in this QA run.

## Results

| Gate | Result | Evidence |
| --- | --- | --- |
| Desktop CSV import through visible wizard, 50k entities / 500k links | **PASS** | 29,427,833-byte CSV, 550,000 rows; 50,000 entities and 500,000 links; worker plus apply 2,120 ms; maximum measured UI poll frame 10.476 ms. |
| GraphML worker import, 100k items | **PASS** | 5,066,856-byte GraphML; 100,000 items materialized to a 25,048,288-byte CSV payload in 4,743 ms on the worker. |
| Existing-chart merge, 50k entities / 500k links | **PASS** | 245 snapshot frames; 1,874 ms snapshot plus merge; maximum measured Chart-page frame 12.291 ms. |
| One-million parallel records in selected-entity inspector | **PASS** | One neighbor; all 1,000,000 record indexes retained; 679.036 ms total; 268 progress frames; maximum measured frame 3.881 ms. |

## Reproduction

```sh
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline desktop_delimited_import_applies_50k_entities_and_500k_links_from_worker -- --ignored --nocapture --test-threads=1
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline graphml_import_worker_processes_100k_items_without_ui_thread_work -- --ignored --nocapture --test-threads=1
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline existing_chart_import_snapshots_50k_entities_and_500k_links_in_bounded_steps -- --ignored --nocapture --test-threads=1
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline one_million_parallel_records_expand_without_blocking_ui -- --ignored --nocapture --test-threads=1
```

Raw outputs:

- [CSV 50k/500k](artifacts/IMPORT-CURRENT-HEAD-50K-500K-20261208.log) — SHA-256 `b30b097b48b2bd55650f4fc4326a5215f634c5b609880234e5d314503369b4c3`
- [GraphML 100k](artifacts/IMPORT-CURRENT-HEAD-GRAPHML-100K-20261208.log) — SHA-256 `4412df6f3d647c75217a909f4773a35f598427e443a1e5a1d7d8728b05e4da7b`
- [Merge 50k/500k](artifacts/IMPORT-CURRENT-HEAD-MERGE-50K-500K-20261208.log) — SHA-256 `64bc24b7e66e223402d11b69df5f4879ede64fc1f22c764110ae2d1cf0c82027`
- [One-million-record inspector](artifacts/IMPORT-CURRENT-HEAD-1M-PARALLEL-INSPECTOR-20261208.log) — SHA-256 `ad368dd6adb7d3a13084bb08cb722b251c8736e055f362dcf959414f300fab36`

## Limits

These generated fixtures validate optimized headless UI updates and worker timings. They do not measure native GPU/compositor presentation, physical input latency, or behavior on the actual Clinton corpus. No change to those open acceptance gates is implied.
