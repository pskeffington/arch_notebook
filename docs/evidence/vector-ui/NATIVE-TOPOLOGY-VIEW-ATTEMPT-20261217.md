# Native topology view attempt — 2026-12-17

## Handoff

- **Task / owner:** visually inspect a production topology graph on the current desktop session / Codex.
- **Source baseline:** `73833f3086f91b09db0361c360ace83cd35a4e97` on `codex/ui-00-chart-nested-conditions`.
- **Scope:** build the current release binary, open a generated fictional 10k-node / 100k-record case through `--open-case --open-topology`, and inspect its rendered window.

## Evidence

- **PASS — release build:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline`, exit 0. Binary `/tmp/arch-notebook-target/release/arch-notebook`, 15,278,232 bytes, SHA-256 `c1fbe9a0f4e7e9b07db143adc6f5f561909ff8bb3240e01b331725a26b8d3c8c`.
- **PASS — fictional fixture generation:** `python3 scripts/generate-chart-fixtures.py --family dense --nodes 10000 --output /tmp/arch-notebook-native-topology-10k.case.json`, exit 0. The temporary case had 10,000 fictional entities, 100,000 relationship records (50,000 directed / 50,000 undirected), and SHA-256 `8f7127eee91ab5ea912e0865755202f3b05b35d0347012774c056ddd948318a8`.
- **BLOCKED — native visual inspection:** `env -u WAYLAND_DISPLAY /tmp/arch-notebook-target/release/arch-notebook --open-case /tmp/arch-notebook-native-topology-10k.case.json --open-topology` created a live process, which was stopped with Ctrl-C (exit 130) after the screenshot/display path failed. No image was captured and no visual readability claim is made.
- `spectacle -b -n -o /tmp/arch-notebook-native-before.png` aborted with exit 134. `wayland-info` failed with `failed to create display: Operation not permitted`. XWayland `xwininfo -root -tree` worked once before the capture attempt, then reported `unable to open display :0`. `/dev/dri` is absent in this execution environment.
- **PASS — cleanup:** the generated `/tmp/arch-notebook-native-topology-10k.case.json` was removed, and the test application process was stopped. The installed launcher was not replaced.

## Acceptance ledger

- **PASS:** current-source release binary builds offline.
- **PASS:** deterministic, clearly fictional large topology case generated with recorded digest.
- **BLOCKED:** native rendered topology, text legibility, pointer behavior, and GPU presentation were not observed. Current environment exposes neither a stable screenshot path nor a DRM device.
- **NOT RUN:** Clinton mailbox case. Its source PDF, case JSON, and database remain absent; no research share is mounted.

## Next step

Repeat the same release binary and fixture command in a desktop session with an accessible screen-capture path. Capture the topology after it finishes opening, then inspect the 10k/100k view at normal and zoomed scales. Keep this result separate from the existing headless release-suite passes.
