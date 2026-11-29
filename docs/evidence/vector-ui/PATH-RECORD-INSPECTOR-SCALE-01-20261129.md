# Shortest-path record inspector scale QA

**Result: PASS for endpoint-pair indexing, bounded headless rows, full regression suite, and retained Clinton topology UI. Native desktop acceptance remains pending.**

## Handoff

- **Task / owner:** Bound shortest-path record inspection for dense charts / Codex implementation and same-session verification.
- **Source commit:** `ce337365454cebeb777e33e498027e552a2ab912` (`Paginate bridge inspector records`).
- **Scope:** Chart Analysis pane shortest-path summary and exact parallel-record drilldown.
- **Changed paths:** `src/main.rs`, `README.md`, `docs/evidence/vector-ui/PATH-RECORD-INSPECTOR-SCALE-01-20261129.md`.

## Change

The path summary previously formatted every entity name on long paths. Each path step also scanned the full relationship list to find parallel records and searched entities for endpoint labels; every matching record was then rendered at once. The UI now keeps a chart/graph-revision keyed endpoint-pair index and clears it with graph analysis caches. It summarizes paths using up to the first and last three named entities, with the omitted intermediate count. The record inspector pages path steps and parallel records in groups of 10, starts each pair collapsed, and formats details only for the visible record page. Existing direction, timeline, date-flow exclusion, exact record selection, and provenance behavior remains attached to the records shown.

## Evidence

- **Pair-index stress:** `path_pair_record_index_handles_hundred_thousand_parallel_links_and_invalidates` — exit 0. On 10,000 entities and 100,000 alternating-orientation parallel records, all indices are present, unchanged access reuses the same `Arc`, and graph invalidation rebuilds the index from 100,000 to 99,999 records after one link is removed.
- **Production headless UI stress:** `path_record_inspector_bounds_hundred_thousand_parallel_rows` — exit 0. On a 10,000-entity / 100,000-record fixture, the real Analysis path inspector opens, reports `Records 1–10 of 100000`, and emits no more than 10 detailed record rows.
- **Full Rust suite:** `cargo test --locked --offline` — exit 0; 144 passed, 0 failed, 3 ignored.
- **Clinton corpus topology/UI:** `ARCH_NOTEBOOK_CLINTON_CASE_PATH=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json TMPDIR=/home/sysadmin/.cache/arch-notebook-test-tmp CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --locked --offline clinton_case_topology -- --ignored --nocapture --test-threads=1` — exit 0; 2 passed. The production topology view displays 48 sampled groups, 47 pairs and 1,315 represented records; crossings reduce from 23 to 3. This test exercises topology rendering, not shortest-path records or Qwen inference.
- **Workspace check:** `cargo check --workspace --locked --offline` — exit 0.
- **Formatting and whitespace:** `cargo fmt --all -- --check` and `git diff --check` — exit 0.
- **Release artifact:** `CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo build --release --locked --offline` produced version `0.1.0`, SHA-256 `e6d90f71a5139639508db7522d7e03fd287e4460009b55f4698120a6c63e381a`. The executable returned the expected JSON version. Cargo's session did not return normally after the binary appeared; it was interrupted with exit 130, so the release build command itself is **not claimed as a pass** despite the valid executable being present.
- **Native desktop / GPU / compositor:** not tested in this environment.

## Clinton and Qwen evidence boundary

The [Clinton/Qwen evidence ledger](../sql-automation/CLINTON-CORPUS-QWEN-EVIDENCE-LEDGER-01-20261129.md) records Clinton SQL and redacted topology processing as bounded passes; aggregate-only Qwen structural review is separate. Clinton PDF email-content Qwen inference is **BLOCKED_GPU_UNAVAILABLE / NOT RUN**, with no accepted content result. This path UI QA does not change those outcomes.

## Next action

Review path-step and parallel-record pagination in a working native desktop session. Separately rerun the exact optimized build command to capture a normal exit status. Qwen email-content processing remains blocked pending an inference context with a supported GPU backend.
