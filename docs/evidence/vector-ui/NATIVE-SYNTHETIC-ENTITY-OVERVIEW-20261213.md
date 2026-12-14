# Native window check: synthetic 10k case

**Task / owner:** inspect current native large-case rendering / Codex orchestrator

**Baseline commit:** `8357fb790ed37fe8fb97cef3773887ed402f0abb`

**Candidate source SHA-256:** `src/main.rs` = `f1dcba458336633671238decc69ce91ef58dc33b127bee33a3ee695d12a84b71`

**Case:** `/home/sysadmin/.cache/arch-notebook-dense-10k.case.json` (`VECTOR UI DENSE`, 10,000 entities / 100,000 links; generated fictional entities and relationships)
**Build:** optimized local binary, locked/offline; `cargo build --release` exit 0 with four existing dead-code warnings.

## Result

| Check | Result |
|---|---|
| Launch on Wayland | **FAIL / environment** — Winit returned `WaylandError(Connection(NoCompositor))`. |
| Retry on X11 with isolated XDG data/config/cache paths | **PASS, partial** — application window opened and loaded the synthetic case. |
| Native source-entity overview baseline | **PASS, finding** — [before screenshot](artifacts/NATIVE-SYNTHETIC-ENTITY-OVERVIEW-20261213.png), SHA-256 `45c4fd197a93e8387626d589de4f61b37efa119c4a863e763b7cfd83d2f3d11e`, showed overlapping labels on sampled relationship routes. |
| Dense automatic label-collision fix | **PASS, partial native check** — [after screenshot](artifacts/NATIVE-SYNTHETIC-ENTITY-OVERVIEW-AFTER-LABEL-CULL-20261213.png), SHA-256 `8a7d0b8ccd75dec2fa3057a91a95dbc045e82fee086d6e3ec803aa869dfe8260`, captured from the current candidate. Automatic dense mode keeps non-overlapping labels and prioritizes selected/focused ones; route rendering and picking are unchanged. Explicit “Show all relationship labels” remains an override. |
| Community quotient graph visual inspection | **NOT VERIFIED** — the opened case showed the entity overview. The `Detect communities` control was visible, but X11 input tools could not connect to this session to activate it. |
| Native input, GPU, compositor timing | **NOT VERIFIED** — no native interaction or presentation timing was recorded. |

The before/after captures show the native 10k entity overview loading with sampled routes. The candidate reduces label collisions, but the screen remains a dense source overview with 460 spatial marks. It does not represent the community-quotient graph and does not establish whether proxy anchors, cut vertices, or compressed edges read well in native rendering. Headless quotient assertions and frame-budget tests remain the current evidence for that path.

The candidate's automatic label layout sorts selected labels first, focused path/source/group labels second, and ordinary labels last, then keeps labels whose padded rectangles do not collide. Thus a selected record wins over an overlapping sampled label. This affects label drawing only; routes and record picking are unchanged. “Show all relationship labels” deliberately bypasses collision suppression.

| Candidate check | Result |
|---|---|
| `dense_relationship_labels_avoid_collisions_and_keep_priority` | **PASS**, overlapping candidates resolve to selected label plus distant label; accepted bounds do not overlap. |
| `dense_chart_auto_relationship_labels_preserve_routes_and_picking` | **PASS**, automatic/sparse behavior, explicit show-all, route rendering, and exact record selection still pass. |
| `cargo test --locked --offline` | **PASS**, 276 passed, 0 failed, 21 ignored; 96.10 s. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline one_million_parallel_records_expand_without_blocking_ui -- --ignored --exact tests::one_million_parallel_records_expand_without_blocking_ui --nocapture --test-threads=1` | **PASS**, 1m parallel-record interaction stress; selected record `PARALLEL-0500000`, sampled routes 96, max-zoom routes 600, settled chart 0.605 ms, expansion 1.239 s, max progress frame 5.515 ms. |
| `cargo fmt --all -- --check && git diff --check` | **PASS**, exit 0. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` | **PASS**, exit 0; four existing dead-code warnings. |

The locally present service-intake case is a one-entity scanned-document placeholder with no links; it is not usable topology data. No retained Clinton mailbox case or NFS/NFS4/CIFS mount was available during this check.

## Reproduction

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline
XDG_DATA_HOME=/tmp/arch-notebook-ui-review/data XDG_CONFIG_HOME=/tmp/arch-notebook-ui-review/config XDG_CACHE_HOME=/tmp/arch-notebook-ui-review/cache DISPLAY=:0 WAYLAND_DISPLAY=wayland-1 /tmp/arch-notebook-target/release/arch-notebook --open-case /home/sysadmin/.cache/arch-notebook-dense-10k.case.json
env -u WAYLAND_DISPLAY XDG_DATA_HOME=/tmp/arch-notebook-ui-review/data XDG_CONFIG_HOME=/tmp/arch-notebook-ui-review/config XDG_CACHE_HOME=/tmp/arch-notebook-ui-review/cache DISPLAY=:0 /tmp/arch-notebook-target/release/arch-notebook --open-case /home/sysadmin/.cache/arch-notebook-dense-10k.case.json
spectacle --activewindow --background --nonotify --output /tmp/arch-notebook-native-review.png
spectacle --activewindow --background --nonotify --output /tmp/arch-notebook-native-review-after.png
```

The test window was closed after capture. App data/config/cache paths were directed to `/tmp/arch-notebook-ui-review` so the native review did not initialize or modify the normal user app-data directory.
