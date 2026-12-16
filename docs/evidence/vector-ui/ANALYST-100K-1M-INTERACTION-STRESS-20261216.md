# Analyst interaction stress — 100k entities / 1m links — 2026-12-16

**Task / owner:** Large-scale graph UI QA / Codex  
**Source commit:** `3b6e2aa8dd362348fc9ef3dc4b9c6c325dd8c58d`  
**Dataset:** deterministic synthetic fixture, 100,000 entities / 1,000,000 links; generated file is 455,593,839 bytes, SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`.  
**Build:** optimized Cargo release profile, LTO disabled, 8 codegen units, one build job, offline locked dependencies, `/tmp/arch-notebook-target`.

## Results

| Acceptance check | Result |
|---|---|
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::large_chart_pointer_pan_zoom_and_selection_remain_responsive -- --ignored --exact --nocapture --test-threads=1` | **PASS**, exit 0. Drag update 5.805 ms for one moved entity; 100k-linked-row panel settled in 148.818 ms across 29 progress frames, max frame 6.492 ms, 20 neighbors. Pan press/release 0.578/0.507 ms; zoom 4.811 ms; select press/release/settle 2.706/3.021/5.095 ms; selection resolved. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::file_menu_opens_and_renders_100k_entity_1m_link_case -- --ignored --exact --nocapture --test-threads=1` | **PASS**, exit 0. Opened the 455,593,839-byte fixture with 100k entities / 1m links; load 17.363 s, 615 loading UI frames, max loading frame 0.815 ms, first complete chart frame 3.753 ms, community analysis 14.172 s, two hierarchy levels / 50,000 base communities, topology frame 1.637 ms. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::file_menu_cancels_100k_entity_1m_link_case_load -- --ignored --exact --nocapture --test-threads=1` | **PASS**, exit 0. Cancel completed in 0 ms at worker stage 3; replacement case load succeeded with 8 entities / 8 links. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::hub_skew_and_parallel_records_preserve_structural_topology_at_scale -- --ignored --exact --nocapture --test-threads=1` | **PASS**, exit 0. 100 hubs remain explicit, each with 1,001 distinct neighbors; 900k duplicate records collapse to 100k unique pairs. All 100k entities remain represented; 99,900 pairs / 999,900 records are hierarchy-internal. Cold/warm graph frames 8.680 / 3.132 ms; peak RSS 800,744 KiB. |

## Limits and follow-up

These are optimized headless UI tests on synthetic data. They do not measure a native display compositor, GPU rendering, physical input-to-display latency, or the retained Clinton corpus. The local QA folder contains source PDFs and case manifests but no converted Clinton `.case.json` fixture, so the named-corpus graph review remains unverified. Continue with native visual inspection when a desktop session and the retained Clinton case are available.

## Handoff

- **Changed paths:** this evidence note and the README index.
- **Status:** large-scale pan/zoom/selection, file open, cancellation/replacement, and skewed-hub compression acceptance **PASS**.
- **Open:** native GPU/pointer visual review and Clinton named-corpus case processing remain unverified.
- **Next:** use the retained Clinton conversion if available; otherwise produce it through the documented PDF ingest pipeline, then repeat these UX checks on the resulting real case.
