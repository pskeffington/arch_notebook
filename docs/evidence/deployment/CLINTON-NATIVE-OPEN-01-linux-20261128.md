# CLINTON-NATIVE-OPEN-01 — installed app opened the local case

- **Task / owner:** Verify the current installed Arch Notebook can open the primary Clinton case in a native X11 window; implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Binary:** `/home/sysadmin/.local/bin/arch-notebook`, SHA-256 `819dd79ea6cc1da1ed5b26066273e6d2a4ff77a007474e09a8b2510710f8add2`.
- **Case:** Local TRANSCRIBE candidate, SHA-256 `6143c16d3f66964991f80184d6e2a4d165553bf9443ac3cb6bfbeea930fa255b`.
- **Isolated user data:** `XDG_DATA_HOME=/tmp/arch-notebook-clinton-native-20261128`.

## Result

| Gate | Result | Evidence |
| --- | --- | --- |
| Installed app startup with the case argument | PASS | Command remained running; `xwininfo` observed a new 1440×900 `Arch Notebook · Link Analysis` window in addition to the pre-existing notebook window. |
| Case mutation | PASS, scoped | The app was opened without user input or save action. Case SHA-256 remained `6143c16d…`; no content was committed. |
| Chart rendering and navigation | NOT VERIFIED | Window existence is not a visual chart inspection or interaction test. No screenshot was retained because this case contains real email data. |
| SQL, Qwen, and IBM acceptance | NOT PART OF THIS CHECK | Refer to [current corpus QA](../sql-automation/CLINTON-CORPUS-QA-08-current-installed-20261128.md) and [GPU runtime probe](CLINTON-QWEN-GPU-RUNTIME-PROBE-01-linux-20261128.md). |

## Reproduction

```sh
env -u WAYLAND_DISPLAY DISPLAY=:0 \
  XDG_DATA_HOME=/tmp/arch-notebook-clinton-native-20261128 \
  /home/sysadmin/.local/bin/arch-notebook \
  /home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json
DISPLAY=:0 xwininfo -root -tree
```

The process was stopped after confirming the native window was live. No case save was performed. This proves native launch/window creation only; it does not establish correct chart layout, interactive behavior, or IBM visual parity.
