# Large import and topology QA — 2026-11-29

## Handoff

- **Task / owner:** large-case import, graphing, and UI-path QA / Codex session.
- **Baseline:** `codex/ui-00-chart-nested-conditions`, source `302f4d80a6ecf5ced9ce4edd8cef2e9a793c19b6`; clean and synchronized with its remote tracking ref before this QA pass.
- **Initial visual candidate:** commit `59f4211e0a142ae4f612df7ab9067a1b8c549958`; optimized Linux binary SHA-256 `54a18c2f5df3d0fa6ddbc4091b80ed98c565a8ff7829a7d5c3cea04d4f2ace1c`. Performance follow-up source and artifact digests are recorded below.
- **Scope:** dense-chart UI/rendering fixes, name clipping regression, sidebar list virtualization, route-lane prep optimization, 10k synthetic desktop and frame QA, retained Clinton topology tests, and locked Rust builds. Synthetic data is fictional and remains in `/tmp`.
- **Changed product path:** `src/main.rs`. Evidence screenshots are in `artifacts/` beside this report.

## Findings and repairs

A live 10,000-entity / 100,000-relationship chart exposed two usability problems: representative routes still crossed the canvas densely, and an overlong imported Unicode name could paint outside its entity card. The chart now switches to a dense overview above 2,000 relationships, renders compact entity marks, limits sampled overview routes to 24, keeps selected/focused/path routes prominent, and opens detailed records through focus/zoom and Connections. Hovering a compact entity displays its full name. The entity result list is virtualized, and common unique-edge lane calculation avoids sorting display metadata on every frame.

Screenshots document the iterative QA. The 600-route overview was rejected as too tangled; 120 routes was clearer but remained busy; the 24-route candidate was retained. The synthetic fixture uses diagonal row coordinates and remains visually dense even after the fix. The captured desktop result establishes rendering only, not complete visual acceptance or interaction ergonomics.

## Results

| Gate | Result | Evidence |
| --- | --- | --- |
| Formatting and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check`, exit 0. |
| Rust tests | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`, exit 0: 120 passed, 0 failed, 3 ignored. |
| Focused dense-chart sampling/picking test | **PASS** | `cargo test --locked --offline dense_chart_auto_relationship_labels_preserve_routes_and_picking`, exit 0. Verifies deterministic sample bound, selected/focused route retention, and hit testing. |
| Clinton topology and production-pane render tests | **PASS** | With `ARCH_NOTEBOOK_CLINTON_CASE_PATH=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json`, `cargo test --locked --offline clinton_case_topology -- --ignored --nocapture`, exit 0: 2 passed. Real case: 2,813 entities, 6,173 records; sampled topology represented 1,315 records, 48 groups, 47 contact pairs; aggregate crossings 23→3. Case was not saved or modified by the tests. |
| Locked check, debug build, optimized release build | **PASS** | All commands exited 0 with `CARGO_TARGET_DIR=/tmp/arch-notebook-target`. Release binary digest above. |
| Dense 10k/100k full-app UI and tessellation benchmark | **PASS, performance limit recorded** | `ARCH_NOTEBOOK_CHART_RENDER_BENCH_CASE=/tmp/arch-notebook-dense-10k.case.json ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=5 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --nocapture`, exit 0. Fixture SHA-256 `8f7127eee91ab5ea912e0865755202f3b05b35d0347012774c056ddd948318a8`; 10,000 entities, 100,000 records. Debug-profile median app frame build ~1.55 s; CPU tessellation ~7 ms; output 20,368 clipped shapes / 96,776 vertices. Benchmark is headless and does not measure GPU/compositor/input latency. |
| Native desktop rendering | **PASS, render-only** | Optimized release app opened the fictional 10k fixture at 1440×900 in X11. Final capture: [`24-route dense overview`](artifacts/LARGE-IMPORT-10K-overview-24routes-20261129.png) (SHA-256 `fe56e27941a420d480e487c6480611a8df811577f5029baee0cc0407416682fe`). Earlier 600- and 120-route captures are retained to show why those candidates were rejected. |
| Native pointer/keyboard interaction, responsiveness, and GPU presentation | **NOT MEASURED** | The live capture verifies rendering and hover text visible at capture time; no scripted input trace, GPU-offload measurement, or input-to-display latency measurement was performed. |
| SQL large-import/capture workflow | **PASS, prior checkpoint** | The earlier `scripts/test-sql-scale-acceptance.py --binary /tmp/arch-notebook-target/debug/arch-notebook` run passed 7,121/7,121 relationship rows, zero skipped rows, two snapshots, deliberate confidence decline, atomic persistence, nullable attributes, and source immutability. This workflow was not rerun on this final UI-only source candidate. |
| Cross-platform CI, IBM application interoperability, release admission | **BLOCKED / NOT IN SCOPE** | No exact-candidate CI or IBM application/schema check was performed; no release was created. |

## Commands and observed exits

All commands below ran in `/tmp/arch-notebook-remote-candidate`; successful commands exited 0.

```sh
cargo fmt --all -- --check

git diff --check

CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline

ARCH_NOTEBOOK_CLINTON_CASE_PATH=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json \
  CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline clinton_case_topology -- --ignored --nocapture

CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --locked --offline
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline
```

## Acceptance and next action

Initial dense-chart visual iteration and tested production behavior: **PASS WITH PERFORMANCE LIMIT**. Clinton topology test and initial desktop rendering: **PASS for the measured scope**. The follow-up optimized release-profile benchmark below measures frame construction under 100 ms median; this does not measure presentation. Full native UI acceptance, exact-head hosted CI, external IBM interoperability, and release admission: **BLOCKED / OPEN**. The earlier greater-than-one-second measurement was from a debug-profile candidate before the follow-up optimizations. Next owner should run an input-capable analyst review and exact-head CI. Do not infer smooth interaction from a screenshot or headless timing.

## Performance follow-up — source after `59f4211`

### Changes

The release follow-up targets CPU work in the dense overview:

- Dense overview lane geometry is prepared only for its displayed sample; detailed geometry is recomputed when zoomed in or when a path, source, or group focus requires full route highlighting.
- Dense overview and navigator paint loops use 24 direct, evenly spaced record indices instead of scanning the full link array to find sample members.
- The chart sidebar caches Name/Type ordering by active chart, sort mode, and a fingerprint of entity IDs/names/types. Text search and connection-count sorting remain dynamic.
- Theme-line/event adjacency is skipped when the chart has no theme-line entities.

The complete 10,000-entity/100,000-record case remains available to Connections and full-case picking. Dense overview samples affect only the initial picture. Focused relationship lane layout is explicitly full detail.

### Results

| Gate | Result | Evidence |
| --- | --- | --- |
| Release-profile full-app frame benchmark | **PASS, CPU-only measurement** | Seven measured iterations after five warmups on the 10k/100k fictional chart. Median app update/frame build: 84.35 ms; median CPU tessellation: 1.23 ms; 20,354 clipped shapes / 94,753 vertices. Both culling-toggle variants produce identical draw output because the dense sample bounds routes before that toggle; raw sanitized benchmark output: [`LARGE-IMPORT-10K-release-ui-bench`](artifacts/LARGE-IMPORT-10K-release-ui-bench-20261129.json). |
| Full Rust suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`: 121 passed, 0 failed, 3 ignored. Includes `chart_entity_order_cache_rebuilds_for_name_and_kind_edits`. |
| Clinton topology/render tests | **PASS** | With the retained case path, `cargo test --locked --offline clinton_case_topology -- --ignored --nocapture`: 2 passed. Topology remains 48 groups / 47 contact pairs / 1,315 represented records; measured frame median in release test profile is approximately 87 ms. |
| Formatter, diff check, locked check/debug/release application builds | **PASS** | Commands completed successfully; final optimized app SHA-256 `e21e3c963278db31ebc322d5d377d125cbf08ee2a3aca1c0a81c816955375a79`. |
| Current-source native screenshot and input-driven interaction | **BLOCKED** | The release process remained running, but the capture/input tools could not open `:0` in this continuation. Earlier 24-route screenshot is from the preceding visual iteration, not this exact source and is not presented as current-candidate evidence. |

Benchmark command:

```sh
ARCH_NOTEBOOK_CHART_RENDER_BENCH_CASE=/tmp/arch-notebook-dense-10k.case.json \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=7 \
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
  cargo test --release --locked --offline \
  benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --nocapture
```

### Acceptance update

Measured optimized headless app-update work is below 100 ms median for this fixture, substantially lower than the earlier debug-profile measurement. This is **not** a measured 60 FPS result: it excludes GPU presentation, compositor work, and input-to-display latency. Large-case UI behavior and route selection remain test-covered, but exact-current native input/visual acceptance remains **BLOCKED** until capture/input access returns. Exact-head hosted CI and IBM application interoperability remain open. The final source commit and branch synchronization are recorded in the turn handoff after commit.
