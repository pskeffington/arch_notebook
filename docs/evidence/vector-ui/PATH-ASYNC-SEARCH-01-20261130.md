# Large-scale shortest-path search QA — 2026-11-30

## Handoff

- **Task / owner:** Run and harden shortest-path analysis for large imported charts / implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source commit:** `eb66f901d2316d90aa3f33263e61a3531d3c8702`.
- **Scope:** Background shortest-path execution, current-criteria validation, and headless scale coverage.
- **Changed paths:** `src/main.rs`, `README.md`, `docs/notebook-workflows.md`, this evidence file.

## Change

The Analysis action used to build adjacency and run breadth-first search synchronously in the UI update. It now snapshots endpoint IDs and link traversal fields, runs the search on a worker thread, and reports **SHORTEST PATH SEARCH RUNNING · CHART REMAINS RESPONSIVE** while work is pending. Results are applied only if the active chart ID, graph revision, endpoints, direction rule, time flow, and active timeline range still match. Clearing the route or switching charts drops the result receiver. The Analyze button is disabled and labeled **Searching path…** while a worker is active.

The graph snapshot itself is still copied on the UI thread before worker launch. Its time cost is not independently benchmarked here; this test establishes that graph search runs outside the UI update and that a headless chart frame can render during the operation.

## Evidence

- **100k-link route stress:** `CARGO_TARGET_DIR=/tmp/arch-notebook-async-target cargo test --workspace --locked --offline large_shortest_path_search_runs_off_the_chart_update_path` — exit 0; 1 passed. The fixture has 10,000 entities and 100,000 directed relationship records arranged as repeated links across a 9,999-hop chain. The test starts the worker, renders a nonempty production headless UI frame, receives a route with 10,000 entities and 9,999 link indices, and applies the result through the worker poll path. Test process time was 2.95 seconds.
- **Stale-result guard:** `CARGO_TARGET_DIR=/tmp/arch-notebook-async-target cargo test --workspace --locked --offline path_worker_rejects_results_for_changed_graph_or_criteria` — exit 0; 1 passed. Results are discarded after graph-revision or endpoint changes.
- **Full workspace suite:** `CARGO_TARGET_DIR=/tmp/arch-notebook-async-target cargo test --workspace --locked --offline` — exit 0; 146 passed, 0 failed, 3 ignored. The ignored tests include retained-corpus and opt-in benchmark checks.
- **Workspace check:** `CARGO_TARGET_DIR=/tmp/arch-notebook-async-target cargo check --workspace --locked --offline` — exit 0.
- **Formatting and whitespace:** `cargo fmt --all` and `git diff --check` — exit 0.
- **Clinton/Qwen ledger consistency:** `python3 -B scripts/verify-clinton-qwen-evidence-ledger.py` — exit 0. It verifies that the stored Clinton acceptance report digests match the machine ledger and that the separate Qwen scopes are labeled consistently. See [ledger recheck](../sql-automation/CLINTON-QWEN-LEDGER-RECHECK-01-20261130.md).

## Limits and next action

Native visual and pointer acceptance of source commit `eb66f90` was not run. The mounted SMB corpus path is not visible in this command environment, so the Clinton PDF/case/SQLite acceptance was not rerun against this follow-up source. The existing bounded Clinton acceptance remains tied to source `232484a`; the ledger recheck verifies its report integrity, not a new processing run. Clinton aggregate-only Qwen review remains **PASS_BOUNDED_AGGREGATES_ONLY**; Clinton PDF content inference remains **BLOCKED_GPU_UNAVAILABLE / NOT RUN**. No GPU inference or human content review is claimed.
