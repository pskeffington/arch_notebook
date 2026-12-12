# Current-head one-million parallel-record chart interaction — 2026-12-12

## Result

**PASS — chart sampling, exact route selection, maximum zoom, all-labels override, and full neighbor-record expansion** on one million parallel links between two entities.

The production chart disclosed that its visible routes are sampled while retaining all data for inspection in Connections. The test selected the exact record `PARALLEL-0500000` from an overlapping route. The zoom-5 route sample stayed at its configured maximum of 600. Enabling the show-all-labels override retained the sampled-route disclosure. Expanding the only neighbor then exposed all 1,000,000 records.

| Measure | Result |
| --- | ---: |
| Initial chart frame | 3.687 ms |
| Settled chart frame | 0.552 ms |
| Zoom-5 first / settled frames | 0.821 / 1.865 ms |
| Show-all-labels first / settled frames | 1.836 / 1.486 ms |
| One-million-record expansion | 1,621.293 ms over 283 frames |
| Maximum expansion progress frame | 8.151 ms |

The focused test exited 0 in 3.05 seconds. The full optimized suite on this source passes (207 passed, 0 failed, 16 ignored). Machine-readable output is in [the run artifact](artifacts/CURRENT-HEAD-1M-PARALLEL-EXPANSION-20261212.json).

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
CARGO_PROFILE_TEST_LTO=false \
CARGO_PROFILE_TEST_CODEGEN_UNITS=64 \
CARGO_BUILD_JOBS=1 \
cargo test --release --locked --offline \
  one_million_parallel_records_expand_without_blocking_ui \
  -- --ignored --nocapture --test-threads=1
```

## Limits

This is deterministic synthetic headless CPU UI evidence. It does not measure native GPU/compositor presentation, physical input latency, or Clinton mailbox processing.
