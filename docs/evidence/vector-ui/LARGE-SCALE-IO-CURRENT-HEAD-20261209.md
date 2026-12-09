# Large-scale import and merge QA — 2026-12-09

## Handoff

- **Task / owner:** Current-head large-scale import and chart-merge acceptance; Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source commit:** `5d16e100fd02181a0e10af0168f666c8a0002e36`.
- **Scope:** Repeat high-volume delimited import, bounded merge snapshot, and GraphML worker plus end-to-end UI import on the current optimized release. All fixtures are synthetic and fictional.

## Results

| Gate | Result | Measurement | Evidence |
| --- | --- | --- | --- |
| Desktop delimited import, 50k entities / 500k links | **PASS** | 29,427,833-byte input; 550,000 rows; worker plus apply 1,795 ms; maximum poll frame 8.431 ms. | [Raw log](artifacts/IO-CURRENT-HEAD-DELIMITED-50K-500K-20261209.log) |
| Existing-chart snapshot and merge, 50k / 500k | **PASS** | 245 bounded Chart snapshot steps; snapshot plus merge 1,628 ms; maximum headless Chart frame 12.404 ms. | [Raw log](artifacts/IO-CURRENT-HEAD-EXISTING-CHART-50K-500K-20261209.log) |
| GraphML parser worker, 100k items | **PASS** | 5,066,856-byte GraphML; 100,000 items; worker elapsed 3,944 ms; no UI-thread parsing. | [Raw log](artifacts/IO-CURRENT-HEAD-GRAPHML-WORKER-100K-20261209.log) |
| End-to-end GraphML import UI, 100k items | **PASS** | 10,000 entities and 90,000 links applied; 4,794 ms; 2,026 UI frames; maximum measured frame 7.111 ms. | [Raw log](artifacts/IO-CURRENT-HEAD-GRAPHML-UI-100K-20261209.log) |

All four opt-in release tests exited 0. Commands:

```sh
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline desktop_delimited_import_applies_50k_entities_and_500k_links_from_worker -- --ignored --nocapture --test-threads=1
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline existing_chart_import_snapshots_50k_entities_and_500k_links_in_bounded_steps -- --ignored --nocapture --test-threads=1
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline graphml_import_worker_processes_100k_items_without_ui_thread_work -- --ignored --nocapture --test-threads=1
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline graphml_import_applies_100k_items_without_blocking_the_ui -- --ignored --nocapture --test-threads=1
```

These measurements cover synthetic data, Rust worker behavior, and headless CPU UI updates. Native display presentation and real-corpus ingestion are separate acceptance gates. Artifact SHA-256 values are in [the checksum manifest](artifacts/IO-CURRENT-HEAD-20261209-SHA256SUMS).
