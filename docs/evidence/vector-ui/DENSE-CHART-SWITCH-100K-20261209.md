# Dense chart switch worker cancellation QA

- **Task / owner:** Large-scale chart UI lifecycle QA / Codex
- **Source revision:** `783f49dc301fa11d5564801cfb88e7b6be8881ad`
- **Branch:** `codex/ui-00-chart-nested-conditions`
- **Scope:** Switch away from a 100,000-entity chart while geometry work is pending, return and rebuild geometry, then switch away while the dense entity overview worker is pending.
- **Fixture:** Checked-in `fixtures/chart/correctness.case.json`, expanded in memory to 100,000 entities by cloning its first entity with deterministic IDs and coordinates; an alternate one-entity chart is added. This is synthetic scale coverage, not the Clinton corpus.

## Acceptance

| Check | Result | Evidence |
| --- | --- | --- |
| Pending geometry worker is cancelled on chart switch | PASS | Focused log; cancellation flag set and worker/cache cleared |
| Returning to the large chart builds geometry without stale cache reuse | PASS | Focused log; geometry becomes available after return |
| Pending dense overview worker is cancelled on chart switch | PASS | Focused log; cancellation flag set and worker/cache cleared |
| Returning leaves no stale chart position/index/overview worker state | PASS | Focused log; all relevant caches/workers empty after return |
| Focused regression | PASS, exit 0 | `artifacts/DENSE-CHART-SWITCH-100K-20261209-focused.log` |
| Full release test suite | PASS, exit 0; 205 passed, 12 ignored, 0 failed | `artifacts/DENSE-CHART-SWITCH-100K-20261209-full-suite.log` |
| Rust formatting and whitespace | PASS, exit 0 | `cargo fmt --all -- --check`; `git diff --check` |

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline switching_charts_cancels_pending_dense_chart_workers -- --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline
cargo fmt --all -- --check
git diff --check
```

The focused run reported `DENSE_CHART_SWITCH entities=100000 geometry_cancelled=true overview_cancelled=true stale_cache_after_return=false` and completed in 0.14 seconds. The full suite completed in 12.03 seconds. These headless tests establish worker/cache lifecycle behavior; they do not establish native desktop rendering or real-corpus acceptance.

## Log digests

- `DENSE-CHART-SWITCH-100K-20261209-focused.log`: `14e2ed855aeb78e93e6bf4fa331c911f06c6aea9b2f47b5ea33453c5886091f5`
- `DENSE-CHART-SWITCH-100K-20261209-full-suite.log`: `1bca7ae00af74a0d2a869e890e447d7eb16a301aa4d14e4dfb1673cd22801fa8`
