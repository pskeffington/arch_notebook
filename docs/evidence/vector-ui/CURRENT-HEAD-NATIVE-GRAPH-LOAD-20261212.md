# Current-head native 100k graph load — 2026-12-12

- **Task / owner:** Large-scale graph UI acceptance; implementation session.
- **Source:** `3a146b15b702dba9fe90d80af5e294bbe54347a2`, branch `codex/ui-00-chart-nested-conditions`.
- **Release build:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline` — **PASS**, exit 0; 2m29s. Build emitted the three previously recorded dead-code warnings.
- **Native launch:** `env -u WAYLAND_DISPLAY DISPLAY=:0 /tmp/arch-notebook-target/release/arch-notebook --open-case /tmp/arch-notebook-menu-100k-1m-105types.case.json` — **PASS**. X11 window title: `Arch Notebook · Link Analysis`.
- **Visual result:** File Open displays the generated 100,000-entity / 1,000,000-relationship case. The chart reports those totals and renders its pre-analysis overview as 25,200 source nodes condensed to 20 spatial marks. The captured app window is cropped to exclude other desktop windows: [native 100k load screenshot](artifacts/CURRENT-HEAD-100K-NATIVE-OPEN-20261212.png), 1450×940 PNG, 241,500 bytes, SHA-256 `3017f4504c2e4df555f59a8c7cd944536ca188d4b72499dc4ee53f1588a0af72`.
- **Topology interaction:** **BLOCKED / NOT VERIFIED**. This session could not inject X11 pointer input (`xdotool` failed to create an XDO instance), so the visible Detect communities action was not activated. The screenshot validates native file load and pre-analysis rendering only; it does not establish native quotient rendering or graph navigation.
- **GPU/compositor timing:** **NOT MEASURED**. The screenshot is visual evidence only; no GPU timing or utilization measurement was made.
- **Outcome:** native 100k/1m case load **PASS**; native graph compression interaction and GPU timing remain open. The generated input is synthetic, not the Clinton mailbox corpus.
