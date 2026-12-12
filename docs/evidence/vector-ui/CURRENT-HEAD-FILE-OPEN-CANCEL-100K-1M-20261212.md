# Current-head file-open cancellation stress — 100k entities / 1m links

## Outcome

**PASS.** On source commit `63017ddccee2867ba3710bbec0a49e061a2fac17`, the opt-in release-mode headless UI stress test generated and began opening a 455,593,839-byte case containing 100,000 entities and 1,000,000 links. The user-facing cancellation action completed in **0 ms at millisecond precision**. The background reader observed cancellation (worker stage `3`), the prior 8-entity/8-link case remained active, and an 8-entity/8-link replacement case loaded successfully while the cancelled worker wound down.

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline file_menu_cancels_100k_entity_1m_link_case_load -- --ignored --nocapture
```

Observed result: exit `0`; 1 passed, 0 failed, 0 ignored, 222 filtered; test duration 1.76 s. The test creates its synthetic stress case in a uniquely named temporary directory and removes it through the test cleanup guard. No production data was read or changed.

The complete optimized test suite was then run with:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline
```

Observed result: exit `0`; 207 passed, 0 failed, 16 ignored; suite duration 14.40 s. The ignored tests are opt-in scale/native checks and were not counted as passes.

## Scope

This validates the headless UI cancellation and replacement-load path at one million links. It does not measure physical desktop/compositor rendering, GPU performance, or PDF/mailbox/Qwen processing.
