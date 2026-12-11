# Native chart application launch check

- **Task / owner:** Large-scale UI/UX QA / Codex
- **Source revision:** `d36af70ada4380e5414ced852359726d2653a446`
- **Branch:** `codex/ui-00-chart-nested-conditions`
- **Check date:** 2026-12-11
- **Build:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline` — PASS, exit 0. The release executable reports version 0.1.0.

## Native presentation result

| Gate | Result | Evidence |
| --- | --- | --- |
| Wayland server discovery | BLOCKED | `wayland-info` exits 255 with `failed to create display: Operation not permitted`. |
| Arch Notebook native window startup | BLOCKED | Release executable exits 1 with `WinitEventLoop(Os(OsError { ..., error: WaylandError(Connection(NoCompositor)) }))`; [raw launch output](artifacts/NATIVE-LAUNCH-WAYLAND-BLOCK-20261211.log). |
| X11 fallback | BLOCKED | `xwininfo -root -tree` exits 1 and cannot open either `:0` or `:1`. |
| Screenshot/rendered-window inspection | NOT RUN | No application window was created. A screenshot of the desktop cannot verify application rendering. |

The UI was launched with `XDG_DATA_HOME=/tmp/arch-notebook-native-qa-data` to isolate the attempt from the user's normal data. No files were written there and no app window opened. The first desktop attempt accidentally invoked Cargo's test harness artifact; it ran tests and was closed. The normal release executable was subsequently built and tested here.

The current sandbox cannot create a Wayland display connection, and winit reports `NoCompositor`; the X11 fallback also cannot connect. Native rendering and input acceptance are therefore unavailable here. Headless production UI tests passed independently; they do not substitute for this gate.

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline
WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000 \
  XDG_DATA_HOME=/tmp/arch-notebook-native-qa-data \
  /tmp/arch-notebook-target/release/arch-notebook
wayland-info
DISPLAY=:0 xwininfo -root -tree
DISPLAY=:1 xwininfo -root -tree
```

## Raw log SHA-256

- `NATIVE-LAUNCH-WAYLAND-BLOCK-20261211.log`: `2dcd4f7f609ac15c248869ccf10b68888d9592b4b220100bc9cd1e8511d0bcc6`
