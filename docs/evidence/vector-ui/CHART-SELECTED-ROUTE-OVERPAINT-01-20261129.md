# Selected chart route overpaint regression — 2026-11-29

## Handoff

- **Task / owner:** Large-scale chart UI QA and repair / Codex implementation session.
- **Repository / branch:** `arch_notebook`, `codex/ui-00-chart-nested-conditions`.
- **Candidate source commit:** `be6c3de49971231e088d79825673897fd76fa840`.
- **Baseline commit:** `7a7caa4a3edfafad93f43e3d2431f8e9306a2a65`.
- **Scope:** Selected relationship readability when its route crosses later-painted chart routes.

## Reproduction and repair

Chart routes were painted in relationship order, with the selected route colored cyan in its ordinary pass. A later crossing route could then paint over it. The repaired chart paints a 16-segment cyan highlight for the selected route after all ordinary routes and arrows, then paints relationship labels and entity cards. Directed selected routes also repaint their arrowhead in the highlight color. The route remains below labels and entity cards.

The headless production-frame regression lays two diagonal relationships across one another and checks painter order. It requires all 16 selected overlay segments to appear after the later crossing route and before entity cards.

## Acceptance

| Check | Result | Evidence |
| --- | --- | --- |
| Pre-fix regression on detached baseline | **FAIL reproduced** | A temporary test-only copy at baseline `7a7caa4` failed with `selected route receives a complete 16-segment highlight overlay`: actual 0, expected 16; exit 101. Temporary worktree removed. |
| Selected route crossing regression after repair | **PASS** | `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target cargo test --locked --offline selected_chart_route_is_repainted_above_crossings_below_entities -- --nocapture`, exit 0. Confirms 16 overlay segments, above crossing route, below entity cards. |
| Full Rust test suite | **PASS** | `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target cargo test --locked --offline`, exit 0: 124 passed, 0 failed, 3 ignored. |
| Locked offline application check | **PASS** | `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target cargo check --locked --offline`, exit 0. |
| Optimized application build | **PASS** | `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target cargo build --release --locked --offline`, exit 0; binary SHA-256 `938960dbbb60c8e182a27ade014b3266fcd385497ba4df9417eadf04fdfeb228`. |
| Reopen launcher installation | **PASS** | Installed binary matches optimized build. Isolated user-install acceptance and both desktop-file validators pass; menu and Desktop shortcut are identical and icons match repository assets. |
| Native screenshot/input review | **NOT MEASURED** | The session could not capture or drive the already-open desktop window. This source-level and headless test does not establish visual contrast or physical input-to-display behavior. |

## Result

The crossing-route overpaint failure is reproduced at the baseline and fixed in the candidate. The optimized binary with the fix is installed behind the existing desktop and menu shortcuts for the next reopen. Native visual/input review remains open; the runtime report from this execution context does not claim the chart was visually inspected.
