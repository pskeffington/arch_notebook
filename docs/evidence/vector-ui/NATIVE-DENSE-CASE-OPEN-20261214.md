# Native dense case open check

- **Task / owner:** Large-scale graph Q/A and UI/UX acceptance / Codex orchestrator
- **Branch / source:** `codex/ui-00-chart-nested-conditions`, source `e7c98311e934f6730e0a7ade579d2d530806800e`
- **Case:** `/home/sysadmin/.cache/arch-notebook-dense-10k.case.json` — synthetic `VECTOR UI DENSE 10000`, 10,000 entities and 100,000 relationships
- **Scope:** Native case open and current chart screenshot. This is not the Clinton corpus and not topology quotient acceptance.

## Result

| Check | Result |
|---|---|
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline` | **PASS**, exit 0; optimized native binary built from this worktree; four pre-existing dead-code warnings. |
| `XDG_CONFIG_HOME=/tmp/arch-notebook-native-config XDG_DATA_HOME=/tmp/arch-notebook-native-data XDG_CACHE_HOME=/tmp/arch-notebook-native-cache /tmp/arch-notebook-target/release/arch-notebook --open-case /home/sysadmin/.cache/arch-notebook-dense-10k.case.json` | **FAIL**, exit 1; Winit returned `WaylandError(Connection(NoCompositor))`. |
| `env -u WAYLAND_DISPLAY XDG_CONFIG_HOME=/tmp/arch-notebook-native-config XDG_DATA_HOME=/tmp/arch-notebook-native-data XDG_CACHE_HOME=/tmp/arch-notebook-native-cache /tmp/arch-notebook-target/release/arch-notebook --open-case /home/sysadmin/.cache/arch-notebook-dense-10k.case.json` | **PASS**, remained open in session 80743 with the synthetic case loaded and rendered; visible case header reports 10,000 entities / 100,000 relationships. |
| `spectacle --activewindow --background --nonotify --output /tmp/arch-notebook-active-window.png` | **PASS**, active-window screenshot captured at 1468×952. See [native dense case screenshot](artifacts/NATIVE-DENSE-CASE-OPEN-20261214.png); SHA-256 `8a7d0b8ccd75dec2fa3057a91a95dbc045e82fee086d6e3ec803aa869dfe8260`. |
| Native topology quotient interaction and screenshot | **BLOCKED**, pointer/key injection is unavailable: `xdotool` cannot create an X connection, X11 `xwininfo` cannot open `:0`, user D-Bus is denied, and `/dev/uinput` and `/dev/dri` are absent. The screenshot is the initial entity overview; the Detect communities action was not activated. |
| GPU rendering acceptance | **BLOCKED**, no DRM device is exposed to this execution environment. `wayland-info` can enumerate the host compositor, but the app's Wayland launch cannot connect. |

Observed input diagnostics: `xdotool getwindowfocus getwindowname` and `xwininfo -root -tree` both failed to connect. `busctl --user list` and `qdbus6 org.kde.KWin /KWin org.kde.KWin.activeWindow` returned `AccessDenied`; `/dev/uinput` was absent. `ls -la /dev/dri` returned no such file or directory.

## Visual observations

The loaded spatial overview is responsive enough to show the 10k case and its sampled marks. Relationship labels appear small at the full-canvas view; the dense auto-label collision behavior is difficult to judge at this screenshot scale. This view does not exercise the graph-theoretic community quotient, proxy anchors, bridge/cut coloring, or weak-cut page ordering.

## Next action

Run the native quotient interaction on a host session that exposes working window input and the target display device. Activate community detection, inspect proxy anchor names, bridge and weak-tie colors, page through compressed ties, and capture the resulting screen. Keep that acceptance distinct from the passing CPU/headless stress evidence.
