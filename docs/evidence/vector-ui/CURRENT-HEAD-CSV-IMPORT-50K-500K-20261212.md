# Current-head CSV desktop import at 50k entities / 500k links — 2026-12-12

## Result

**PASS — large delimited import through the desktop UI and background worker.** The generated 29,427,833-byte CSV contained 50,000 entity rows and 500,000 relationship rows. UI inspection and import into a new chart completed in **2,665 ms**; worker progress reached all 550,000 rows. The maximum measured UI polling frame was **9.215 ms**, below the 16.667 ms target. The test exited 0 in 2.81 seconds.

The test generated and removed the CSV fixture. No source rows or generated data are committed. Machine-readable measurements are in [the run artifact](artifacts/CURRENT-HEAD-CSV-IMPORT-50K-500K-20261212.json).

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
CARGO_PROFILE_TEST_LTO=false \
CARGO_PROFILE_TEST_CODEGEN_UNITS=64 \
CARGO_BUILD_JOBS=1 \
cargo test --release --locked --offline \
  desktop_delimited_import_applies_50k_entities_and_500k_links_from_worker \
  -- --ignored --nocapture --test-threads=1
```

## Limits

This validates a synthetic CSV through Arch Notebook's own UI/import path. It does not establish real-corpus correctness, IBM import compatibility, native GPU/compositor presentation, or physical input latency.
