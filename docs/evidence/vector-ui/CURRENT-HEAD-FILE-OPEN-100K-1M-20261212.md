# Current-head File → Open at 100k entities / 1m links — 2026-12-12

## Result

**PASS — File → Open, loading feedback, first chart frame, cancellation, and replacement load** on the current candidate. The generated synthetic case contained 100,000 entities and 1,000,000 links, serialized to 455,593,839 bytes (SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`). The source fixture was temporary and is not in Git.

- Loading completed in 2,304 ms and presented 442 loading-state frames; the maximum measured loading UI frame was 0.500 ms.
- First canvas frame was 2.554 ms; geometry settled in a further 25 ms; first complete frame was 4.638 ms.
- Canceling another 100k/1m load completed at worker stage 3; an immediate replacement loaded successfully with 8 entities and 8 links.
- File-menu visibility/unsaved-change confirmation and compact-window reachability passed (2 tests).

Focused stress runs exited 0. The complete optimized release suite passes (207 passed, 0 failed, 16 ignored). Binary and fixture metadata are recorded in [the run artifact](artifacts/CURRENT-HEAD-FILE-OPEN-100K-1M-20261212.json).

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
CARGO_PROFILE_TEST_LTO=false \
CARGO_PROFILE_TEST_CODEGEN_UNITS=64 \
CARGO_BUILD_JOBS=1 \
cargo test --release --locked --offline file_menu_opens_and_renders_100k_entity_1m_link_case -- --ignored --nocapture --test-threads=1

CARGO_TARGET_DIR=/tmp/arch-notebook-target \
CARGO_PROFILE_TEST_LTO=false \
CARGO_PROFILE_TEST_CODEGEN_UNITS=64 \
CARGO_BUILD_JOBS=1 \
cargo test --release --locked --offline file_menu_cancels_100k_entity_1m_link_case_load -- --ignored --nocapture --test-threads=1
```

## Limits

This is headless synthetic UI and load-worker evidence. It does not establish native GPU/compositor presentation, physical input latency, or Clinton mailbox processing.
