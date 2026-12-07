# INTERCHANGE-MATERIALIZATION-01 · Asynchronous interchange import application · 2026-12-07

## Handoff

- **Task / owner:** Large-import UI/UX responsiveness and scale QA / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline source:** `6b1b15d85d31b66209381bcf10726d44925fe41f`.
- **Scope:** Move GraphML, KML, ANX, and XSLT-produced ANX CSV projection materialization through the existing desktop delimited-import worker. Preserve atomic chart application, metadata, and temporary-file cleanup.

## Change

Previously, XML parsing ran on a worker, but the resulting interchange projection was routed through a synchronous CSV importer. The import menu now hands those projections to the delimited worker. Chart labels, GraphML source catalogs, and imported chart titles are applied with the graph only after case path, chart ID, and graph revision checks pass. Cancellation and parse/materialization failures preserve the case. Temporary projection files are removed after completion and stale-result discard; worker-start failure also cleans its projection. The menu's row-progress label covers every import format.

## Acceptance

| Check | Result | Evidence |
| --- | --- | --- |
| Interchange data is not applied before worker acceptance | **PASS** | `interchange_materialization_runs_in_worker_and_keeps_case_until_accepted` confirms the original entity count remains while worker is pending and imported entities appear after completion. |
| Existing import worker and stale-chart checks | **PASS** | `desktop_delimited_import_runs_in_worker_and_keeps_case_until_accepted`, `graphml_menu_import_shows_loading_and_discards_result_after_chart_switch`, ANX/GraphML/KML worker tests. |
| Full locked offline Rust suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`: exit 0; 190 passed, 0 failed, 6 ignored; 84.12 s. |
| Formatting / whitespace | **PASS** | `cargo fmt --all` and `git diff --check`: exit 0. |
| Existing-chart snapshot clone cost | **OPEN / NOT MEASURED** | Current existing entities and links are cloned before the worker starts. This remains a possible UI pause on large merge imports. |
| Native window/presentation/GPU | **NOT MEASURED** | Tests use headless UI frames. |

## Next action

Remove the remaining synchronous existing-chart snapshot-copy cost without compromising visibility or atomicity, then profile native window responsiveness when a usable compositor is available.

