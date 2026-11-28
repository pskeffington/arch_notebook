# LOCAL-INSTALL-17 — native SQL Automation navigation and render

## Handoff

- **Task / owner:** Verify the installed Rust app's keyboard route to SQL Automation on a fictional case; implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Observation commit:** `44367c953e29253301654ec45c1b7aa5cf3181d0`.
- **Product source:** `src/main.rs` Git blob `b5da736d6614997b9a1bcef3af4551ada481c6ad`.
- **Installed binary:** `/home/sysadmin/.local/bin/arch-notebook`, SHA-256 `ed438b2513d586f5bb994205da360717dff52ee399e988e3366409eafdbe564f`.
- **Fixture:** `fixtures/chart/correctness.case.json`, SHA-256 `3170844fdc9db636dcb8dc9505075e486ec060790692bf6dc76cc9b32afe7f5f`.
- **Data boundary:** launched with `XDG_DATA_HOME=/tmp/arch-notebook-ui-native-20261128`; the case contains fictional data and was not saved or modified during this check.

## Acceptance

| Gate | Result | Evidence |
| --- | --- | --- |
| Native keyboard navigation to SQL Automation | PASS | With the app window explicitly focused, `Ctrl+5` selected the Automation destination; the resulting window header reads **SQL Automation** and the Automation tab is highlighted. |
| Automation screen render at 1440×900 | PASS, render only | [App-only screenshot](artifacts/LOCAL-INSTALL-17-native-sql-automation-20261128.png), SHA-256 `99a268ff7f8f51eb858890ec73890744cbea9b400cc1544b8184781bcf5ec416`. The query editor, mapping help, job validation controls, batch area, schedule controls, and chart-export setting are visible. |
| SQL execution and schedule dispatch | NOT RUN | The fictional case has zero enabled jobs. No query was validated or executed, and no schedule was installed or checked. This is not live SQL acceptance. |
| IBM Analyst's Notebook visual parity | NOT TESTED | IBM's application was not available. |

## Reproduction

```sh
env -u WAYLAND_DISPLAY DISPLAY=:0 XDG_DATA_HOME=/tmp/arch-notebook-ui-native-20261128 \
  /home/sysadmin/.local/bin/arch-notebook \
  /tmp/arch-notebook-remote-candidate/fixtures/chart/correctness.case.json
env -u WAYLAND_DISPLAY DISPLAY=:0 xdotool windowactivate --sync 16777219 \
  windowfocus --sync 16777219 key --clearmodifiers ctrl+5
```

The captured screenshot excludes unrelated desktop windows. Input navigation is accepted for this shortcut only; SQL job creation, query execution, schedule installation/dispatch, and broader IBM workflow parity remain separate gates.
