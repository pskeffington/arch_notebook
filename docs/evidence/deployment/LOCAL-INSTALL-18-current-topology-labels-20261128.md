# LOCAL-INSTALL-18 — current topology-label candidate on the Linux desktop

## Handoff

- Task / owner: install current source and verify launcher/icon synchronization for native topology review / implementation session.
- Repository / branch: `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- Product source: `b25f5ae9b4f91c173d21ed8b55db6fa4b73d853b`.
- Installed binary: `/home/sysadmin/.local/bin/arch-notebook`, SHA-256 `c456563a0a950d122b1ef80ffc2301562122f58e86bdc27c6f4bef585aa4eef6`.
- Fixture path for UI review: `fixtures/chart/correctness.case.json` (fictional chart data).

## Acceptance

| Gate | Result | Evidence |
| --- | --- | --- |
| Optimized candidate installed | PASS | Built release executable SHA matches installed binary SHA. `/home/sysadmin/.local/bin/arch-notebook --version --json` reports version `0.1.0`. |
| Launcher, shortcut, artwork, helper, and MIME handler synchronized | PASS | `python3 scripts/test-linux-user-install-acceptance.py --binary /home/sysadmin/.local/bin/arch-notebook --report /tmp/arch-notebook-linux-user-install-b25f5ae.json`; result `PASS`. Installed Desktop and application-menu entries target the installed binary. Installed SVG and PNG SHA-256 values match `assets/icons/arch-notebook.svg` and `.png`. |
| Live desktop display | BLOCKED | X11 probe `env -u WAYLAND_DISPLAY DISPLAY=:0 xwininfo -root -tree` exited 1: `unable to open display ":0"`. A Wayland launch with the installed binary and isolated fixture/data directory exited 1 with `WinitEventLoop ... WaylandError(Connection(NoCompositor))`. `wayland-info` lists compositor globals, but the app cannot create its Winit event loop in this execution context. |
| Native topology readability / IBM visual parity | NOT TESTED | The named-contact headless UI regression passes, but no native screenshot or pointer review was possible. IBM's application was unavailable. |

The user installation updates only the current application executable and synchronized launcher assets. Case files and source databases remain in their separate data locations.
