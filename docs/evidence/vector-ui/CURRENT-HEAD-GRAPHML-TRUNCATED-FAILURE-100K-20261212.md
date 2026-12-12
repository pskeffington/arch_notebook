# Current-head malformed GraphML recovery at 100k items

## Outcome

**PASS — malformed import rejected and active chart preserved.** A generated 5,066,855-byte GraphML input contained 10,000 node elements and 90,000 edge elements but had a deliberately truncated closing tag. The background UI reported a parse error explaining that the final closing-tag delimiter was missing. The active chart remained selected with its original 5 entities and 5 links; no partial import was applied. Maximum measured headless UI frame was **9.784 ms**, below the 16.7 ms test threshold. The test completed in 268 ms over 89 UI frames.

- **Task:** Large-scale QA and UI/UX failure recovery
- **Owner:** `/root` (single-session verification; no independent reviewer)
- **Application source baseline:** `6ee65f822334cfd98c07464173cba3e8eb0d72f4`
- **Changed paths:** `src/main.rs` (new regression test), this evidence report, and README index.
- **Input:** test-generated synthetic GraphML in a temporary directory; no external or production data.

## Reproduction

Focused acceptance:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline graphml_ui_rejects_large_truncated_import_without_mutating_active_chart -- --nocapture
```

Result: exit `0`; 1 passed, 0 failed, 223 filtered; test duration 0.30 s. The fixture is removed by the temporary-directory cleanup guard.

Full release suite after adding the regression test:

```sh
cargo fmt --all -- --check
git diff --check
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline
```

Observed results: formatting and diff checks exited `0`; full suite exited `0` with 208 passed, 0 failed, 16 ignored, 0 filtered; suite duration 16.18 s. Ignored opt-in tests are not counted as passes.

## Limits

This verifies parsing failure recovery and chart preservation through the headless UI. It does not measure native compositor/GPU behavior, third-party GraphML compatibility beyond this generated input, or the Clinton mailbox corpus.
