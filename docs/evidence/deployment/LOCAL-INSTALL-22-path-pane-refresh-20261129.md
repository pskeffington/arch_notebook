# Narrow analysis pane UI refresh — 2026-11-29

- **Task / owner:** Install verified saved-path control layout for the reopen launcher / Codex implementation session.
- **Branch / source commit:** `codex/ui-00-chart-nested-conditions` / `6d26b116f3dd6841512fd0e765bc2cc73f37df84`.
- **Build command:** `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target cargo build --release --locked --offline`, exit 0.
- **Release and installed executable SHA-256:** `60db1a53975476d53c27669374af870f2e8d381d45b3a29ef13fddfe235d593d`.
- **Isolated installer acceptance:** PASS; report `/tmp/LOCAL-INSTALL-22-path-pane-acceptance.json`, SHA-256 `1155de22a47fa26b557b40bf61a058b594e871c931f51f3b4da5e487ba186a77`.
- **Current-user install:** `bash scripts/install-linux-user.sh /tmp/arch-notebook-linux-x86_64`, exit 0.

The menu entry and `/home/sysadmin/Desktop/Arch Notebook.desktop` passed `desktop-file-validate` and compare byte-for-byte. The installed executable matches the release build. The installed SVG icon matches repository SHA-256 `2807b09bd0b4cd13ebeeb58620ba8ca60330dae8bff313c0f32b1b5117fd77e8`; the installed PNG icon matches `c5de11f0910852848de318e335e59e198b289c9a4260457679401060995eca88`.

The open notebook process was not terminated. Reopening from the menu or desktop shortcut uses the new executable and synchronized icon assets. Native capture and pointer review were not available in this session; see [the UI acceptance report](../vector-ui/ANALYSIS-PANE-PATH-PACKAGE-01-20261129.md).
