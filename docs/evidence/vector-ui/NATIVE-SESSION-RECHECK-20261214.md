# Native session recheck

- **Task / owner:** Large-scale graph Q/A and native UI acceptance / Codex verification session
- **Product source:** `a975c6259a751be757e6e037af9d2d3b9be8182b`; subsequent commits through `047459a86c11fa782eb92212bbf00aca6cf477a5` changed documentation only
- **Case:** `/home/sysadmin/.cache/arch-notebook-dense-10k.case.json`, synthetic 10,000-entity / 100,000-relationship case
- **Scope:** Recheck host compositor, current release app launch, screenshot capture, and input availability. No interaction with a user-owned window was attempted.

## Observations

| Check | Result |
|---|---|
| `wayland-info` | **PASS**, compositor and output enumeration worked; output `HDMI-A-1` is 2560×1440 at 143.967 Hz. This establishes discovery only. |
| Explicit current release launch with `WAYLAND_DISPLAY=/run/user/1000/wayland-1` and `XDG_RUNTIME_DIR=/run/user/1000` | **FAIL**, exit 1; Winit returned `WaylandError(Connection(NoCompositor))`. |
| Current release launch with `env -u WAYLAND_DISPLAY ... arch-notebook --open-case ...dense-10k.case.json` | **PARTIAL**, process remained open in X11 session; X11 root tree listed a new 1440×900 `Arch Notebook · Link Analysis` window. It was stopped after the display check. No fresh frame capture verified which chart was visible. |
| `/bin/bash -lc 'DISPLAY=:0 xwininfo -root -tree'` | **PASS** on repeated probes; it intermittently listed the Arch Notebook window. |
| `DISPLAY=:0 xdotool getwindowfocus getwindowname` | **FAIL**, `Failed creating new xdo instance`; no keyboard or pointer input was injected. |
| `spectacle --activewindow --background --nonotify --output /tmp/arch-notebook-native-current.png` and fullscreen variant | **FAIL**, process aborted (exit 134). |
| `DISPLAY=:0 import -window 0x1a00003 /tmp/arch-notebook-native-window.png` | **FAIL**, ImageMagick could not open X server `:0` (exit 1). |
| `/dev/dri` | **Unavailable** in this execution environment; no DRM device is exposed. |

The app window is identifiable, but this session cannot reliably capture or inject input. The committed screenshot at [NATIVE-DENSE-CASE-OPEN-20261214.png](artifacts/NATIVE-DENSE-CASE-OPEN-20261214.png) remains the earlier initial entity overview, not a topology quotient view. Native community detection, quotient graph readability, and GPU/compositor frame timing remain unverified. Headless optimized stress results are documented separately.
