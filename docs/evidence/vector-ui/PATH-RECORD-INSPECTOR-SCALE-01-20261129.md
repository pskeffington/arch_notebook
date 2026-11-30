# Shortest-path record inspector scale QA

**Result: PASS for endpoint-pair indexing, bounded paginated headless UI, full regression suite, optimized build, and retained Clinton topology UI. Native acceptance of the exact candidate remains blocked/unverified.**

## Handoff

- **Task / owner:** Bound shortest-path record inspection for dense charts / Codex implementation and same-session verification.
- **Source commit:** `fb16f2a646439cd8551585a91fd55e906dffbd75` (`Index and paginate shortest path records`); this follow-up candidate is uncommitted at evidence refresh.
- **Scope:** Chart Analysis pane shortest-path summary and exact parallel-record drilldown.
- **Changed paths:** `src/main.rs`, `README.md`, `docs/notebook-workflows.md`, `docs/evidence/vector-ui/PATH-RECORD-INSPECTOR-SCALE-01-20261129.md`.

## Change

The path summary previously formatted every entity name on long paths. Each path step also scanned the full relationship list to find parallel records and searched entities for endpoint labels; every matching record was then rendered at once. The UI now keeps a chart/graph-revision keyed endpoint-pair index and clears it with graph analysis caches. It summarizes paths using up to the first and last three named entities, with the omitted intermediate count. The record inspector pages path steps and parallel records in groups of 10, starts each pair collapsed, and formats details only for the visible record page. Stress testing exposed a further layout issue: the original First / Previous / Next / Last labels in both pagination bars did not fit the narrow Analysis pane, leaving the final record controls clipped and the two page scopes ambiguous. The compact S/R arrow controls now distinguish step and record navigation through separate short prefixes, counters, and action-specific hover text. Existing direction, timeline, date-flow exclusion, exact record selection, and provenance behavior remains attached to the records shown.

## Evidence

- **Pair-index stress:** `path_pair_record_index_handles_hundred_thousand_parallel_links_and_invalidates` — exit 0. On 10,000 entities and 100,000 alternating-orientation parallel records, all indices are present, unchanged access reuses the same `Arc`, and graph invalidation rebuilds the index from 100,000 to 99,999 records after one link is removed.
- **Production headless UI stress:** `path_record_inspector_bounds_hundred_thousand_parallel_rows` — exit 0. On 10,000 entities and 100,000 relationship records, a 22-step route opens in the real Analysis pane; its first step has 99,979 parallel records. The test confirms the ten-row page bound, renders the selected last-record page range (`99971–99979 of 99979`) with its final source record after scrolling, and renders the selected final step page (`21–22 of 22`). The compact S/R controls also appear in the pane. The regression seeds the page state for end-page checks rather than simulating pointer clicks on those controls.
- **Full Rust suite:** `cargo test --locked --offline` — exit 0; 144 passed, 0 failed, 3 ignored.
- **Clinton corpus topology/UI:** `ARCH_NOTEBOOK_CLINTON_CASE_PATH=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json TMPDIR=/home/sysadmin/.cache/arch-notebook-test-tmp CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --locked --offline clinton_case_topology -- --ignored --nocapture --test-threads=1` — exit 0; 2 passed. The production topology view displays 48 sampled groups, 47 pairs and 1,315 represented records; crossings reduce from 23 to 3. This test exercises topology rendering, not shortest-path records or Qwen inference.
- **Workspace check:** `cargo check --workspace --locked --offline` — exit 0. `cargo fmt --all -- --check` and `git diff --check` — exit 0.
- **Optimized release build:** `TMPDIR=/home/sysadmin/.cache/arch-notebook-build-tmp CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo build --release --locked --offline` — exit 0; version `0.1.0`; binary SHA-256 `b183d83fba7aed86e1ec132518a09bc03b2b7cc859b2ae030f968cb5e6586376`. Using the home-cache temporary directory avoided the nearly full `/tmp` filesystem.
- **Native launch:** Wayland launch of the exact release binary with the retained Clinton case remained alive through a 15-second probe without logging an error; the probe timeout ended it (124). X11 launch failed with `XOpenDisplayFailed` (1). A desktop screenshot showed an Arch Notebook window with the fictional UI correctness chart, but the running process and source binary could not be attributed to this candidate. Therefore exact-candidate visual and input acceptance is **BLOCKED / NOT ESTABLISHED**; GPU/compositor presentation and physical input latency are also not measured.

## Clinton and Qwen evidence boundary

The [Clinton/Qwen evidence ledger](../sql-automation/CLINTON-CORPUS-QWEN-EVIDENCE-LEDGER-01-20261129.md) records Clinton SQL and redacted topology processing as bounded passes; aggregate-only Qwen structural review is separate. Clinton PDF email-content Qwen inference is **BLOCKED_GPU_UNAVAILABLE / NOT RUN**, with no accepted content result. This path UI QA does not change those outcomes.

## Next action

Review path-step and parallel-record pagination in a working native desktop session using the exact candidate binary. Clinton email-content Qwen inference remains blocked pending an inference context with a supported GPU backend.
