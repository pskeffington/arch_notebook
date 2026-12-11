# Production chart picking with one million parallel records

- **Task / owner:** Large-scale chart UI and inspector QA / Codex
- **Source revision:** `d36af70ada4380e5414ced852359726d2653a446`
- **Branch:** `codex/ui-00-chart-nested-conditions`
- **Fixture:** Two synthetic entities connected by 1,000,000 uniquely identified, undirected parallel relationship records. Endpoints are positioned across the chart so the sampled curves are available to pointer picking.
- **Execution:** Optimized release profile, headless production app update at 1440×900. The chart opened at the fixture's saved zoom of 2.0.

## Results

| Check | Result | Evidence |
| --- | --- | --- |
| Initial chart frame discloses dense-route preparation | PASS; 3.868 ms | Focused raw log |
| Dense view stays within its zoom-adjusted route budget | PASS; 96 sampled routes at zoom 2, bounded by `DENSE_CHART_ROUTE_SAMPLE_MAX` | Focused raw log |
| Production chart displays dense-data disclosure | PASS; tells analyst all records remain in Connections | Test assertion |
| Route lane cache retains record indexing | PASS; one million index slots | Test assertion |
| Pointer click selects the exact sampled record | PASS; selected `PARALLEL-0500000` | Focused raw log and test assertion |
| Settled chart frame | PASS; 0.729 ms | Focused raw log |
| Connections expansion retains all one million records | PASS; 611.772 ms, 282 progress frames, max frame 3.050 ms | Focused raw log |
| Full optimized suite | PASS; 205 passed, 0 failed, 12 ignored | Full-suite log |
| Formatting and whitespace | PASS | `cargo fmt --all -- --check`; `git diff --check` |

The initial implementation of this test assumed the base 24-route budget. Its first run showed the fixture opens at zoom 2, where the production budget is 96. The assertion now checks the zoom-adjusted production sample, and the finalized run passes. This was a test calibration correction, not a product failure.

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline one_million_parallel_records_expand_without_blocking_ui -- --ignored --nocapture --test-threads=1
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline
cargo fmt --all -- --check
git diff --check
```

This verifies headless CPU chart/update and pointer behavior. It does not establish native GPU/compositor presentation or real-corpus acceptance.

## Raw log SHA-256

- `CHART-PARALLEL-PICK-1M-CURRENT-HEAD-20261209.log`: `2bcb14f815c6950fcee7f8bb7cc3ab875e49327f0bdb106fe7ec7d4fddec34d9`
- `CHART-PARALLEL-PICK-1M-FULL-RELEASE-20261209.log`: `f59e680d7e422fd1e8d463ad5ef89f87847272225e1b986a8bdd0444f7ece8e9`
