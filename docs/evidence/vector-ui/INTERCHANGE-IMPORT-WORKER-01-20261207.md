# INTERCHANGE-IMPORT-WORKER-01 · GraphML/KML import responsiveness — 2026-12-07

## Handoff

- **Task / owner:** Large import UX QA and repair / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline source:** `b99fd62d5a8d397d54dd0642391a8b58c88b6024`.
- **Scope:** Desktop GraphML/KML import worker, menu loading state, busy guard, stale chart protection, and regression coverage. CLI import remains synchronous.
- **Measurement boundary:** Worker/unit acceptance and headless Rust suite. Native display interaction, GPU, compositor, and physical frame pacing were not measured.

## Finding and repair

The desktop **Import GraphML** and **Import KML** actions parsed and validated their complete XML payload synchronously from the UI event handler. Large valid files could therefore block input and repaint. ANX already used a worker.

GraphML and KML now use a background worker in the desktop application. The Import menu shows a loading status, disables overlapping import actions, and the result is applied only if the active chart is still the chart that initiated the import. Worker errors are surfaced in status. Automation and CLI contexts retain synchronous behavior.

## Acceptance

| Check | Result | Evidence |
| --- | --- | --- |
| GraphML worker returns validated payload | **PASS** | `graphml_and_kml_import_workers_return_validated_payloads_and_errors` |
| KML worker returns validated payload | **PASS** | Same regression, using a fictional geographic case with valid latitude/longitude attributes |
| Worker error reaches caller with format and target chart | **PASS** | Same regression confirms missing GraphML path returns an error; receiver includes requested format and chart ID on normal worker messages |
| Full locked offline Rust suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`: exit 0; 186 passed, 0 failed, 4 ignored; 83.66 s |
| Release compilation | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --release --locked --offline`: exit 0 |
| Formatting and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check`: exit 0 |
| Native menu interaction / visual loading state | **NOT MEASURED** | Sandbox display access remains unavailable; worker behavior and UI state are covered in headless suite only |

## Handoff status

Desktop GraphML/KML parsing no longer executes on the UI event path, and headless acceptance passes. Native visual review remains open. Next action is continue the large-import UX audit, focusing on any remaining synchronous transformations before chart application and on the File → Open interaction in an available native desktop session.
