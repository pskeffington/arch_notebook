# EXISTING-CHART-MERGE-SNAPSHOT-01 · Large merge snapshot UX — 2026-12-07

## Handoff

- **Task / owner:** Large-import UI/UX responsiveness and scale QA / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline source:** `4c295d1a1e2fac265150e3a0dedb06910ddfc00b`.
- **Scope:** Eliminate the synchronous full-chart copy before desktop CSV/TSV and interchange merge imports.

## Change

Existing entities and links are now copied in batches of 2,048 of each per UI update. The UI reports snapshot progress separately from import-row progress and offers cancellation during both phases. Each copy frame checks the case path, active chart, and graph revision. Cancellation, chart edits, case changes, or chart switches discard the partial snapshot and leave the visible case unchanged. Once the snapshot is complete, the existing background validation/materialization worker starts and applies results only after its normal acceptance checks.

## Acceptance

| Check | Result | Evidence |
| --- | --- | --- |
| Existing chart remains unchanged during snapshot, then receives merge | **PASS** | `existing_chart_import_snapshots_over_multiple_frames_before_worker_start` |
| Cancellation/stale graph during snapshot preserves case and prevents worker start | **PASS** | `existing_chart_snapshot_cancel_and_graph_change_keep_the_case_unchanged` |
| 50k entities / 500k links existing-chart merge | **PASS** | 245 complete headless update frames; maximum frame 11.964 ms at 1440x900 on Data / Automation; snapshot plus merge 1.791 s; 1 test passed. Raw output: [scale log](artifacts/existing-chart-merge-50k-500k-20261207.log). |
| Full locked offline suite after this change | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`: exit 0; 192 passed, 0 failed, 7 ignored; 83.65 s. |
| Release build check | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --release --locked --offline`: exit 0; 6.17 s. |
| Format / whitespace checks | **PASS** | `cargo fmt --all -- --check` and `git diff --check`: exit 0. |
| Native whole-frame presentation | **BLOCKED** | The app launch exited 1 with Winit `WaylandError(Connection(NoCompositor))`; X11 `:0` exited 1 because authorization is unavailable. Exact output: [native launch probe](artifacts/native-desktop-launch-probe-20261207.log). `wayland-info` itself reported the desktop globals and display mode, but that does not prove the app can connect. |

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline existing_chart_import_snapshots_50k_entities_and_500k_links_in_bounded_steps -- --ignored --nocapture
```

Raw log SHA-256: `4f534c5fa73a2ebbe84a51b6668ecdac457e37a2160637e248d5608bc798d7fc`.

Native launch probe SHA-256: `6d91d592d71a65a045685eb8cfd8757def1b5645107d2812fd2c5e03cbefc55d`.

## Next action

Repeat native import interaction and frame timing once the compositor exposes a socket Winit can use. Broader UI acceptance remains active; headless testing does not establish GPU presentation or input latency.

