# CSV import and existing-chart merge at 50k / 500k

- **Task / owner:** Large-scale graph Q/A and import UI acceptance / Codex verification session
- **Baseline:** `d9e1aecbf41e3aa1d4fd7f5a7117339baf99971d` on `codex/ui-00-chart-nested-conditions`
- **Profile:** optimized release, offline
- **Input:** generated synthetic CSV fixtures; no Clinton mailbox data

## Existing-chart snapshot and merge

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::existing_chart_import_snapshots_50k_entities_and_500k_links_in_bounded_steps -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed. Importing one relationship into the existing 50,000-entity / 500,000-link case snapshots the chart across 245 bounded UI steps. Maximum measured headless Chart frame was 9.551 ms. The worker materialized and merged one relationship in 1,108 ms; counts stayed unchanged during snapshot and the link count increased by exactly one after completion. The test removes its temporary CSV directory.

## Full desktop CSV import, repeated three times

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::desktop_delimited_import_applies_50k_entities_and_500k_links_from_worker -- --ignored --exact --nocapture --test-threads=1
```

All three runs **PASS**, exit 0; 1 passed each. Each generated 29,427,833-byte CSV import applied 50,000 entities and 500,000 links from 550,000 input rows, and cleaned its temporary directory.

| Run | Worker + apply | Maximum UI poll frame |
|---|---:|---:|
| 1 | 2,629 ms | 16.328 ms |
| 2 | 2,667 ms | 11.427 ms |
| 3 | 2,381 ms | 9.409 ms |

All samples stayed below the 16.7 ms target, but the first left only 0.372 ms of margin. Keep the first sample visible as a near-budget observation rather than summarizing only the faster repetitions.

These are headless CPU/UI results. They do not establish native GPU/compositor timing, real-corpus behavior, or interoperability with an external CSV producer.
