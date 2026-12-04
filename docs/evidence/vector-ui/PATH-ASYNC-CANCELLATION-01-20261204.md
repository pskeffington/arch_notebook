# Shortest-path worker cancellation QA — 2026-12-04

## Handoff

- **Task / owner:** Bound resource use from superseded large-graph searches / implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source commit:** `4e26ddb4bb426c81cb9107f43ffc4289e0adfa95`.
- **Baseline:** `14c3c1b375dcf250711e6046ffd69bce31a6b8d5`.
- **Scope:** Cancellation on chart/criteria changes and route clearing; result lifecycle and large-graph regression.
- **Changed paths:** `src/main.rs`, `docs/notebook-workflows.md`, `README.md`, this evidence file.

## Finding and fix

Dropping the path-result receiver did not stop its background BFS. If an analyst changed endpoints or cleared the route repeatedly on a large graph, superseded searches could keep consuming CPU and retaining cloned graph snapshots. The worker now carries a cancellation flag. Clearing a route and switching charts set it; the update loop also cancels a worker when its chart, graph revision, endpoints, direction, date order, or timeline range no longer match. The search checks cancellation every 1,024 scanned links, BFS states, and neighbor transitions. The Analysis status reports cancellation, and a stale result is not applied.

## Evidence

- **Cancellation lifecycle:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --workspace --locked --offline clearing_or_staling_path_search_requests_worker_cancellation` — exit 0; 1 passed. Verifies that changed criteria, explicit clear, and chart switching set the cancellation flag and release the pending worker; also verifies an already-cancelled search returns no route.
- **Stale-result guard:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --workspace --locked --offline path_worker_rejects_results_for_changed_graph_or_criteria` — exit 0; 1 passed.
- **10k-entity / 100k-link search and headless frame:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --workspace --locked --offline large_shortest_path_search_runs_off_the_chart_update_path -- --nocapture` — exit 0; 1 passed; 10,000 route entities and 9,999 route links; 2.80 seconds.
- **Full workspace suite:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --workspace --locked --offline` — exit 0; 147 passed, 0 failed, 3 ignored.
- **Workspace check:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --workspace --locked --offline` — exit 0.
- **Formatting and whitespace:** `cargo fmt --all -- --check` and `git diff --check` — exit 0.

## Limits and next action

The cancellation test verifies request and lifecycle behavior plus the pre-cancelled search path. It does not benchmark cancellation latency under an in-flight 100k-link traversal. The production loop polls at bounded intervals, but worst-case cancellation delay has not been measured. Native pointer/visual acceptance is also still pending; these results are headless.
