# LARGE-SCALE-IO-STRESS-01 — exact-head large open and import QA

## Handoff

- **Task / owner:** Continue large-scale Q/A and UI/UX stress coverage for case loading and interchange import / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source commit:** `f00d92d8af8afe9d4fa3338bb42873da20886f2c`.
- **Scope:** Four opt-in optimized release tests for the 100k/1m File → Open flow, 50k/500k desktop CSV import and existing-chart merge, and 100k-item GraphML worker import.
- **Raw command output:** [LARGE-SCALE-IO-STRESS-20261207.log](artifacts/LARGE-SCALE-IO-STRESS-20261207.log), SHA-256 `36d3920c0b2ecfb9bf0c78136e114d693aea9fe96f9b54f0ac46de8fbf83b4ef`.

## Acceptance results

| Gate | Result | Observation |
| --- | --- | --- |
| File → Open generated 100k-entity / 1m-link case | **PASS** | 455,593,839-byte case; SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`; 1,930 ms load; 370 loading UI frames; maximum loading update 0.494 ms; first canvas update 7.420 ms; first complete overview 8.385 ms. The test enforces <16.7 ms for each loading update and the first complete overview frame. |
| Desktop CSV import, 50k entities / 500k links | **PASS** | 29,427,833-byte CSV, 550,000 rows including entity rows; worker plus apply 1,873 ms; progress reached 550,000 rows; maximum headless poll frame 8.135 ms. |
| Existing-chart merge snapshot, 50k entities / 500k links | **PASS** | 245 bounded snapshot UI steps; maximum headless Chart update 11.427 ms; snapshot plus merge 1,632 ms; final graph includes the added relationship. |
| GraphML worker, 100k items | **PASS** | 10,000 entities and 90,000 relationships; 5,066,856-byte GraphML; 25,048,288-byte CSV projection; all 100,000 rows validated; worker elapsed 4,020 ms. |

Each command exited 0 with 1 passed, 0 failed. Commands:

```sh
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline file_menu_opens_and_renders_100k_entity_1m_link_case -- --ignored --nocapture --test-threads=1
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline desktop_delimited_import_applies_50k_entities_and_500k_links_from_worker -- --ignored --nocapture --test-threads=1
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline existing_chart_import_snapshots_50k_entities_and_500k_links_in_bounded_steps -- --ignored --nocapture --test-threads=1
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline graphml_import_worker_processes_100k_items_without_ui_thread_work -- --ignored --nocapture --test-threads=1
```

## Limits

All generated content is fictional. The Clinton case file is absent from this session, so this is not a Clinton corpus rerun. The UI observations are headless egui/app-update measurements; native pointer review, GPU use, compositor presentation, and physical frame pacing are not established.
