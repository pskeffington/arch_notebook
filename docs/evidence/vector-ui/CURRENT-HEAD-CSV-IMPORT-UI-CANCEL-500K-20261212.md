# Current-head CSV import cancellation through UI — 500k rows

## Outcome

**PASS — analyst-visible cancellation, no partial chart changes.** The existing cancellation regression now generates a 500,000-row CSV and cancels through the rendered **Cancel import** button after the worker reports at least 10,000 rows processed. The worker stops before completing the file, reports `IMPORT CANCELLED · CASE WAS NOT CHANGED`, and preserves the active chart ID and original entity/link counts.

- **Task:** Large-scale Q/A and UI/UX testing
- **Owner:** `/root` (single-session verification; no independent reviewer)
- **Application source baseline:** `fe12165d57587e09e704ff4dbbc5a64b038ae995`
- **Changed paths:** `src/main.rs` (strengthened cancellation regression), this evidence report, and README index.
- **Input:** generated temporary CSV with 500,000 uniquely identified rows and repeated endpoints; no external or production data.

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline desktop_delimited_import_cancel_keeps_large_case_unchanged -- --nocapture
```

Result: exit `0`; 1 passed, 0 failed, 223 filtered; test execution 0.15 s after fixture setup. The regression requires progress to reach at least 10,000 rows and strictly less than 500,000 before the UI button is clicked.

Three additional consecutive runs on commit `0fb5deaf68f3c026dcdc66d77f0860f53d742624` also exited `0` (test durations 0.26 s, 0.07 s, and 0.10 s). Each run independently regenerated the 500,000-row input and exercised the visible button after the progress gate, checking cancellation before completion and chart preservation.

The full suite after this change:

```sh
cargo fmt --all -- --check
git diff --check
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline
```

Formatting and diff checks exited `0`. Full release suite exited `0`: 208 passed, 0 failed, 16 ignored; duration 17.54 s. Ignored opt-in tests are not counted as passes.

## Limits

This validates cancellation and state preservation through the headless UI on synthetic input. It does not establish physical desktop compositor/GPU behavior or performance on the Clinton mailbox corpus.
