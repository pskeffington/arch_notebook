# Deep topology QA reopen launcher — 2026-11-29

- **Task / owner:** Refresh installed reopen launcher with the 10k-hop summary stress coverage / Codex implementation session.
- **Branch / product source:** `codex/ui-00-chart-nested-conditions`, source commit `e1871f6`.
- **Release build:** `TMPDIR=/home/sysadmin/.cache/arch-notebook-test-tmp CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-target cargo build --release --locked --offline`, exit 0.
- **Release and installed executable SHA-256:** `7f045083881fab493eba1aacb6b96318372dff20cfdfb4d688b51c5fee640a49`.
- **Isolated installer acceptance:** PASS. Acceptance report SHA-256 `d6ee4ed2e732fe826e31d608bd9c8665b18301f82968101c27a8ae1e8a50dd37`; sanitized checks: [LOCAL-INSTALL-25 artifact](artifacts/LOCAL-INSTALL-25-deep-topology-acceptance-20261129.json).
- **Current-user install:** `bash scripts/install-linux-user.sh /tmp/arch-notebook-linux-x86_64`, exit 0.
- **Launcher validation:** `desktop-file-validate` passed for both application-menu and Desktop entries; `cmp` confirmed identical entries. Installed executable SHA-256 matches the release build.
- **Icon validation:** Installed SVG and PNG assets match the package; both launchers reference `Icon=arch-notebook`.

The previously running test process was stopped and the current installed binary was opened with the fictional `VECTOR UI CORRECTNESS FIXTURE`. A fresh desktop capture showed its startup chart and Analysis pane. Pointer-driven topology review remains open because `xwininfo` could not access X display `:0` and `xdotool` could not create an input connection. GPU/compositor latency was not measured. The full-screen capture was not committed because it includes unrelated applications. See [topology summary scale QA](../vector-ui/PROXIMITY-HOP-SUMMARY-SCALE-01-20261129.md).
