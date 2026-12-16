# Reuse paint-visible entities in dense overview refresh

- **Task / owner:** Reduce high-zoom transform-refresh delay on large charts / Codex
- **Branch:** `codex/ui-00-chart-nested-conditions`
- **Baseline:** `85c0af621aa36bfe2a4d712fba0c48d23b745034`
- **Scope:** Avoid scanning every entity a second time when building the dense screen overview after a transform.

## Finding and change

The dense chart position worker first enumerated paint-visible entity indices, then independently iterated all entities again to build the dense screen overview. At 3× zoom on the 100k-entity fixture, only 34,998 entities were visible, so the second full scan revisited nearly two thirds of entities whose cards could not intersect the viewport.

The worker now feeds the already computed paint-visible indices to dense overview construction. The overview retains its existing finite-position and center-in-viewport checks; the paint-visible list is a conservative superset that includes partial cards. The test compares the new overview to a reference full-entity scan for marker counts, marker contents, hit-test indices, community centers, and visible entity count.

## Release-mode high-zoom probe

Command (run three times on the candidate):

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target ARCH_NOTEBOOK_TRANSFORM_REFRESH_FRAME_BUDGET=1 cargo test --release --locked --offline tests::large_chart_zoom_refresh_frames_remain_responsive -- --ignored --exact --nocapture --test-threads=1
```

All three candidate runs **PASS** on a generated 100,000-entity / 1,000,000-link chart at 3× zoom. All 20 zoom-event frames stayed below the 16.7 ms gate; 34,998 entities were within view.

| Candidate run | Max zoom frame | Median zoom frame | Latest complete geometry ready |
|---|---:|---:|---:|
| 1 | 2.838 ms | 1.912 ms | 15.469 ms |
| 2 | 2.846 ms | 1.920 ms | 18.700 ms |
| 3 | 3.369 ms | 2.294 ms | 16.356 ms |

The single immediately preceding baseline run at commit `85c0af6` took 34.990 ms for latest geometry to become ready (20 zoom frames max 4.299 ms). The candidate refreshes were 46.6%–55.8% faster than that single baseline observation. This is not a controlled multi-run A/B: report it as a promising measured reduction, not a statistically established improvement. Candidate median refresh was 16.356 ms.

## Verification

| Check | Result |
|---|---|
| Full-scan vs visible-index dense overview: visible count, markers, hit-test indices, community centers | **PASS**, exact equality |
| Release 100k/1m high-zoom frame budget | **PASS**, three runs; max zoom frame 3.369 ms |
| `cargo fmt --all -- --check` | **PASS** |
| `git diff --check` | **PASS** |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | **PASS**, 282 passed, 0 failed, 22 ignored; 87.83 s |

## Acceptance and limits

- Remove a redundant full-case scan at high zoom: **PASS**.
- Preserve dense overview and picking output against the previous full scan: **PASS** on the generated scale fixture.
- Native compositor/GPU timing and the named Clinton corpus remain **UNVERIFIED**.

This is headless release-profile CPU evidence, not native presentation performance or release readiness.
