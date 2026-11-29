# Async topology repair launcher acceptance — 2026-11-29

- **Task / owner:** Large topology UI responsiveness QA / Codex implementation session.
- **Repository / branch:** `arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Product source:** `7b4aea8449c6aaff8ba0a5c15ac77319aac3f069`.
- **Release build:** `TMPDIR=/home/sysadmin/.cache/arch-notebook-test-tmp CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo build --release --locked --offline`, exit 0.
- **Release and installed executable SHA-256:** `67f6064a53f5a9d14766da27160085e9c9485b485cde2b92f3930ba2bc0daaef`.
- **Isolated Linux user installer acceptance:** PASS; menu/Desktop entries are identical and valid, executable hashes match, icons/helper/MIME assets match, and version output is valid. Sanitized report: [LOCAL-INSTALL-26 acceptance artifact](artifacts/LOCAL-INSTALL-26-async-topology-acceptance-20261129.json).
- **Current-user installation:** PASS; `/home/sysadmin/.local/bin/arch-notebook`, application menu entry, `~/Desktop/Arch Notebook.desktop`, SVG/PNG icons, helper, and MIME definition refreshed from the release build.
- **Native launch:** PASS, limited scope. Launched installed binary with the fictional correctness fixture; X11 listed `Arch Notebook · Link Analysis` at 1440×900.
- **Native screenshot / pointer input:** BLOCKED. Spectacle aborted with exit 134, ImageMagick could not open the X server, and `xdotool` could not establish an input connection. No visual topology-pane or native pointer claim is made.

The product repair moves topology analysis to a worker thread, reports pending work, keeps the chart repaint path active, and rejects stale results if chart inputs or analyst selection change. Headless and full-suite results are recorded in [topology summary scale QA](../vector-ui/PROXIMITY-HOP-SUMMARY-SCALE-01-20261129.md).
