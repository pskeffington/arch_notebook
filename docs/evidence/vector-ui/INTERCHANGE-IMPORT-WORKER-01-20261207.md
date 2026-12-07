# INTERCHANGE-IMPORT-WORKER-01 · GraphML/KML import responsiveness — 2026-12-07

## Handoff

- **Task / owner:** Large import UX QA and repair / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline source:** `b99fd62d5a8d397d54dd0642391a8b58c88b6024`.
- **Scope:** Desktop GraphML/KML import worker, menu loading state, busy guard, stale chart protection, and regression coverage. CLI import remains synchronous.
- **Measurement boundary:** Worker/unit acceptance and headless Rust suite. Native display interaction, GPU, compositor, and physical frame pacing were not measured.

## Finding and repair

The desktop **Import GraphML** and **Import KML** actions parsed and validated their complete XML payload synchronously from the UI event handler. Large valid files could therefore block input and repaint. ANX already used a worker.

GraphML and KML XML parsing and validation now use a background worker in the desktop application. The Import menu shows a loading status, disables overlapping import actions, and the parsed result is applied only if the active chart is still the chart that initiated the import. Worker errors are surfaced in status. Automation and CLI contexts retain synchronous behavior.

The audit also confirmed that materializing the validated CSV projection into entity and relationship records still calls the shared synchronous delimited importer from the UI update path. Parsing is off-thread, but a large valid interchange payload can still pause during that final stage. This is an open issue for the next large-import work item; this change does not claim fully nonblocking large GraphML/KML imports.

## Acceptance

| Check | Result | Evidence |
| --- | --- | --- |
| GraphML worker returns validated payload | **PASS** | `graphml_and_kml_import_workers_return_validated_payloads_and_errors` |
| KML worker returns validated payload | **PASS** | Same regression, using a fictional geographic case with valid latitude/longitude attributes |
| Worker error reaches caller with format and target chart | **PASS** | Same regression confirms missing GraphML path returns an error; receiver includes requested format and chart ID on normal worker messages |
| Menu status and stale-chart result discard | **PASS** | `graphml_menu_import_shows_loading_and_discards_result_after_chart_switch` starts a desktop import through `App::import_graphml`, checks the loading message, changes charts, waits for the worker, and confirms the result was discarded without adding entities to the new chart |
| Large GraphML parser/projection worker | **PASS** | Opt-in release regression creates 10,000 entities and 90,000 relationships (100,000 items); 5,066,856-byte input produced a 25,048,288-byte CSV projection with exactly 100,000 data rows in 4,763 ms. Run output: [`interchange-graphml-100k-worker-20261207.log`](artifacts/interchange-graphml-100k-worker-20261207.log). This does not include final case materialization. |
| Full locked offline Rust suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`: exit 0; 187 passed, 0 failed, 5 ignored; 82.25 s |
| Release compilation | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --release --locked --offline`: exit 0 |
| Formatting and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check`: exit 0 |
| Native menu interaction / visual loading state | **NOT MEASURED** | Sandbox display access remains unavailable; loading and stale-chart state are covered in headless UI test only |

## Handoff status

Desktop GraphML/KML parsing no longer executes on the UI event path, and headless worker/menu acceptance passes. The full suite, release check, formatting, and whitespace checks pass. Final materialization still runs synchronously and can pause on large files; fully asynchronous application and native visual review remain open. Next action: move delimited row-to-case materialization to a worker with progress/cancellation and stale-chart protection, then validate on large GraphML/KML fixtures.

### Large-file reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline graphml_import_worker_processes_100k_items_without_ui_thread_work -- --ignored --nocapture
```

The generated fixture is fictional and is removed by the acceptance test. The measurement covers background XML parsing and CSV projection only, not applying 100,000 records to a chart.

Artifact SHA-256: `8c5b219af7cc8e67e1f8f5ec3d82e95ea0535c2abf019897d67797dfb7222200`.
