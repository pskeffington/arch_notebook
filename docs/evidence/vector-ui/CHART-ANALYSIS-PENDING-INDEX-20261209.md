# Chart Analysis while the dense entity index is pending — 2026-12-09

## Handoff

- **Task / owner:** Keep large-chart topology analysis informative while the shared UUID index is prepared / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline:** `3d89272cc8f57bab23e4749d9208900ae473a00b`.
- **Scope:** Chart Analysis pending-state labels, geodesic summary/rows, and regression coverage. No data model or analysis-result changes.
- **Fixture:** Checked-in fictional chart fixture expanded in memory to a 10,000-entity geodesic chain for the focused UI regression; no real corpus data used.

## Failure found

The dense chart position worker already builds the UUID-to-index map used by Chart Analysis. While that worker was active, the analysis pane intentionally avoided rebuilding the map synchronously. A parallel full-suite run exposed that the geodesic summary and hop rows were nested under a successful origin-name lookup, so they disappeared for a frame if the index was still pending. The prior UI also used “(missing entity)” for unresolved names during preparation, which implied data loss.

## Fix

- Use “(preparing entity index…)” for unresolved analysis labels while the matching dense index worker is active; retain “(missing entity)” after preparation for genuinely unresolved IDs.
- Keep proxy rows visible with a preparing label and disable their focus actions until the index is ready.
- Keep geodesic reachable counts and hop rows visible while names resolve; disable “Show layer” until entity-index-dependent navigation is safe.

The topology algorithms, counts, and stored results are unchanged.

## Validation

| Check | Result | Evidence |
|---|---|---|
| Dense index deferral fallback regression | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline dense_chart_analysis_reuses_position_worker_index_without_ui_rebuild -- --nocapture` — 1 passed. Confirms pending and ready fallbacks. |
| Deterministic pending-index geodesic UI state | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline geodesic_layer_rows_virtualize_deep_ten_thousand_entity_chain -- --nocapture` — 1 passed. The test waits for geometry, installs a matching stalled position worker before its geometry/index pair is published, confirms the preparation banner and reachable totals/rows, clicks a disabled “Show layer” action and verifies chart focus does not change, then resolves the entity index and confirms the center label. [Raw log](artifacts/CHART-ANALYSIS-PENDING-INDEX-FOCUSED-20261209.log), SHA-256 `539c88df78aff325b3c88679b48f35125d57a563f6388bd6cc8417b4e765b794`. |
| Full optimized Rust suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline` — 203 passed, 0 failed, 12 ignored. [Raw log](artifacts/CHART-ANALYSIS-PENDING-INDEX-FULL-20261209.log), SHA-256 `813e2eade4af6791621d092e8b5fcc21be7818fd80b57eb3c072ff73a556964c`. |
| Current-head 100k topology label repeat | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline topology_analysis_panel_resolves_tail_proxy_labels_at_scale -- --ignored --nocapture --test-threads=1` ran twice with the pending-state UI fix and deterministic regression in the worktree: both resolved all eight tail proxy labels. Median frame build was 7.285/7.380 ms; maximum was 9.044/9.343 ms (20 measured frames per run). [Run 1](artifacts/CHART-ANALYSIS-PENDING-INDEX-100K-01-20261209.log), SHA-256 `b6e5880308b09fad9e2f10788afb57925237cee28a27f3f475950ba33e0146fc`; [run 2](artifacts/CHART-ANALYSIS-PENDING-INDEX-100K-02-20261209.log), SHA-256 `c0e4d7c1dfda334f02defed8fd64aa14a9387b73e1e46fbe07dec90d77b12521`. |
| Formatting | **PASS** | `cargo fmt --all` — exit 0. |
| Whitespace validation | **PASS** | `git diff --check` — exit 0. |

The first full-suite run before the geodesic rendering fix failed `geodesic_layer_rows_virtualize_deep_ten_thousand_entity_chain` because its initial frame omitted the reachable-count label while the index was pending. The failure led to a deterministic stalled-worker probe in the same test, so pending and ready UI states are now directly asserted instead of relying on scheduling timing. After the fix, the focused test and repeated full suite passed.

## Current-head 100k validation

The opt-in `topology_analysis_panel_resolves_tail_proxy_labels_at_scale` test was repeated twice with the pending-state fix and deterministic regression present in the working tree. Both runs resolved the final eight proxy labels in the 100,000-entity chart and retained 20 steady frame samples. Run 1: median 7.285 ms, P95 8.501 ms, maximum 9.044 ms. Run 2: median 7.380 ms, P95 8.614 ms, maximum 9.343 ms. Raw outputs and digests are linked in the validation table. This validates the ready-state high-scale path; the delayed-index geodesic behavior is covered by the focused 10k UI regression and the full-suite run.

## Limits and next checks

- Results are headless egui/UI update checks; native display presentation, compositor behavior, and GPU frame pacing remain unmeasured.
- The fixture is synthetic, not the Clinton corpus.
- The opt-in 100k topology label benchmark waits for index readiness; the pending state is directly tested on a 10k-entity chart with a deliberately stalled worker.

## Source state

- Source changed: `src/main.rs`.
- Documentation changed: `README.md` and this evidence note.
- Source baseline: `3d89272cc8f57bab23e4749d9208900ae473a00b`.
