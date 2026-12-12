# Current-head GraphML import through the UI — 2026-12-12

## Result

**PASS — generated 100,000-item GraphML imported through the production UI path.** The 5,066,856-byte fixture contained 10,000 entities and 90,000 relationships. The background parse, validation, import review/apply pipeline completed in **5,991 ms** across 2,440 UI frames. The largest measured UI frame was **10.555 ms**, below the 16.667 ms frame target. The test exited 0 in 6.05 seconds.

The test creates and removes its own temporary fixture. No generated input or imported case data is committed. Machine-readable results are in [the run artifact](artifacts/CURRENT-HEAD-GRAPHML-IMPORT-100K-20261212.json).

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
CARGO_PROFILE_TEST_LTO=false \
CARGO_PROFILE_TEST_CODEGEN_UNITS=64 \
CARGO_BUILD_JOBS=1 \
cargo test --release --locked --offline \
  graphml_import_applies_100k_items_without_blocking_the_ui \
  -- --ignored --nocapture --test-threads=1
```

## Limits

This is synthetic headless CPU UI evidence. It does not verify IBM Analyst's Notebook interoperability, native GPU/compositor presentation, or input-to-display latency.
