# Deep topology summary reopen launcher — 2026-11-29

- **Task / owner:** Refresh installed reopen launcher with the deep-hop summary fix / Codex implementation session.
- **Branch / product source:** `codex/ui-00-chart-nested-conditions`, source commit `6f6254d`.
- **Release build:** `TMPDIR=/home/sysadmin/.cache/arch-notebook-test-tmp CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target cargo build --release --locked --offline`, exit 0.
- **Release and installed executable SHA-256:** `f7579cca2bf2e5fdb3a338c5090fb555c70e7e2b13c606cc7c43457ea3d8283a`.
- **Isolated installer acceptance:** PASS. The acceptance report SHA-256 is `b4ee7a4c230698f70f5e446b2af549a1d76087240eedf2ad41cbfd977da889d7`; sanitized results: [LOCAL-INSTALL-24 artifact](artifacts/LOCAL-INSTALL-24-hop-summary-acceptance-20261129.json).
- **Current-user install:** `bash scripts/install-linux-user.sh /tmp/arch-notebook-linux-x86_64`, exit 0.
- **Launcher validation:** `desktop-file-validate` passed for the application menu and Desktop shortcut; `cmp` confirmed byte-identical entries. Installed executable hash matches the staged release binary.
- **Icon validation:** Isolated installer acceptance confirms repository SVG and PNG artwork match the installed package. Both entries use `Icon=arch-notebook`.

The previously running process was not terminated. Reopening from the menu or Desktop shortcut uses the new executable; the running window continues on the binary it loaded at startup. After installation, the new executable was launched on the fictional `VECTOR UI CORRECTNESS FIXTURE` and a fresh desktop capture showed its startup chart and Analysis pane. Pointer-driven topology review remains open because `xwininfo` could not access X display `:0` and `xdotool` could not create an input connection; GPU/compositor latency was not measured. The full-screen capture was not committed because it included unrelated open applications. See [topology summary scale QA](../vector-ui/PROXIMITY-HOP-SUMMARY-SCALE-01-20261129.md).
