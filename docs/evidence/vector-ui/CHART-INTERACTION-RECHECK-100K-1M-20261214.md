# Large-chart interaction recheck at 100k / 1m

- **Task / owner:** Large-scale graph Q/A and UI/UX stress / Codex verification session
- **Source:** `d70ba627b12d4fb61a0a65232f4f28ed1c1369e0` on `codex/ui-00-chart-nested-conditions`
- **Input:** generated synthetic case; 100,000 entities and 1,000,000 links
- **Profile:** optimized release, headless CPU UI interaction harness

## Pointer pan, zoom, selection, and neighbor expansion

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::large_chart_pointer_pan_zoom_and_selection_remain_responsive -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed.

| Interaction | Result |
|---|---:|
| Pan press / release | 0.337 / 0.397 ms |
| Zoom action | 2.186 ms |
| Selection press / release / settle | 1.665 / 2.168 / 3.820 ms |
| Drag one entity update | 3.979 ms |
| Expand 20 neighbors | 70.149 ms across 13 progress frames; maximum frame 4.904 ms |

## High-zoom geometry refresh

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::large_chart_zoom_refresh_frames_remain_responsive -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed. Twenty zoom steps had 3.029 ms maximum, 2.918 ms P95 and 2.124 ms median frame times. Refreshed geometry became ready after 21.601 ms; the final view contained 34,998 visible entities and 1,533 rendered shapes.

All measured interaction frames stayed under 16.7 ms. Geometry readiness is asynchronous elapsed time, not a single UI frame.

## Native view status

The committed native capture remains the initial entity overview for the 10k / 100k fixture, not the topology quotient. X11 tree queries intermittently reported a 1440×900 Arch Notebook window, but subsequent X11 capture and xdotool input failed to connect; Spectacle aborted. `/dev/dri` is not exposed to this execution environment. Native quotient rendering, pointer interaction and GPU/compositor timing therefore remain unverified. The headless interaction timings above do not substitute for those checks.
