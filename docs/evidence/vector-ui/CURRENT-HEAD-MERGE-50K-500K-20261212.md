# Current-head existing-chart merge snapshot at 50k/500k — 2026-12-12

## Result

**PASS — existing-chart CSV import snapshot and merge** on 50,000 entities and 500,000 relationships. The UI prepared its immutable import snapshot in 245 bounded frames; the maximum headless chart frame was **10.564 ms**. The merge worker completed in **1,343 ms** and added the expected relationship while preserving the existing entity and relationship counts. The focused test exited 0 in 3.15 seconds.

The test uses a tiny temporary CSV against a deterministic synthetic large chart and removes its temporary directory. No corpus data is committed. Machine-readable values are in [the run artifact](artifacts/CURRENT-HEAD-MERGE-50K-500K-20261212.json).

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
CARGO_PROFILE_TEST_LTO=false \
CARGO_PROFILE_TEST_CODEGEN_UNITS=64 \
CARGO_BUILD_JOBS=1 \
cargo test --release --locked --offline \
  existing_chart_import_snapshots_50k_entities_and_500k_links_in_bounded_steps \
  -- --ignored --nocapture --test-threads=1
```

## Limits

This is synthetic headless CPU/import-worker evidence. It does not validate a real case corpus, IBM format compatibility, or native GPU/compositor presentation.
