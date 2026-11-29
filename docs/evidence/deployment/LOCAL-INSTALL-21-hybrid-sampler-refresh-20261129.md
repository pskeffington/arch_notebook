# Hybrid sampler reopen launcher — 2026-11-29

- **Task / owner:** Refresh the installed reopen launcher after dense route sampling repair / Codex implementation session.
- **Candidate branch / source commit:** `codex/ui-00-chart-nested-conditions` / `ce4d469cf6b34c7d44d410526706332db3bad8ba`.
- **Build:** `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target cargo build --release --locked --offline`, exit 0 (hybrid application build).
- **Installed executable:** `/home/sysadmin/.local/bin/arch-notebook`, SHA-256 `4df439b1ddcdd68ab4c392626f7ce6acdc0839e70cfe87d9d825dee928376f61`; matches `/home/sysadmin/.cache/arch-notebook-target/release/arch-notebook`.
- **Isolated installer acceptance:** `python3 scripts/test-linux-user-install-acceptance.py --binary /home/sysadmin/.local/bin/arch-notebook --report /tmp/LOCAL-INSTALL-21-hybrid-sampler-acceptance.json`, exit 0. Report SHA-256: `e90b563807afc280047d5f536f90d64b89845a0a98708b7b06394375da4f19a0`.

`desktop-file-validate` passed for `/home/sysadmin/.local/share/applications/arch-notebook.desktop` and `/home/sysadmin/Desktop/Arch Notebook.desktop`; the entries compare byte-for-byte. The isolated acceptance confirms the installed executable, menu/Desktop shortcuts, SVG/PNG icons, SQL helper, and MIME definition match the package.

Installed SVG SHA-256: `2807b09bd0b4cd13ebeeb58620ba8ca60330dae8bff313c0f32b1b5117fd77e8`. Installed PNG SHA-256: `c5de11f0910852848de318e335e59e198b289c9a4260457679401060995eca88`.

The existing notebook window was left running. Reopening from the desktop or application menu uses the installed binary. Native screenshot and input review remain not measured in this execution context.
