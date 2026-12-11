# 3× chart transform refresh profile — 2026-12-11

## Handoff

- **Task / owner:** profile the Graphify-Labs review's open dense-geometry refresh candidate / Codex implementation session.
- **Baseline:** `codex/ui-00-chart-nested-conditions`, source commit `e44ba970f2b704ca4dfe2a1bdd644bee71c45021`.
- **Scope:** measure production chart frames during repeated zoom changes and measure time until the latest geometry is published on a 100k-entity / 1m-link chart.
- **Changed paths:** `src/main.rs` (opt-in stress test), this report, the README status entry, and two raw test logs.
- **Data:** generated in-memory synthetic chart only; no retained Clinton case or source data was opened or modified.

## Method

The new ignored test sends 20 separate 120-point wheel events over the production chart at 1440×900. Every update changes the zoom key, causing the production geometry worker to cancel/restart during refresh. It records each full headless app frame, waits for the latest geometry cache, then checks that all entity positions remain available while viewport-visible indices are bounded below the full 100k entities. The final zoom is 3× and the cached overview is present.

With `ARCH_NOTEBOOK_TRANSFORM_REFRESH_FRAME_BUDGET=1`, optimized runs assert every measured zoom frame stays below 16.7 ms. The final-ready time is wall-clock time through repaint/poll iterations, including 1 ms test sleeps; it is a readiness measure rather than a single frame or pure worker CPU time.

## Acceptance results

| Gate | Result | Evidence |
| --- | --- | --- |
| 100k / 1m transform-refresh frames at 3× | **PASS** | Three release-profile runs passed the 16.7 ms gate. Max frames: 13.049, 12.362, and 12.371 ms; medians: 8.661, 9.550, and 8.924 ms; P95: 11.367, 12.106, and 12.176 ms. [Raw release runs](artifacts/CHART-ZOOM-REFRESH-100K-1M-20261211.log). |
| Latest transform geometry publication | **PASS** | Full 100k-position cache and dense overview published at 3× in 7.965, 7.593, and 8.096 ms wall time. Each run had 34,998 viewport-visible entities and rendered 4,174 shapes. These counts preserve full positions and disclose the current high-zoom visible subset. [Raw release runs](artifacts/CHART-ZOOM-REFRESH-100K-1M-20261211.log). |
| Full optimized suite | **PASS** | 218 discovered, 205 passed, 0 failed, 13 ignored; serialized run. [Full release log](artifacts/CHART-ZOOM-REFRESH-FULL-RELEASE-20261211.log). |
| Formatting / whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check`, exit 0. |
| Spatial-index candidate | **NOT JUSTIFIED BY THIS PROFILE** | The current worker-backed refresh stays below the measured 16.7 ms frame budget and the final geometry becomes available within about 8 ms. This profile provides no measured evidence that a second spatial index would materially improve the tested workload. Keep the existing cache/worker design; reconsider only if a larger or less evenly distributed real chart shows missed frame budgets or unacceptable interaction delay. |
| Native GPU/compositor / real corpus | **OPEN** | Headless synthetic CPU results only; native compositor and retained Clinton corpus acceptance are not established by this run. |

## Reproduction

```sh
cargo fmt --all -- --check
git diff --check

ARCH_NOTEBOOK_TRANSFORM_REFRESH_FRAME_BUDGET=1 \
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
  cargo test --release --locked --offline \
  large_chart_zoom_refresh_frames_remain_responsive \
  -- --ignored --nocapture --test-threads=1

CARGO_TARGET_DIR=/tmp/arch-notebook-target \
  cargo test --release --locked --offline -- --test-threads=1
```

## Handoff status

The open transform-refresh candidate was profiled at the previously documented 100k / 1m scale and 3× maximum zoom. No product spatial-index change is indicated by these results. Continue UI acceptance with real imported cases and native presentation when those environments are available.
