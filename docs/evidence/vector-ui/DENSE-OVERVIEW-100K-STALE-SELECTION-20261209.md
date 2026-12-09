# Dense overview selection and focus churn at 100k — 2026-12-09

## Handoff

- **Task / owner:** Stress stale-result handling as selected entity and focus group change during dense chart overview aggregation / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source commit:** `377b4cd4944744546f66362098a725523a854705`.
- **Fixture:** In-memory correctness fixture expanded to 100,000 entities. No production or personal data.

## Failure mode exercised

The condensed chart overview runs on a worker and depends on selected entity, graph revision, position-cache identity, and focus-group revision. Rapid analyst state changes must cancel obsolete work and prevent an older result from overwriting the current view. The regression prepares 100k geometry, then makes 24 selection/focus changes while overview workers are in flight.

## Acceptance

| Check | Result | Evidence |
|---|---|---|
| 100k selection/focus churn | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline dense_entity_overview_worker_discards_stale_selection_and_focus -- --nocapture` — 1 passed. All 23 superseded workers were cancelled; the final cached overview matched the current selection and focus revision, showed all 100,000 entities, and retained the selected focused entity as its own marker. It condensed the view to 951 markers. [Focused log](artifacts/DENSE-OVERVIEW-100K-STALE-SELECTION-20261209.log), SHA-256 `94e995ab6efdd94de1ebdc2468b9f2f13d1468d4fbf2afceb8252ff486dc5118`. |
| Full optimized Rust suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline` — 204 passed, 0 failed, 12 ignored. [Full log](artifacts/DENSE-OVERVIEW-100K-FULL-20261209.log), SHA-256 `02614e2e5c471e4ccdefca38ccad867ab59896a1a9ca8cb76f644456e3f957ca`. |
| Formatting / whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check`. |

## Limits

- This exercises the production overview cache and worker path using headless CPU tests; native display, compositor, and GPU presentation remain unmeasured.
- Pointer-driven selection is exercised separately in [current-head pointer stress](CHART-POINTER-100K-1M-CURRENT-HEAD-20261209.md).
- This is synthetic data, not the Clinton corpus.
