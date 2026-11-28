# LOCAL-INSTALL-16 — native X11 render of the installed Rust app

## Handoff

- **Task / owner:** Inspect the installed Arch Notebook UI on the native Linux desktop using the fictional chart fixture; implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source commit:** `971661cdf56c553419032018ea3b0e89ef8545c8`.
- **Product source:** `src/main.rs` Git blob `b5da736d6614997b9a1bcef3af4551ada481c6ad`.
- **Installed binary:** `/home/sysadmin/.local/bin/arch-notebook`, SHA-256 `ed438b2513d586f5bb994205da360717dff52ee399e988e3366409eafdbe564f`.
- **Fixture:** `fixtures/chart/correctness.case.json`, SHA-256 `3170844fdc9db636dcb8dc9505075e486ec060790692bf6dc76cc9b32afe7f5f`; deterministic fictional content only.
- **Data boundary:** launched with `XDG_DATA_HOME=/tmp/arch-notebook-ui-native-20261128`; no retained user case or source database was opened or changed.

## Acceptance

| Gate | Result | Evidence |
| --- | --- | --- |
| Installed app starts on native Linux/X11 | PASS | `env -u WAYLAND_DISPLAY DISPLAY=:0 XDG_DATA_HOME=/tmp/arch-notebook-ui-native-20261128 /home/sysadmin/.local/bin/arch-notebook /tmp/arch-notebook-remote-candidate/fixtures/chart/correctness.case.json` opened `Arch Notebook · Link Analysis` at 1440×900, located at 560×298 on a 2560×1440 desktop. |
| Native chart/navigator/analysis render | PASS, render only | App-only screenshot: [PNG](artifacts/LOCAL-INSTALL-16-native-window-20261128.png), 1440×900, SHA-256 `f812c005aadb1a0f38ac716345fb3c9e1016422927d8248bf48d5a8a07da720f`. It shows the chart, navigator, case/filter panel, and analysis pane. The screenshot was cropped from a local desktop capture; unrelated desktop windows are excluded. |
| Saved viewport fidelity | PASS, fixture observation | The fixture stores `active_chart_zoom: 2.0`; the app opens at that saved zoom. Some fixture entities are outside the viewport, as expected for this zoom. No Fit all action was observed. |
| Keyboard/pointer interaction | NOT TESTED | An X11 `Ctrl+0` injection attempt produced a pixel-identical before/after app capture (absolute differing-pixel count 0); this does not verify the shortcut or a successful input event. Native interaction remains open. |
| IBM Analyst's Notebook visual parity | NOT TESTED | IBM's application was not available in this environment. |

## Commands and artifacts

- `env -u WAYLAND_DISPLAY DISPLAY=:0 xwininfo -root -tree` exited 0 and identified the app window.
- `env -u WAYLAND_DISPLAY DISPLAY=:0 spectacle --background --nonotify --output /tmp/arch-notebook-ui-native-20261128.png` exited 0; the full desktop capture remains local because it contains unrelated applications.
- `magick /tmp/arch-notebook-ui-native-20261128.png -crop 1440x900+560+298 +repage /tmp/arch-notebook-ui-window-20261128.png` exited 0; the cropped app-only image is the checked-in PNG linked above.
- X11 input attempt: `env -u WAYLAND_DISPLAY DISPLAY=:0 xdotool windowactivate --sync 16777219 key --clearmodifiers ctrl+0` exited 0, but before/after app-window images were pixel-identical. Treat this as an unsuccessful interaction acceptance attempt.

This evidence confirms native rendering only. It does not establish pointer/keyboard usability, SQL workflow acceptance, GPU inference, or IBM visual compatibility.
