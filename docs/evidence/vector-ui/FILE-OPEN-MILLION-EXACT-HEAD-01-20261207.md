# Exact-head File → Open 100k/1m verification — 2026-12-07

- **Source base:** `1c1509efd589b645ff1bbf31864e9698a8b9b503` on `codex/ui-00-chart-nested-conditions`; this follow-up strengthens the ignored test to render and measure every loading frame.
- **Command:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline file_menu_opens_and_renders_100k_entity_1m_link_case -- --ignored --nocapture` — exit 0, 1 passed, 0 failed.
- **Flow:** Headless input clicked File → Open case…, selected the generated JSON file, confirmed Open, observed the loading overlay, then waited for the first dense overview.
- **Fixture:** Fictional, 100,000 entities, 1,000,000 relationships, 455,593,839 bytes; SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`. Test cleanup guard removes it.
- **Viewport:** 1000×650.
- **Measurements:** load worker 2,164 ms; initial loading frame 0 ms (millisecond timer; below 1 ms); 413 loading UI updates; maximum loading update 0.581249 ms; first canvas update 11.144453 ms; dense geometry wait 22 ms; first complete dense overview 11.559791 ms. The opt-in test enforces a 16.7 ms maximum for every measured loading update and the first complete overview CPU update.
- **Boundary:** Headless layout/input and CPU update timing; no native window, compositor presentation, or GPU claim.
- **Raw output:** [file-open stress log](artifacts/file-open-million-exact-head-20261207.log), SHA-256 `b1b056b2887fe6498d01c8cc91f8fb6f61c6036e13ee3d27466bba2661ca32c7`.

## Current-head rerun — 2026-12-07

- **Source:** `4a205df7fc9e156a85149335e5d43afb6a9411fa` (`codex/ui-00-chart-nested-conditions`; matched its `origin/` tracking ref before the run).
- **Menu discoverability regression:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline file_menu_is_visible_and_open_case_preserves_unsaved_changes -- --nocapture` — exit 0, 1 passed.
- **100k / 1m open regression:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline file_menu_opens_and_renders_100k_entity_1m_link_case -- --ignored --nocapture` — exit 0, 1 passed, 0 failed.
- **Measurements:** viewport 1000×650; 455,593,839-byte fixture, SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`; load worker 3,150 ms; initial loading frame 1 ms; 585 loading UI frames; maximum loading UI update 1.998555 ms; first canvas update 11.700301 ms; dense geometry wait 23 ms; first complete overview frame 12.507016 ms. The test passed its per-frame and first-overview 16.7 ms CPU-update thresholds.
- **Boundary:** Headless menu input, layout, loading, and CPU update timings only. Native display/compositor/GPU remain unmeasured.
- **Evidence status:** This rerun was captured directly from command output in the session; no separate raw log file was produced.

## Current-head rerun — 2026-12-08

- **Source:** `dc2fe0e9c6ae208bf4a2f4c58f950b5daf6d87bf` (`codex/ui-00-chart-nested-conditions`; clean and synced to `origin/` before this run).
- **Command:** `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline file_menu_opens_and_renders_100k_entity_1m_link_case -- --ignored --nocapture --test-threads=1` — exit 0, 1 passed, 0 failed.
- **Flow:** Headless egui input clicked File → Open case…, selected and opened the generated JSON fixture, confirmed the loading UI remained responsive, and waited for first complete dense geometry.
- **Fixture:** Fictional, 100,000 entities, 1,000,000 relationships, 455,593,839 bytes; SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`. The test cleanup guard removes its generated fixture.
- **Viewport and timings:** 1000×650; load worker 2,094 ms; loading UI updates 399; maximum measured loading update 0.603 ms; first canvas update 7.713 ms; dense geometry wait 28 ms; first complete frame 9.392 ms. This is below the test's 16.7 ms budget for the canvas and complete frame.
- **Raw output:** [FILE-MENU-OPEN-100K-1M-QA-20261208.log](artifacts/FILE-MENU-OPEN-100K-1M-QA-20261208.log), SHA-256 `32b46b83853a413a777027351c535fa12fe356427a8a9536c4426d9ad78d6aca`.
- **Native launch attempt:** `/tmp/arch-notebook-target/release/arch-notebook /tmp/arch-notebook-native-100k-1m.case.json` exited 1 with `WaylandError(Connection(NoCompositor))`; native window/input/GPU/compositor acceptance remains **BLOCKED** in this execution session. The host's `wayland-info` does enumerate `wl_compositor`, pointer/keyboard seat, and the HDMI-A-1 output, so this is an app-launch path failure rather than proof that the host has no compositor. Exact output and fixture digest: [NATIVE-100K-1M-LAUNCH-FAIL-20261208.log](artifacts/NATIVE-100K-1M-LAUNCH-FAIL-20261208.log). A repository GUI preflight against the source root requires the packaged QA bundle (`manifest.json`) and did not test the display path.
- **Open-menu discoverability:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline file_menu_is_visible_and_open_case_preserves_unsaved_changes -- --nocapture --test-threads=1` — exit 0, 1 passed. It confirms File → Open remains reachable and unsaved work is preserved pending confirmation. Raw output: [FILE-MENU-DISCOVERABILITY-20261208.log](artifacts/FILE-MENU-DISCOVERABILITY-20261208.log), SHA-256 `803f05cc4a1adb7f5f30fc27cff9088b79f218b1bef1d3cd0ce638665a80f5fe`.
- **Buffered cancellable load follow-up:** a separate generated 100k/1m cancel test observes worker cancellation in under 1 ms (logged as 0 by the integer-millisecond timer) while preserving the active case. The successful-open rerun with cancellable buffered file reads measured 2,338 ms load and 10.157 ms first complete frame; the full suite passes (202 passed, 0 failed, 10 ignored). See the [case-load cancellation QA record](CASE-LOAD-CANCEL-100K-1M-QA-20261208.md).
- **Boundary:** The passed File-menu workflow is headless egui interaction and CPU timing; do not treat it as native visual acceptance.

