# Dense chart geometry worker transform churn — 2026-12-09

## Handoff

- **Task / owner:** Stress stale-result cancellation while analysts rapidly pan and zoom a large chart / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source commit:** `da78dfd74772d08b4dbe792d02d1fbd0f24b3496`.
- **Fixture:** Deterministic in-memory chart expanded to 100,000 entities. No production or personal data.

## Failure mode exercised

Repeated transform changes can leave background geometry jobs running after their result is obsolete. A stale result must not replace the geometry/index pair for the analyst's current view. The test now performs an initial dense geometry request followed by 24 rapid pan/zoom changes without waiting for those workers.

## Acceptance

| Check | Result | Evidence |
|---|---|---|
| 100k rapid transform cancellation and publication | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline dense_chart_geometry_worker_publishes_only_the_current_transform -- --nocapture` — 1 passed. All 24 superseded workers reported cancellation immediately; final worker key matched the latest zoom/pan; published positions matched that transform; its entity index contained all 100,000 IDs. [Focused log](artifacts/CHART-GEOMETRY-100K-TRANSFORM-CHURN-20261209.log), SHA-256 `cca340a7bc6ca4848c532b3867ac1ed79189c04a43346c837f9e882db0637ed6`. |
| Full optimized release suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline` — 203 passed, 0 failed, 12 ignored. [Full log](artifacts/CHART-GEOMETRY-100K-FULL-20261209.log), SHA-256 `6d051dbae8958f0191ed867f9783bc701eaf9be33ac80b17f982cdd63b0c17e8`. |
| Formatting / whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check`. |

This stress did not reproduce stale geometry publication: the current worker cancellation and key check pass. The test expands coverage from a single zoom replacement just above the dense threshold to 100k entities and 24 rapid transform replacements.

## Limits

- The test exercises the production worker/cache path but does not measure native display presentation, compositor latency, GPU work, or physical frame pacing.
- Fixture is synthetic; the Clinton corpus was not used.
