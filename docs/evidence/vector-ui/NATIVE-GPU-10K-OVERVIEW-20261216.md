# Native GPU host check — 10k entity overview — 2026-12-16

**Task / owner:** Large-scale graph UI and native-renderer verification / Codex
**Source commit:** `8319b27d4057030ada5223d5b58f858a5acc39d9`
**Input:** `/home/sysadmin/.cache/arch-notebook-dense-10k.case.json`, synthetic 10,000-entity / 100,000-relationship fixture; 60,353,108 bytes; SHA-256 `8f7127eee91ab5ea912e0865755202f3b05b35d0347012774c056ddd948318a8`.

## Checks

| Command / action | Result |
|---|---|
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` | **PASS**, 305 passed, 0 failed, 26 ignored; 31.84 s |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline` | **PASS**, exit 0; 3m00s; 15 existing dead-code warnings |
| `glxinfo -B` | **PASS**, OpenGL reports AMD Radeon RX 9060 XT (`radeonsi`, `gfx1200`), `Accelerated: yes`, 16 GB video memory |
| `vulkaninfo --summary` | **PASS**, enumerates AMD Radeon RX 9060 XT as a discrete RADV GPU and llvmpipe as a CPU fallback |
| `env -u WAYLAND_DISPLAY DISPLAY=:0 XDG_CONFIG_HOME=/tmp/arch-notebook-native-qa/config XDG_DATA_HOME=/tmp/arch-notebook-native-qa/data XDG_CACHE_HOME=/tmp/arch-notebook-native-qa/cache /tmp/arch-notebook-target/release/arch-notebook --open-case /home/sysadmin/.cache/arch-notebook-dense-10k.case.json` | **PASS**, separate native window opened with the synthetic case; process remained running until test cleanup sent SIGINT (exit 130) |
| `spectacle --activewindow --background --nonotify --output /tmp/arch-notebook-native-graph-start.png` | **PASS**, captured the native test window; screenshot shows the loaded 10k-entity chart and the **Build topology graph** control |
| `/bin/bash -lc 'DISPLAY=:0 xdotool windowactivate --sync 0x1200003 mousemove --window 0x1200003 390 205 click 1'` | **BLOCKED**, `xdotool` returned `Failed creating new xdo instance`; no input was sent to the existing user window |

## Evidence and limits

The captured window is [the native 10k overview screenshot](artifacts/NATIVE-GPU-10K-OVERVIEW-20261216.png), 1468×952 PNG, SHA-256 `e4a2f19d9a9c13c0b2e348ce48e855cf2f5669e7cef4320367c1f5490295b3e2`.

This confirms that the current release binary opens and draws the large synthetic case on a host exposing an accelerated AMD OpenGL renderer. The screenshot shows the initial entity overview, not the topology quotient. The host exposes no `/dev/dri` device node to this command environment, and no process-level GPU utilization was measured. Native **topology graph readability and interaction remain BLOCKED** because the sandbox could capture but not inject a click into the test window. Headless topology tests remain the current graph-rendering acceptance evidence. Clinton-corpus QA remains open because no corpus file or research share is mounted in this session.

**Status:** **PASS** for current-source release suite/build, accelerated host renderer discovery, and native launch/capture of the 10k synthetic overview. **BLOCKED** for native topology-control interaction and GPU utilization measurement. **OPEN** for Clinton-corpus processing.

**Changed paths:** `README.md`, this report, and the screenshot artifact.
