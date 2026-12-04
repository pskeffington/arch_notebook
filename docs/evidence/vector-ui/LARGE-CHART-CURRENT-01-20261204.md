# Large chart UI current-source rerun — 2026-12-04

## Handoff

- **Task / owner:** Large-scale graph UI regression QA / Codex session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source commit:** `7b25b111ace2381d48ce2df683b81e5bbfd69d29`.
- **Baseline:** `14c3c1b375dcf250711e6046ffd69bce31a6b8d5`.
- **Scope:** Current-source Rust regression suite, deterministic in-flight shortest-path cancellation, and synthetic 10,000-entity / 100,000-record production chart UI performance rerun.
- **Changed paths:** `src/main.rs`, `docs/build-acceptance.md`, this evidence file.

## Results

| Gate | Result | Evidence |
| --- | --- | --- |
| Deterministic in-flight search cancellation | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target CARGO_PROFILE_TEST_DEBUG=0 cargo test --locked --offline shortest_path_scan_stops_when_cancelled_midway_through_large_link_snapshot -- --nocapture` — exit 0; 1 passed. The test flips cancellation at the 2,048-link checkpoint and verifies the scan stops at that checkpoint without returning a path. |
| Full offline Rust suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target CARGO_PROFILE_TEST_DEBUG=0 cargo test --workspace --locked --offline` — exit 0; 148 passed, 0 failed, 3 ignored, 11.28 seconds. This includes the 10k-entity/100k-link asynchronous route test, 100k-link hub/record tests, and 10k-row topology virtualization. |
| Formatting and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check` — exit 0. |
| Deterministic stress fixture | **PASS** | `python3 scripts/generate-chart-fixtures.py --family dense --nodes 10000 --output /tmp/arch-notebook-dense-10k.case.json` — exit 0; 10,000 entities, 100,000 relationship records; SHA-256 `8f7127eee91ab5ea912e0865755202f3b05b35d0347012774c056ddd948318a8`, matching the previously recorded fixture. |
| Optimized full-app chart frame and egui CPU tessellation | **PASS, timing recorded** | `ARCH_NOTEBOOK_CHART_RENDER_BENCH_CASE=/tmp/arch-notebook-dense-10k.case.json ARCH_NOTEBOOK_CHART_RENDER_BENCH_DATASET_LABEL='Synthetic 10k entities / 100k records, in-flight cancellation test source' ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=3 ARCH_NOTEBOOK_CHART_RENDER_BENCH_WARMUPS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_DEBUG=0 cargo test --release --locked --offline benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --nocapture` — exit 0; 1 passed. Culling-enabled median frame build 22.40 ms and tessellation 0.67 ms; culling-disabled median frame build 22.24 ms and tessellation 0.67 ms. Both variants emitted 11,550 clipped shapes and 59,026 mesh vertices. Each timing uses three measured frames after one warmup. |
| Clinton retained-corpus rerun | **BLOCKED** | The documented file `/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json` is absent in this session; no SMB/CIFS mount is visible. The small local `service--frd-pwmia-311-93502.case.json` contains one entity and is not the Clinton dataset. No Clinton result is claimed. |
| Native pointer/visual acceptance | **BLOCKED** | `DISPLAY=:0` and `WAYLAND_DISPLAY=wayland-1` are set, but `wayland-info` fails with `Operation not permitted`. Headless rendering does not verify contrast, native pointer behavior, GPU presentation, compositor time, or input-to-display latency. |

## Limits and next action

The optimized benchmark is a headless CPU measurement, not an FPS or 60 Hz acceptance result. The three ignored tests include two tests that require the retained Clinton case and one separate opt-in chart benchmark. Re-run those corpus-dependent checks after the share's case JSON is available in the execution filesystem, then complete native pointer and visual acceptance on a permitted display.
