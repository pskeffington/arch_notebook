# Path-search pane reopen launcher — 2026-11-29

- **Task / owner:** Refresh installed reopen launcher with final narrow-pane path controls / Codex implementation session.
- **Branch / source:** `codex/ui-00-chart-nested-conditions`, commit `2f808d73f00ff4ccd6b47519733b9c6c532957ce`.
- **Build:** `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target cargo build --release --locked --offline`, exit 0.
- **Release and installed executable SHA-256:** `dec26a73adc3ac56f40f14867f1bf30345db22723f8313c866f076a936e602c2`.
- **Isolated installer acceptance:** PASS; `/tmp/LOCAL-INSTALL-23-path-search-acceptance.json`, SHA-256 `f29fbbab6cfc368f7a97a8bfa93d820a16ec8b25cfced53be8a0dfc25fb4e62e`.
- **Current-user install:** `bash scripts/install-linux-user.sh /tmp/arch-notebook-linux-x86_64`, exit 0.

The menu entry and `/home/sysadmin/Desktop/Arch Notebook.desktop` passed `desktop-file-validate` and compare byte-for-byte. The installed executable matches the release build. The installed SVG and PNG icons match the repository assets (SHA-256 `2807b09bd0b4cd13ebeeb58620ba8ca60330dae8bff313c0f32b1b5117fd77e8` and `c5de11f0910852848de318e335e59e198b289c9a4260457679401060995eca88`).

The open notebook process was left running. Reopening from the desktop or menu now uses this executable and synchronized icon assets. Native visual and pointer review remain not measured because the display capture/input path is unavailable; see [the narrow-pane QA report](../vector-ui/ANALYSIS-PANE-PATH-PACKAGE-01-20261129.md).
