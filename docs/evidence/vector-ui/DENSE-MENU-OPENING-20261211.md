# Dense chart menu opening latency — 2026-12-11

## Result

**PASS — app update plus egui tessellation stays below the 16.667 ms frame budget** on a deterministic fictional case with 40,000 entities, 400,000 links, and 100 distinct relationship types. The fixture is temporary and is not included in the repository.

The pre-fix activation frames measured 45.541 ms for the relationship filter and 67.947 ms for the `＋ Link` menu. Profiles attributed the former to an eager 40.275 ms relationship-type cache build and the latter to synchronous construction of endpoint options.

The first batched implementation passed App::update-only timing, but the new combined measurement found an 18.997 ms Link-menu frame. Reducing entity-option batches from 4,096 to 2,048 fixed that spike. The final Link-menu scan prepared all 40,000 endpoint options and 105 relationship-type options over 196 frames; its maximum app-update plus tessellation time was **12.568 ms**. The relationship filter prepared 105 options over 98 frames with a maximum combined frame of **6.070 ms**. Both controls displayed their preparation indicator. The same focused benchmark command passed twice in the final run (2 passed, 0 failed).

## Reproduction

```sh
ARCH_NOTEBOOK_RELATIONSHIP_FILTER_STRESS_CASE=/path/to/fictional-large-case.json \
  CARGO_TARGET_DIR=/tmp/arch-notebook-target \
  CARGO_PROFILE_TEST_LTO=false \
  CARGO_PROFILE_TEST_CODEGEN_UNITS=64 \
  CARGO_BUILD_JOBS=1 \
  cargo test --release --locked --offline benchmark_dense_ -- --ignored --nocapture --test-threads=1
```

The final command exited 0. It compiled the optimized test binary in 3m40s; both focused stress tests completed in 4.88s. `cargo fmt --all -- --check`, `git diff --check`, and `cargo check --tests --release --locked --offline` also passed.

The implementation scans relationship types and prepares entity/link menu options incrementally while showing a preparation indicator. The entity-option batch size is 2,048; relationship-type scans use batches of 4,096. See `src/main.rs` for the implementation and opt-in stress tests.

## Limits

This measures headless CPU app-update and egui tessellation work. It does not measure native GPU/compositor presentation or hardware input latency. The synthetic fixture is not the Clinton mailbox and its timing must not be attributed to Clinton-data processing.
