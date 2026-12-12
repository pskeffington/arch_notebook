# Current-head pointer interaction at 100k/1m — 2026-12-12

## Result

**PASS — pan, zoom, selection, entity drag, and selected-item expansion** on a generated 100,000-entity / 1,000,000-link chart using headless pointer events.

| Interaction | Measured time |
| --- | ---: |
| Pan press / release | 4.228 / 3.717 ms |
| Zoom update | 4.182 ms |
| Selection press / release / settle | 3.616 / 3.356 / 4.493 ms |
| Drag update (one entity moved) | 1.823 ms |
| Expand 20 selected neighbors | 41.306 ms over 10 frames; maximum frame 2.873 ms |

The chart retained the selected state and only moved the dragged entity. The focused test exited 0 in 1.89 seconds. Machine-readable results are in [the run artifact](artifacts/CURRENT-HEAD-POINTER-100K-1M-20261212.json).

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
CARGO_PROFILE_TEST_LTO=false \
CARGO_PROFILE_TEST_CODEGEN_UNITS=64 \
CARGO_BUILD_JOBS=1 \
cargo test --release --locked --offline \
  large_chart_pointer_pan_zoom_and_selection_remain_responsive \
  -- --ignored --nocapture --test-threads=1
```

## Limits

This is synthetic headless CPU event/UI evidence, not physical input-to-display latency or native GPU/compositor presentation. It does not measure Clinton mailbox processing.
