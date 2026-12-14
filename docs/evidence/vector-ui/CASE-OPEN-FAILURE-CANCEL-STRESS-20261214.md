# Large case open cancellation and malformed-input stress

- **Task / owner:** Large-scale graph Q/A and UI/UX acceptance / Codex orchestrator
- **Branch / source:** `codex/ui-00-chart-nested-conditions`, product code `e7c98311e934f6730e0a7ade579d2d530806800e`; current branch commits since then contain evidence updates only.
- **Scope:** File → Open cancellation of a generated 100k-entity / 1m-link case and failure handling for a large malformed JSON file. Optimized headless CPU tests; not native GPU/presentation tests.

## Cancel million-link case open

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::file_menu_cancels_100k_entity_1m_link_case_load -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 test passed in 1.83 s. The generated input was 455,593,839 bytes, containing 100,000 entities and 1,000,000 relationships. Cancellation returned in 0 ms at the test's millisecond resolution; the worker reached cancellation stage 3 rather than parsing the whole file. The active case and path were preserved, then an 8-entity / 8-relationship replacement case loaded while the canceled worker unwound. The test's temporary case directory was removed.

## Fail safely on a late JSON parse error

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::large_malformed_case_load_keeps_active_case_and_ui_responsive -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 test passed in 0.11 s. The 67,108,912-byte input contained a 64 MiB JSON string followed by invalid trailing data, forcing late failure. The active case, entities, links, and path remained unchanged; the UI rendered 34 progress frames and the slowest update was 1.690 ms. Failure feedback remained visible.

These checks cover large import cancellation and recovery with synthetic files. They do not validate the unavailable Clinton email case or any native compositor path.
