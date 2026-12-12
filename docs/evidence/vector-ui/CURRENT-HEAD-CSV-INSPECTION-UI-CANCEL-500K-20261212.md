# Current-head CSV inspection cancellation through UI — 500k rows

## Outcome

**PASS — analyst-visible inspection cancellation and stale-preview cleanup.** The test generated a 500,000-row CSV, began full-file inspection from the Data page, waited until at least 10,000 rows had been scanned, and clicked the rendered **Cancel inspection** control. Inspection stopped before completion. The UI reported `IMPORT INSPECTION CANCELLED`, left the mapping wizard closed, kept headers/preview empty and count at zero, and preserved the active chart and its original entities and links.

- **Task:** Large-scale Q/A and UI/UX testing
- **Owner:** `/root` (single-session verification; no independent reviewer)
- **Application source baseline:** `35d078e885cfda3cf230f22a6bc9944627e31294`
- **Changed paths:** `src/main.rs` (new UI regression), this report, and README index.
- **Input:** generated temporary CSV with 500,000 uniquely identified rows; no external or production data.

## Reproduction

Focused acceptance:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline desktop_delimited_inspection_cancel_clears_stale_preview_on_large_csv -- --nocapture
```

Result: exit `0`; 1 passed, 0 failed, 224 filtered; test execution 0.11 s after compilation and fixture generation.

Full suite after adding this regression:

```sh
cargo fmt --all -- --check
git diff --check
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline
```

Formatting and diff checks exited `0`. Full release suite exited `0`: 209 passed, 0 failed, 16 ignored; duration 16.95 s. Ignored opt-in tests are not counted as passes.

## Limits

This tests CSV scanning and cancellation through the headless UI using synthetic input. It does not measure desktop compositor/GPU behavior, CSV vendor interoperability, or processing of the Clinton mailbox corpus.
