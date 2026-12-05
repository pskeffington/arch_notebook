# Community analysis worker and dense overview scale QA

**Result: PASS** for exact-source automated scale checks, the compact-window UI regression, and recorded native sandbox flows. **BLOCKED** for a fresh Clinton corpus rerun because its mounted case file is not visible in this session. GPU/compositor timing is unmeasured.

## Handoff

- **Task / owner:** Large-scale chart UI responsiveness and density QA / Codex orchestrator.
- **Candidate source commit:** `3dd177541191f9df5a0093a476264b7a41415aca`.
- **Candidate product tree:** `f2966c17f05b68257963dcbf246d12c50a5da484`.
- **Scope:** Worker-backed community analysis, dense chart entity overview rendering, and compact-window toolbar status placement.
- **Changed product path:** `src/main.rs`.

## Findings and corrections

Community detection and Refresh now snapshot chart data, run on a worker, and apply results only when the chart and graph revision still match. A headless production-frame regression verifies that a 10k-entity/100k-record graph continues rendering during analysis.

The chart status message previously shared a wrapped toolbar row with a right-to-left layout. At 1280×800, the status text painted over the Import action. It now occupies a separate full-width row. The regression test failed on the old layout (`status overlaps Import`, exit 101) and passes on the corrected layout (1 passed).

At overview zoom, visible entity marks now aggregate into 32-point screen-space cells. In the native 10k synthetic case this reduced 10,000 entities to 338 visible marks. Entities remain individually represented in the model; zoom, selection, focus, and timeline modes retain individual marks. This visual aggregation is separate from semantic community detection and contact-group topology.

## Evidence

Commands ran against the exact source commit above with locked dependencies offline and temporary build output outside the checkout.

| Check | Result | Evidence |
| --- | --- | --- |
| `cargo check --locked --offline` | PASS · exit 0 | Exact candidate workspace check. |
| `cargo test --locked --offline` | PASS · exit 0 | 151 passed, 0 failed, 3 ignored; 20.42 s. The ignored cases include two retained-Clinton tests and one opt-in benchmark; they are not passes. |
| 10k entity / 100k record worker regression | PASS · exit 0 | Worker test emitted a production headless frame and asserted the dense overview disclosure during analysis. |
| Dense entity marker regression | PASS · exit 0 | Confirms 1,000 visible entities condense to fewer than 25% marks, counts remain represented, selection stays individual, and offscreen entities are omitted. |
| Compact-window toolbar regression | PASS · exit 0 | At 1280×800, confirms status text does not overlap Import, Export, or View. The same regression failed before the fix because status intersected Import. |
| Exact-source optimized 10k/100k chart benchmark | PASS · exit 0 | 30 samples after 5 warmups; frame-build median 20.29 ms with culling and 19.86 ms without, CPU tessellation median 0.504/0.502 ms, p95 frame build 21.07/22.07 ms. Both variants emitted 3,329 clipped shapes and 56,250 mesh vertices. Picking considered 24 visible routes and scanned 2 nearby candidates (3.47 µs median). Raw report [`CHART-UI-BENCH-10K-20261204.json`](artifacts/CHART-UI-BENCH-10K-20261204.json), SHA-256 `d1acd81a13c8674c5b78b93bfde459bffe27bf8b446f2a2c5fd7361b81874d0c`. CPU-only measurements; no GPU, compositor, presentation, or input latency. |
| `cargo fmt --all -- --check`; `git diff --check` | PASS · exit 0 | Formatting and whitespace clean. |
| Exact-candidate optimized release build | PASS · exit 0 | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline` completed in 3m05s. Binary SHA-256 `47028e4992c728d7498dc9b2e07ff844620d6cfaf3ece29780ade5145b92ec4d`; `--version --json` reports `0.1.0`. |
| Dense overview visual observation | PASS · observed | The sandbox run reported 10,000 visible entities condensed to 338 marks. This is a visual observation; the desktop image was running the immediately prior source commit, so it is not presented as exact-head screenshot evidence. |
| Native topology and selection interaction | PASS · observed on prior source | Synthetic 10k/100k case: Map contacts produced 20 within-layer groups, 200 cross-group records, 20 reachable entities and 9,980 outside the origin component. Selecting G3 showed 1 entity, 0 internal records, 2 contact groups. Screenshot [`community-topology-10k-native-20261204.png`](artifacts/community-topology-10k-native-20261204.png), SHA-256 `48e1147d77fd76f3e440ad16f5329ba4c54673216870c7e39309a0170fa94aa5`. |

The earlier native Detect/Refresh screenshot is [`community-detection-10k-native-20261204.png`](artifacts/community-detection-10k-native-20261204.png), SHA-256 `e1927a738ce23fb9c2c283b7308f2a01a34605ac558c078da8b0211714820a20`. That run showed 4,462 communities and 3,962 cross-community pairs. The native visual interactions were on a prior source commit; exact-head tests are listed separately.

## Exact-candidate native UI follow-up (2026-12-04)

- **Source:** GitHub feature-branch commit `28601baad96d0ba2abfb72d8c4ee0c2aafc37513`; tree `3dcb81d3ea677e4c30fc7274b26b87c53e8d709b`. The sandbox release binary was built from that checkout with `cargo build --release --locked`; binary SHA-256 `3b47df8f96108861ef19cdd5de1f6754f46685e22f5a31327c1fb23877ca831c`.
- **Input:** isolated fictional correctness fixture copied from `fixtures/chart/correctness.case.json`, SHA-256 `3170844fdc9db636dcb8dc9505075e486ec060790692bf6dc76cc9b32afe7f5f`; no checked-in fixture was changed. Display was the Linux desktop sandbox at 1280×720.
- **Toolbar / fit view:** **PASS · observed.** At Fit All, eight entities and their chart items were visible. The layout status remained on a separate toolbar row and Import, Export, and View remained unobscured. View menu opened and Fit all entities returned the chart from 188% zoom to an eight-entity overview.
- **Route selection:** **PASS · observed.** Clicking the long relationship label selected its route; the route rendered cyan across the chart and the label remained visible.
- **Zoom / navigator:** **PASS · observed.** Chart wheel zoom changed the displayed zoom to 188%; clicking the navigator repositioned the viewport while the chart remained rendered. The chart stayed interactive after zoom/pan.
- **G3 arrangement and restore:** **PASS · observed and compared.** Community-aware force Arrange and Restore controls were exercised on the isolated fixture. Saved entity coordinates and pin flags matched the original for all eight entities (`PASS: exact coordinates and pin flags restored for 8 entities`). The only write was to `/tmp/arch-notebook-g3-g4-run.case.json` in the sandbox.
- **Evidence limitation:** The sandbox screenshot stream was inspected live but could not be attached as a repository PNG in this follow-up because the returned image payload exceeded the local command transport limit. Earlier topology and detection images remain linked above. These observations do not measure GPU selection, compositor timing, or physical presentation latency.

## Large-scale UI follow-up and toolbar cache — 2026-12-04

- **Source:** working candidate descended from `dcb705ebd253ae68d4e5393db0b81248436323fe`; toolbar cache, diagnostic instrumentation, and evidence ledger updates are included in the candidate commit.
- **Product change:** chart creation options (entity types, relationship types, and formatted entity labels) are now built once per active chart and graph revision. Case-insensitive type collection uses hash sets during rebuild. Graph/template mutations invalidate the cache; chart switching clears it. This removes repeated 10k/100k scans and string formatting from normal toolbar frame submissions.
- **Regression:** `chart_creation_options_cache_reuses_and_invalidates_after_graph_edits` verifies reuse-equivalent content, entity rename refresh, and relationship label refresh. Full offline Rust suite: **PASS**, `152 passed; 0 failed; 3 ignored`, 45.52 s; command `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline -- --test-threads=1`. `cargo fmt --all` and `git diff --check` also passed.
- **10k/100k UI topology A/B:** report [`arch-notebook-chart-ui-topologies-10k-20261204.json`](artifacts/arch-notebook-chart-ui-topologies-10k-20261204.json), SHA-256 `e6fd8dda8c7727de7a0ff55570e6aaad37e9dc960dacf1fd2de8619c6700367a`. Five samples across sparse, hub, disconnected, and dense families; the dense overview frame medians were about 24.8–25 ms, with 24 routes visible. These are headless CPU frame-build timings.
- **Topology layout stress:** [`arch-notebook-community-layout-10k-all-families-20261204.json`](artifacts/arch-notebook-community-layout-10k-all-families-20261204.json), SHA-256 `607775ba81b3271739dab2939c20f94b3669d83c9593485a75ec7bf25b7db317`. Three runs per family; community detection measured 20.16–118.86 ms and force layout medians 19.74–31.1 ms. Connectivity layout medians were 0.67–0.76 ms. Analysis/layout are worker-backed.
- **Raw route geometry worst case:** [`arch-notebook-vector-geometry-10k-all-families-20261204.json`](artifacts/arch-notebook-vector-geometry-10k-all-families-20261204.json), SHA-256 `51f89842957bc41abfba0bb36a94c38ccc51926a1592065297cc27f1f0f262eb`. This deliberately prepares all 100k dense routes; dense production overview samples at most 600. Dense full geometry plus picking median was 70.88 ms (p95 99.33 ms), so this is a stress probe and not the common overview workload.
- **Current-source UI diagnostics:** 30-sample paired dense chart report [`arch-notebook-chart-ui-dense-10k-diagnostics-v3-20261204.json`](artifacts/arch-notebook-chart-ui-dense-10k-diagnostics-v3-20261204.json), SHA-256 `f1f853c2eeee4a1d6fb460b94dd48e46885aa16c4f82142c5bf377311c40b692`; diagnostic JSONL [`arch-notebook-chart-ui-dense-diagnostics-v3-20261204.jsonl`](artifacts/arch-notebook-chart-ui-dense-diagnostics-v3-20261204.jsonl), SHA-256 `d305dcdd45d6141f21762da7649bce9ecf2a244585302d968b720f26cf32a26b`. The 64-sample-per-metric logger reported chart preparation median 8.27 ms (p95 9.29), canvas panel submission 11.06 ms (p95 12.61), and total headless CPU frame median about 23.7–24.2 ms (p95 about 25.5–26.1). These artifacts predate the toolbar-cache optimization and therefore establish the baseline, not a before/after claim. No post-cache performance delta is claimed yet.
- **Benchmark harness repair:** `scripts/benchmark-chart-vector-geometry.py` now accepts `--temp-dir`, removes each per-case fixture as it completes, and reports failed subprocess output and exit code. A deliberate exit-17 fixture shim verified diagnostics and cleanup. Python `py_compile` passed before final cleanup of generated `scripts/__pycache__`.
- **Limits:** synthetic data only; retained Clinton rerun remains **BLOCKED** because the case file is not available in this runtime. Measurements are CPU-side and do not establish GPU/compositor timing or displayed FPS.

## Post-cache dense UI performance comparison — 2026-12-05

- **Candidate source:** commit `a91ae90c00be46113f35c6a3c82cb4fe6981dd55`; optimized test binary SHA-256 `5f1d225ddf8549c2382dc1cf323fa474a420ada365c60b5b6eaed189f561b136`.
- **Input:** deterministic synthetic dense chart, 10,000 entities and 100,000 records; SHA-256 `8f7127eee91ab5ea912e0865755202f3b05b35d0347012774c056ddd948318a8`. This exactly matches the retained pre-cache run.
- **Command:** `ARCH_NOTEBOOK_CHART_RENDER_BENCH_CASE=/tmp/arch-notebook-dense-10k-100k-current.json ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=30 ARCH_NOTEBOOK_CHART_RENDER_BENCH_WARMUPS=5 ARCH_NOTEBOOK_CHART_RENDER_BENCH_DATASET_LABEL='Synthetic dense topology 10k entities 100k records' ARCH_NOTEBOOK_CHART_DIAGNOSTICS=/tmp/arch-notebook-chart-ui-post-cache-20261205.jsonl CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --exact tests::benchmark_headless_chart_ui_and_tessellation_cpu --nocapture --test-threads=1`. **PASS**, 1 benchmark passed, 2.24 s.
- **Comparison:** pre-cache release test binary `4b496a00ea388bd12cab550925b2a78c0f944cd67a02bef3e43da6e78cdf7585`, source before the toolbar cache. Both runs used 30 measurements, 5 warmups, identical fixture SHA, 1440×900 viewport, no focus, labels, or collapsed analysis sections. Median app frame construction fell from 24.17 ms to 15.73 ms with route culling disabled and from 23.68 ms to 15.95 ms with culling enabled (about 35% and 33% lower). p95 fell from 25.52/26.12 ms to 18.78/19.50 ms. Tessellation medians were 0.564/0.573 ms before and 0.595/0.594 ms after; this CPU tessellation stage did not improve. Route picking median was 3.64 µs before and 3.81 µs after. This paired before/after result supports a lower headless CPU frame-build cost on the measured fixture; it does not establish GPU use, displayed FPS, or presentation latency.
- **Raw post-cache artifacts:** [`arch-notebook-chart-ui-post-cache-20261205.json`](artifacts/arch-notebook-chart-ui-post-cache-20261205.json), SHA-256 `6d8977fbb285eeae8066a46d276ba4fdb9fb3deca3e97b3c15dc0b612ff083f3`; [`arch-notebook-chart-ui-post-cache-20261205.jsonl`](artifacts/arch-notebook-chart-ui-post-cache-20261205.jsonl), SHA-256 `dd3ab6e059d60ca13b5df19bbe790b2011cc4a735cd060d968b720f26cf32a26b`.

## Limitations and next action

- The user reports the share is mounted, but `/home/sysadmin/Research/temp` and `/home/sysadmin/Research.Databases/TRANSCRIBE` do not exist in this runtime; no Research/SMB mount appears in `mount`. A few Clinton-related source PDFs are visible in `TRANSCRIBE-QA`, but the retained case JSON required by the tests is absent. **Fresh Clinton corpus rerun: BLOCKED.** Previously recorded Clinton results in older evidence remain historical and are not claimed as this candidate's run.
- GPU/compositor timing, presented frame rate, and hardware GPU selection were not measured. Native sandbox screenshots show app state, not those performance properties.
- The shell Git remote could not resolve GitHub; the connected GitHub API is used to sync the candidate branch and its tree is verified against local content. Local tracking metadata may remain stale.
- **Next action:** expose the retained Clinton case in this session and rerun its ignored integration tests on this candidate; separately measure native GPU/compositor presentation if that is an acceptance requirement.
