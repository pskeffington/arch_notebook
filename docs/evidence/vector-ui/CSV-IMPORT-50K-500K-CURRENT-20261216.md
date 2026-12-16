# Current-source delimited import stress — 2026-12-16

**Task / owner:** Large-case import responsiveness and cancellation QA / Codex
**Branch / tested source:** `codex/ui-00-chart-nested-conditions` / `999ff3cecbe69733c263d630d9c82f3f0400380d`
**Profile:** Optimized release test harness with headless UI frames

## 50k entity / 500k relationship import

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::desktop_delimited_import_applies_50k_entities_and_500k_links_from_worker -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit code 0; 1 passed in 2.48 seconds.

```text
CSV_DESKTOP_50K_500K input_bytes=29427833 entities=50000 links=500000 worker_plus_apply_ms=2316 max_progress_rows=550000 max_poll_frame_ms=9.325
```

The 29,427,833-byte CSV imported all 50,000 entities and 500,000 links through the worker-backed UI path. Progress advanced through 550,000 rows, and the slowest poll frame was 9.325 ms.

## Cancellation preserves the active chart

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::desktop_delimited_import_cancel_keeps_large_case_unchanged -- --exact --nocapture --test-threads=1
```

**PASS**, exit code 0; 1 passed, 0 failed, 0 ignored; 0.07 seconds. The test writes a 500,000-row fixture, cancels after worker progress begins, and asserts the active chart ID and its original entity/link counts remain unchanged.

An initial invocation incorrectly added `--ignored`; it matched zero tests and is not counted as a pass. The exact non-ignored command above ran the intended test.

These are synthetic, headless CPU checks. They do not establish native visual/input behavior, IBM format interoperability, or processing of the absent Clinton corpus.
