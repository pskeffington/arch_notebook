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

## Debug-versus-release frame gate follow-up — 2026-12-12

The GUI QA package run executed the full debug suite and exposed that this test applied the release 16.7 ms frame threshold even with debug assertions and instrumentation enabled. One debug sample reached 47.152 ms despite preserving the expected parse error and active chart. The test now always asserts those correctness outcomes and records the debug frame, but only enforces the 16.7 ms timing threshold in optimized builds, matching the other release timing gates.

- Focused debug rerun after the adjustment: **PASS**, exit 0; parse error reported, five original entities and five links preserved, 159 frames, max debug frame 32.573 ms. This is diagnostic debug timing, not a performance pass.
- Release behavior: the timing assertion remains active under `--release`. Full optimized-suite validation for the current branch is recorded in [dense topology compression evidence](DENSE-TOPOLOGY-COMPRESSION-01-20261212.md#latest-committed-source-validation).
- Package issue found in the same run: `fixtures/chart/community-review.case.json` was missing although its deterministic generator and manifest hash existed. Regeneration matched the manifest SHA-256 `ca5970321189695721a2a83f81b4c49a24c163f368780294ecdcf2dd2e29ec30`; all 17 GUI QA helper tests then passed. The fixture is committed separately.
