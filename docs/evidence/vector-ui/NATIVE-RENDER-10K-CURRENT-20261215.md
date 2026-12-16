# Current-release native chart startup — 2026-12-15

**Task / owner:** large-scale topology UI QA / Codex orchestrator

**Branch / source commit:** `codex/ui-00-chart-nested-conditions` / `f5bda2616c1147f5398bf6d45c1320700e535221`

**Scope:** current release app window startup and initial render of the generated 10k entity / 100k relationship case. This checks native window creation and visible pixels; it does not exercise topology compression controls.

## Run and evidence

Build command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-validation-target cargo build --release --locked --offline
```

Result: **PASS**, exit 0; 2m 05s. Four existing dead-code warnings were emitted. The executable was launched with `--open-case /tmp/arch-notebook-native-10k.case.json`, `DISPLAY=:0`, and Wayland disabled. The `Arch Notebook · Link Analysis` X11 window appeared at 1440×900 and rendered the case's dense overview, navigator, entity list, and Analysis pane.

The app-only capture is [`NATIVE-RENDER-10K-CURRENT-20261215.png`](NATIVE-RENDER-10K-CURRENT-20261215.png), SHA-256 `4b04f8b1bec5c90fe574a9d97d4d64e42c93e1a65e0d077cbacef269c9156daf`.

## Acceptance

| Check | Result |
|---|---|
| Current release opens a case and creates a native X11 window | **PASS** |
| Initial dense overview and Analysis pane visibly render | **PASS**, screenshot evidence |
| Production headless UI clicks Detect communities and renders quotient interactions | **PASS** — `headless_ui_drives_geodesic_and_detected_community_actions` and `dense_chart_paints_community_quotient_edges_instead_of_sampled_routes`; raw logs: [action](COMMUNITY-ACTION-HEADLESS-UI-CURRENT-20261215.log), [quotient rendering and click](COMMUNITY-QUOTIENT-HEADLESS-UI-CURRENT-20261215.log). |
| Activate Detect communities and inspect compressed graph interactions in the native window | **BLOCKED** — `xdotool` could not initialize an X session for input; no `/dev/uinput` is available. The captured native view is before topology detection. |
| GPU/compositor path | **NOT VERIFIED** — `/dev/dri` is absent; screenshot does not establish which renderer path produced the pixels. |

This is a startup/render check only. The 100k/1m headless quotient and worker tests are documented separately in [current-head topology QA](TOPOLOGY-QA-100K-1M-CURRENT-20261215.md). Native pointer review and compressed-graph appearance remain open.
