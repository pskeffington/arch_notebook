# Dense chart menu opening latency — 2026-12-11

## Scope and result

**PASS — menu option preparation stays responsive in the recorded App::update measurements. BLOCKED — combined app-update plus egui-tessellation timing on the latest harness.** This stress run used a deterministic fictional case with 40,000 entities, 400,000 links, and 100 distinct relationship types. The case is temporary and is not included in the repository.

The pre-fix activation frames measured 45.541 ms for the relationship filter and 67.947 ms for the `＋ Link` menu. Profiles attributed the former to an eager 40.275 ms relationship-type cache build and the latter to synchronous construction of 40,000 endpoint options.

After moving option construction into bounded frame batches, the recorded headless App::update-only stress runs completed in 98 preparation frames and exposed 105 options. The maximum measured App::update frame was 4.441 ms for opening the relationship filter and 14.415 ms for opening the `＋ Link` menu. Both were below the 16.667 ms frame budget, and both showed their preparation indicators. The full release test suite passed at that point (207 passed, 0 failed, 16 ignored).

The stress harness now also tessellates produced egui shapes and sums tessellation time with App::update. Its test target compiles with `cargo check --tests --release --locked --offline` (exit 0), but the latest optimized stress-test command did not return an exit status and left no Cargo/rustc process running. Therefore the combined measurement is **BLOCKED / not verified**. The App::update-only measurements above must not be treated as combined frame or GPU timing.

## Reproduction

The stress test is opt-in and expects a large case JSON through `ARCH_NOTEBOOK_RELATIONSHIP_FILTER_STRESS_CASE`:

```sh
ARCH_NOTEBOOK_RELATIONSHIP_FILTER_STRESS_CASE=/path/to/fictional-large-case.json \
  CARGO_TARGET_DIR=/tmp/arch-notebook-target \
  CARGO_PROFILE_TEST_LTO=false \
  CARGO_PROFILE_TEST_CODEGEN_UNITS=64 \
  CARGO_BUILD_JOBS=1 \
  cargo test --release --locked --offline benchmark_dense_ -- --ignored --nocapture --test-threads=1
```

The production implementation scans relationship types and prepares entity/link menu options incrementally while showing a preparation indicator. See `src/main.rs` for the implementation and opt-in stress tests.

## Limits

This is headless CPU-side UI evidence. It does not measure native GPU/compositor presentation, hardware input latency, or behavior on the real Clinton mailbox case. The test fixture contains fictional data and must not be used to make claims about real-corpus processing speed.
