# Large-scale UI stress results — 2026-12-11

## Run context

Repository branch: `codex/ui-00-chart-nested-conditions`. Tests ran against the optimized release test profile with `CARGO_PROFILE_TEST_LTO=false` and `CARGO_PROFILE_TEST_CODEGEN_UNITS=64`; artifacts stayed in `/tmp/arch-notebook-target`. These are headless CPU/UI-build measurements, not native GPU, compositor, or presentation measurements.

## PASS — 100k/1m chart interaction and one-million-record inspection

Command:

```sh
CARGO_PROFILE_TEST_LTO=false CARGO_PROFILE_TEST_CODEGEN_UNITS=64 \
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target \
cargo test --release --locked --offline \
  large_chart_pointer_pan_zoom_and_selection_remain_responsive \
  -- --ignored --nocapture --test-threads=1
```

Observed values:

- 100k-entity drag update: 6.993 ms; exactly one selected entity moved.
- Navigator pan down frame: 8.041 ms; release frame: 8.339 ms.
- Pointer-anchored zoom frame: 9.327 ms.
- Entity selection press/release/settle frames: 8.183 / 9.384 / 8.798 ms.
- Million-record linked-row expansion: 1.429 s total; 275 progress frames; maximum progress frame 10.987 ms; all 1,000,000 relationship rows exposed for the selected neighbor.
- Test result: 1 passed, exit 0, 2.85 s.

The previous `pan_ms` timing wrapped a helper that rendered both pointer-down and pointer-up frames. It measured the combined click (18.233 ms in one run), not one frame. The test now times those frames separately; neither measured frame exceeded 16.7 ms in this run.

## PASS — repeated high-zoom refresh

`large_chart_zoom_refresh_frames_remain_responsive` ran 20 zoom steps on 100k entities / 1m links. Frame-build distribution: min 7.646 ms, median 9.893 ms, mean 10.383 ms, p95 13.282 ms, max 13.443 ms. Latest geometry was ready in 9.179 ms; 34,998 entities were visible and 4,174 shapes were rendered. Result: 1 passed, exit 0, 1.82 s.

## PASS — 50k/500k chart merge and delimited import

- Existing-chart merge snapshot: 50,000 entities, 500,000 links; 245 Chart-page frames; maximum frame 12.518 ms; snapshot plus merge 1.910 s. Test: `existing_chart_import_snapshots_50k_entities_and_500k_links_in_bounded_steps`; 1 passed, exit 0, 3.61 s.
- Desktop CSV import: 29,427,833 input bytes; 50,000 entities, 500,000 links; worker plus UI apply 2.156 s; 550,000 progress rows; maximum poll frame 10.165 ms. Test: `desktop_delimited_import_applies_50k_entities_and_500k_links_from_worker`; 1 passed, exit 0, 2.33 s.

## PASS — 100k-item GraphML UI import

`graphml_import_applies_100k_items_without_blocking_the_ui` imported 10,000 entities and 90,000 links from a 5,066,856-byte GraphML file. It rendered 2,512 UI frames during 6.205 s of processing; maximum frame was 9.103 ms. Result: 1 passed, exit 0, 6.25 s.

## PASS — topology pane tail labels

`topology_analysis_panel_resolves_tail_proxy_labels_at_scale` resolved eight tail proxy labels from a 100,000-entity case at 1440×1600. Across 20 frame builds: min 6.922 ms, median 7.132 ms, mean 7.688 ms, p95 9.741 ms, max 9.742 ms. Result: 1 passed, exit 0, 0.44 s.

## PASS — full release suite and source checks

- `cargo fmt --all -- --check`: exit 0.
- `git diff --check`: exit 0.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --release --locked --offline`: exit 0.
- Full optimized release test suite: 206 passed, 0 failed, 14 ignored, 18.79 s.

## Open performance and environment items

- The 100k/1m topology worker and panel test passed its worker-poll budget, but complete headless app frames peaked at 26.002 ms and 32.542 ms across two runs. Full-frame tail latency remains open.
- The 100k/1m File → Open test passed twice for its first complete overview (9.56 ms and 10.83 ms; load 2.015 s and 1.993 s, with 386 and 381 loading frames). One earlier run exceeded the single-frame budget at 33.735 ms; no cause was established.
- Cancellation of a 100k/1m load completed in 0 ms at worker stage 3, and the replacement case loaded successfully.
- Native display, GPU/compositor presentation, and live Trans/Kubernetes processing were not verified in this sandbox. The local Kube API socket remained inaccessible.
- The local Clinton PDF speed report is separate; it covers PDF text extraction, not Clinton mailbox case loading or graph analysis.

## Retest after topology frame fix

These opt-in tests ran against the topology completion and selection-index changes in commit `542de2011e3c22476d405e65ebd44c5c611c0c95` using the optimized release test binary. The file-open test generated and removed its temporary 455,593,839-byte 100k/1m case.

- `file_menu_opens_and_renders_100k_entity_1m_link_case`: **PASS**. Load 2.226 s over 426 loading frames; maximum loading UI frame 0.604 ms; first complete overview frame 5.193 ms.
- `large_chart_pointer_pan_zoom_and_selection_remain_responsive`: **PASS**. Drag 2.410 ms; pan press/release 3.742/4.069 ms; zoom 3.360 ms; select press/release/settle 4.067/4.900/5.740 ms. Expanding one million linked rows took 53.949 ms over 12 progress frames; maximum progress frame 4.798 ms.
- `large_chart_zoom_refresh_frames_remain_responsive`: **PASS**. Twenty high-zoom frame builds: min 2.151 ms, median 3.787 ms, mean 3.891 ms, p95 5.812 ms, max 5.911 ms. Geometry refresh completed in 14.980 ms; 34,998 visible entities and 4,174 rendered shapes.

These remain headless CPU measurements; they do not verify native GPU/compositor presentation.

### Import and merge retest on the same source commit

- `existing_chart_import_snapshots_50k_entities_and_500k_links_in_bounded_steps`: **PASS**. Existing-chart merge processed 50,000 entities and 500,000 links across 245 bounded snapshot frames; maximum chart frame 12.027 ms; snapshot plus merge 1.359 s.
- `desktop_delimited_import_applies_50k_entities_and_500k_links_from_worker`: **PASS**. 29,427,833-byte CSV produced 50,000 entities and 500,000 links; worker plus apply 2.186 s; maximum poll frame 9.923 ms.
- `graphml_import_applies_100k_items_without_blocking_the_ui`: **PASS**. 5,066,856-byte GraphML produced 10,000 entities and 90,000 links over 2,463 UI frames in 6.054 s; maximum UI frame 9.495 ms.
- `graphml_import_worker_processes_100k_items_without_ui_thread_work`: **PASS**. The separate worker-only path processed the 5,066,856-byte, 100,000-item GraphML workload in 5.614 s.
- `file_menu_cancels_100k_entity_1m_link_case_load`: **PASS**. Cancellation of the 455,593,839-byte case completed in 0 ms at worker stage 3; opening a replacement case succeeded with all eight entities and links loaded.

All four tests used temporary test inputs and left no generated case files in the repository.

Native Wayland and input automation remain **BLOCKED** in this sandbox. With `DISPLAY=:0` and `WAYLAND_DISPLAY=wayland-1`, `wayland-info` exited 255 with `failed to create display: Operation not permitted`; the X11 visible surface is checked below, but native interaction and GPU frame timing remain unverified.

## Native X11 first-run visual check

The optimized application was built from the current branch with `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline` (exit 0; 2m41s), then launched with an isolated temporary data directory on the host X11 display. `xwininfo` confirmed window title **Arch Notebook · Link Analysis**, size 1440×900, on a 2560×1440 KWin desktop. The first-run **Harbor Light // Sample Case** workspace rendered its toolbar, chart, navigator, analysis panel, and ready-to-save status.

The cropped, app-only screenshot is [ARCH-NOTEBOOK-NATIVE-FIRST-RUN-20261211.png](artifacts/ARCH-NOTEBOOK-NATIVE-FIRST-RUN-20261211.png), 1448×934 pixels, SHA-256 `831a1dc8e2a4cddc6c41a423244c4d05b823ca59b56804a9e2e9c5edf3e211fb`. No obvious clipping or missing panel was visible in this first-run view. This is a visual launch check, not GPU frame-time or interaction acceptance. Native input injection could not proceed: `xdotool` returned `Failed creating new xdo instance`; Wayland access also remains denied. The app was launched against `/tmp/arch-notebook-native-qa-data` so the user's notebook data directory was not used.
