# Graphify-Labs Follow-up: Dense Chart Drag QA — 2026-12-08

## Handoff

- **Task / owner:** Continue the Graphify-Labs optimization review with large-scale chart interaction QA; Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline:** `835146aebd15f705a5bece3d56747939cf6c68cf`.
- **Scope:** egui chart drag-start hit-testing, cached entity lookup, and pointer-driven stress on the generated 100,000-entity / 1,000,000-link case.
- **Workload:** Synthetic fictional data. The real Clinton corpus and native GPU/compositor rendering are not covered by this run.

## Finding and change

egui reports `drag_started()` after the pointer crosses the drag threshold. Hit-testing with the then-current pointer position can therefore begin from the moved position instead of the original press point. The drag-start path now uses `pointer.press_origin()` for navigator, timeline, entity, and label hit-testing, falling back to the response position when the input backend has no press origin. Entity lock lookup also uses the chart's cached UUID-to-index map rather than scanning the full entity vector.

The ignored large-chart pointer QA now exercises an actual press, threshold-crossing move, continued drag, and release. It verifies the captured entity changes coordinates, a neighboring entity does not change, and reports the drag-frame time alongside navigator pan, anchored zoom, entity selection, and million-link neighbor expansion.

## Acceptance

| Gate | Result | Evidence |
| --- | --- | --- |
| Large pointer workflow | **PASS** | `large_chart_pointer_pan_zoom_and_selection_remain_responsive` on optimized Rust; 1 passed. Focused run: 6.702 ms drag update, 17.523 ms navigator pan, 10.384 ms zoom, 8.531 ms selection press, 9.320 ms release, 9.567 ms settle. |
| Million-link expansion in the same workflow | **PASS** | 20 neighbors, 7 progress frames, 82.406 ms total, maximum progress frame 10.024 ms. |
| Full optimized release suite | **PASS** | 202 passed, 0 failed, 9 ignored, 0. The ignored cases include opt-in native/large-scale checks and real-corpus-specific checks; see test names in the raw log. |
| Formatting and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check` exited 0. |
| Production release build | **PASS** | `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline` exited 0. |
| Native GPU/compositor and real Clinton-corpus acceptance | **OPEN** | Not measured by headless synthetic testing. |

## Reproduction and artifacts

- Focused stress command: `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline large_chart_pointer_pan_zoom_and_selection_remain_responsive -- --ignored --nocapture --test-threads=1`.
- Full-suite command: `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1`.
- Raw focused output: [GRAPHIFY-LABS-POINTER-DRAG-100K-1M-20261208.log](artifacts/GRAPHIFY-LABS-POINTER-DRAG-100K-1M-20261208.log).
- Raw full-suite output: [GRAPHIFY-LABS-FULL-RELEASE-20261208.log](artifacts/GRAPHIFY-LABS-FULL-RELEASE-20261208.log).
- Release build output: [GRAPHIFY-LABS-RELEASE-BUILD-20261208.log](artifacts/GRAPHIFY-LABS-RELEASE-BUILD-20261208.log).
- SHA-256 digests: focused log `f31d58d19c2c5d252be52398e138ccd7b1fb6b42359a401bea26523c7cd28394`; full-suite log `64ce31d009bfba333b3ddac544bf28674c4adfd85b8ac0244492a985dc6864a5`; release-build log `612c7d40b42ecd06868af9c4fd482901b2e9a698bcdf5e2fb207f2c0d745c136`.
- Built executable SHA-256: `a51fe2eacb130db4ab70159771b1597c6fff52f969c8838bbf271a5e808dd3cb` at `/tmp/arch-notebook-target/release/arch-notebook`.

## Limits

Headless egui event simulation validates application-side chart interaction and CPU update cost. It does not establish native window input latency, GPU rendering, compositor presentation, visual legibility, or performance on the real Clinton corpus. Those acceptance gates remain open.
