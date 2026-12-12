# Current-head zoom refresh at 100k/1m — 2026-12-12

## Result

**PASS — 20 successive zoom changes on a generated 100,000-entity / 1,000,000-link chart.** Per-update frames ranged from **2.248 to 6.351 ms** (median 4.128 ms). The newest geometry became ready in **9.954 ms** at zoom 3.0, with 34,998 entities visible in the current viewport. The focused optimized test exited 0 in 1.74 seconds.

Machine-readable values are in [the run artifact](artifacts/CURRENT-HEAD-ZOOM-REFRESH-100K-1M-20261212.json).

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
CARGO_PROFILE_TEST_LTO=false \
CARGO_PROFILE_TEST_CODEGEN_UNITS=64 \
CARGO_BUILD_JOBS=1 \
cargo test --release --locked --offline \
  large_chart_zoom_refresh_frames_remain_responsive \
  -- --ignored --nocapture --test-threads=1
```

## Limits

This is synthetic headless CPU UI evidence, not native GPU/compositor presentation or physical input latency. It does not use the Clinton mailbox corpus.
