# Large import failure handling and GraphML scale

- **Task / owner:** Large-scale graph Q/A and import UI acceptance / Codex verification session
- **Baseline:** `a8166f63b35f83087c6fa653ec259a1ce22ad907` on `codex/ui-00-chart-nested-conditions`
- **Profile:** optimized release, offline
- **Fixtures:** generated synthetic payloads; no Clinton mailbox content

## Late parse failure on a 64 MiB case

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::large_malformed_case_load_keeps_active_case_and_ui_responsive -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed. The 67,108,912-byte JSON file fails late in parsing. It is rejected in 66 ms; the active case is preserved across 30 UI frames with a 1.309 ms maximum frame. The test's cleanup guard removes its temporary directory.

## 100k-item GraphML worker

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::graphml_import_worker_processes_100k_items_without_ui_thread_work -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed. A generated 5,066,856-byte GraphML file with 10,000 nodes and 90,000 edges produced 100,000 validated rows in 5.767 s on the worker. The test removes its temporary directory.

## 100k-item GraphML import through the desktop UI path

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::graphml_import_applies_100k_items_without_blocking_the_ui -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed. The app applies the generated import to a new chart with 10,000 entities and 90,000 relationships. The UI remained responsive for 2,713 frames; the maximum frame was 7.826 ms. Total import time was 6.822 s, and the fixture directory was removed.

These are headless CPU results. They do not establish native input/GPU behavior, interoperability with IBM's GraphML expectations, or processing of the real Clinton corpus.
