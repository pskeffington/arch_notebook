# 100k-hop topology result polling and panel QA — 2026-12-11

## Handoff

- **Task / owner:** large-scale topology UI stress and repair / Codex implementation session.
- **Baseline:** branch `codex/ui-00-chart-nested-conditions`, source commit `9164a5c247d227a9bf5eb20ce37cc1640fe025ff`.
- **Scope:** exercise the production topology result polling path on a 100,000-entity deep chain, repair UI-thread work, and render the production Analysis pane.
- **Changed paths:** `src/main.rs`, this report, and three raw artifacts under `artifacts/`.
- **Data:** generated in-memory synthetic chain. No retained Clinton case or source email data was opened or changed.

## Finding and repair

When a topology worker completed, the UI thread compared every entity name and kind and every relationship endpoint and direction against worker snapshots before applying the result. That made result polling proportional to the entire graph. The worker result now carries the graph revision captured at launch; the UI checks chart ID, graph revision, and the selected origin in constant time. Graph edits, imports, chart changes, and case replacement use the existing `invalidate_network_groups` revision path. Entity name/kind index construction remains on the worker and moves into the result when it is applied.

The 100k-hop regression now drives `App::update` frames until the actual production poll applies the result, measures that frame, and then renders the production topology pane. Its 16.7 ms result-frame budget is enabled with `ARCH_NOTEBOOK_TOPOLOGY_FRAME_BUDGET=1` for isolated release acceptance; normal suite runs still exercise the same UI path and print the measurement without failing due to concurrent test CPU contention.

## Acceptance results

| Gate | Result | Evidence |
| --- | --- | --- |
| 100k-entity / 100k-hop production worker and UI poll | **PASS** | Three isolated optimized runs with the explicit 16.7 ms budget passed at 14.574, 15.242, and 15.311 ms. The chart applied all 100,000 groups/hop layers; 40 groups were sampled for the map. [Focused raw runs](artifacts/TOPOLOGY-100K-RESULT-POLL-20261211.log). |
| Production topology panel after worker result | **PASS** | Across the three budgeted runs, first panel frames measured 7.182–8.024 ms and settled maximum frames 7.207–7.691 ms. Each rendered frame emitted 2,720 shapes at 1440×900. Values are headless CPU frame-build timings. [Focused raw runs](artifacts/TOPOLOGY-100K-RESULT-POLL-20261211.log). |
| Stale-result protection | **PASS** | Both optimized tests pass: graph revision/chart changes reject a stale result, and a newer analyst selection is preserved. [Raw test output](artifacts/TOPOLOGY-RESULT-STALE-WORKER-20261211.log). |
| Full optimized Rust suite | **PASS** | 217 tests discovered: 205 passed, 0 failed, 12 ignored; serialized to avoid unrelated time-sensitive UI assertions contending with one another. [Full release output](artifacts/TOPOLOGY-100K-FULL-RELEASE-20261211.log). |
| Formatting, whitespace, and application check | **PASS** | `cargo fmt --all -- --check`, `git diff --check`, and `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` exited 0. |
| Native GPU/compositor and pointer review | **OPEN** | This run is synthetic and headless. It does not establish GPU presentation latency, native input responsiveness, or real Clinton-corpus behavior. Current native Wayland launch failure is recorded in [the native launch check](NATIVE-CHART-LAUNCH-CHECK-20261211.md). |

## Reproduction

```sh
cargo fmt --all -- --check
git diff --check
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline

ARCH_NOTEBOOK_TOPOLOGY_FRAME_BUDGET=1 \
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
  cargo test --release --locked --offline \
  deep_topology_analysis_runs_off_the_chart_update_path \
  -- --nocapture --test-threads=1

CARGO_TARGET_DIR=/tmp/arch-notebook-target \
  cargo test --release --locked --offline proximity_worker_ -- --test-threads=1

CARGO_TARGET_DIR=/tmp/arch-notebook-target \
  cargo test --release --locked --offline -- --test-threads=1
```

## Handoff status

The targeted graph-scale result poll, panel rendering, stale-result checks, app compile check, and full optimized suite pass within the scopes above. Native GPU/compositor acceptance and real corpus verification remain open. These changes are on the feature branch; hosted CI and remote synchronization are not claimed here.
