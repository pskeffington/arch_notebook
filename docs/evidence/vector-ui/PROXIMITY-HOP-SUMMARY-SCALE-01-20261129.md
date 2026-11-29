# PROXIMITY-HOP-SUMMARY-SCALE-01 — deep topology summary and viewport QA

## Handoff

- **Task / owner:** large-scale topology-pane QA and repair / Codex implementation session.
- **Baseline:** `codex/ui-00-chart-nested-conditions`, source `05d82b6d0fd31f1d815ec9c7db50a9ee4b85696e`; deep summary work was added on `e1871f6`, then the synchronous topology action was moved off the UI thread on `7b4aea8449c6aaff8ba0a5c15ac77319aac3f069`.
- **Scope:** eliminate repeated full-group scans and offscreen hop-row creation, then keep large topology analysis from blocking chart input and repaint.
- **Changed product paths:** `src/proximity.rs`, `src/main.rs`.
- **Data handling:** fictional in-memory regression fixture only; no retained Clinton case or source records read or changed.

## Finding and repair

The topology pane previously built every hop row on every repaint. For each hop it filtered the full group list, then counted contacts for the matching groups. A deep chain with `G` groups and `H` hops therefore did work proportional to `G × H`, despite the pane showing only 190 px of rows. This reintroduced a large-scale UI cost above the already bounded 48-group map.

Hop summaries now compute once with the cached analysis in a single pass across groups and their contact indexes. The pane uses egui row virtualization at a fixed 20 px row height and builds only rows intersecting the visible scroll range. The full virtualized group and contact indexes remain available below the summary.

The user-triggered topology build now snapshots the selected chart and runs `proximity::analyze` on a worker thread. The chart immediately focuses the requested origin, disables repeat topology actions while work is pending, and keeps repainting. Results apply only if chart identity, entity IDs/names, relationship endpoints/direction, and analyst selection still match the snapshot; otherwise they are discarded with a status message. Chart switches and case resets detach the pending receiver so an old result cannot overwrite the new view.

## Acceptance results

| Gate | Result | Evidence |
| --- | --- | --- |
| Deep synthetic summary regression | **PASS** | 50,000 hop groups with contact and entity counts; `hop_group_summary_handles_deep_large_topologies_in_linear_space` passed. Focused test runtime 0.15 s on the first candidate; the test passed again after summaries moved into cached analysis. This exercises the summary helper, not end-to-end 50k-entity graph analysis. |
| Full 10k-entity deep-chain topology analysis | **PASS** | `analyze_large_deep_chain_keeps_group_summary_and_map_bounded`: 10,000 reachable entities and hops, 10,000 groups and summaries, 9,999 group interactions, correct endpoint/interior contact counts, 40 sampled hop columns/groups, and 9,998 proxy entities. Focused test passed in 0.41 s. |
| Production hop-summary viewport | **PASS** | `headless_proximity_hop_summary_virtualizes_large_row_sets_and_reaches_tail`: renders a 10,000-row summary, shows ten rows in the 190 px viewport, scrolls to `Hop 9999`, and keeps the tail viewport at no more than 11 rendered rows. |
| Retained Clinton corpus topology and production Analysis pane | **PASS** | Exact source `e1871f6`, local `clinton_case_topology` run: 2 passed, 0 failed. The 2,813-entity / 6,173-record case retains 2,128 reachable entities, 10 hop columns, 48 sampled groups, 47 pairs, and 1,315 sampled records; aggregate crossings remain 23→3. The production pane headless A/B measured map-visible frame-build median 74.59 ms vs 70.99 ms without the map, and CPU tessellation median 3.17 ms vs 2.16 ms. This is debug/test-profile CPU timing over 20 frames after five warmups, excluding analysis computation, GPU, compositor, input latency, and FPS. [Aggregate measurements](artifacts/PROXIMITY-HOP-SUMMARY-CLINTON-AB-20261129.json). |
| Retained Clinton corpus on async source | **PASS** | Exact source `7b4aea8`, `clinton_case_topology -- --ignored --nocapture`: 2 passed. The same case topology is retained; with-topology frame-build median 74.38 ms versus 70.72 ms without; CPU tessellation 3.23 ms versus 2.15 ms. These debug/test-profile matched frames display already-computed topology and exclude its worker analysis time, GPU, compositor, input latency, and FPS. [Current async-source measurements](artifacts/PROXIMITY-HOP-SUMMARY-CLINTON-ASYNC-AB-20261129.json). |
| Full Rust suite | **PASS** | `TMPDIR=/home/sysadmin/.cache/arch-notebook-test-tmp CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --locked --offline`: 128 passed, 0 failed, 3 ignored at current product source `e1871f6`; the suite was re-run after evidence checkpoint `e4460ab` with no intervening product-code changes. |
| Formatting and whitespace | **PASS** | `cargo fmt --all` and `git diff --check`, exit 0. |
| Deterministic dense workload fixture | **PASS** | Generated the 10,000-entity / 100,000-record dense fixture twice with `scripts/generate-chart-fixtures.py`; outputs matched byte-for-byte (SHA-256 `8f7127eee91ab5ea912e0865755202f3b05b35d0347012774c056ddd948318a8`), record count was 100,000, and `python3 -m json.tool` accepted the JSON. |
| Dense topology production map | **PASS** | Exact product source `e1871f6` (re-run after evidence checkpoint `e4460ab`), `dense_proximity_map_culls_before_sampling_without_losing_visible_routes`: 48 sampled groups, 576 contact pairs, 156 viewport candidates, 420 hull-culled routes, and 1,872 expected route segments painted inside the production route clip. |
| Exact-head release dense chart benchmark | **PASS, CPU only** | Exact product source `e1871f6` (re-run after evidence checkpoint `e4460ab`); release profile, 10,000 entities / 100,000 records, 1440×900, five warmups and seven measured iterations. Median frame build 83.33 ms, median CPU tessellation 1.14 ms, 20,350 clipped shapes / 94,222 mesh vertices. The two culling-toggle variants have identical output because dense sampling precedes that toggle. [Sanitized raw metrics](artifacts/PROXIMITY-HOP-SUMMARY-DENSE-RELEASE-20261129.json). This excludes topology-analysis computation, GPU, compositor, input-to-display latency, and FPS. |
| Background 10k-hop topology action | **PASS** | Exact product source `7b4aea8`: `deep_topology_analysis_runs_off_the_chart_update_path` constructs a 10,000-entity deep chain, starts the production worker action, verifies the result has not been applied synchronously, renders a chart frame, then receives all 10,000 groups and hop summaries. |
| Stale topology-result protection | **PASS** | `proximity_worker_rejects_changed_chart_data` rejects changed chart identity, entity name, or relationship direction; `proximity_worker_does_not_steal_a_newer_analyst_selection` confirms a completed result cannot override a newer analyst selection. |
| Current release launcher after async repair | **PASS, launch/input limited** | Release build and installed executable SHA-256 `67f6064a53f5a9d14766da27160085e9c9485b485cde2b92f3930ba2bc0daaef`; isolated installer acceptance passes, menu and Desktop launchers match and validate, installed SVG/PNG icons match, and `--version --json` reports 0.1.0. X11 lists the launched app at 1440×900. Screenshot capture aborts with exit 134 and `xdotool` cannot create an input connection, so visual topology-pane interaction remains unverified. |
| Current full suite after async repair | **PASS** | `TMPDIR=/home/sysadmin/.cache/arch-notebook-test-tmp CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --locked --offline`: 131 passed, 0 failed, 3 ignored. Formatting, whitespace, and optimized release build passed. |
| Hosted exact-head CI | **OPEN — no run/status attached** | GitHub reports feature branch head `f53864d2d7a5c985c2810bae44b405bb73e9e50a`; commit statuses are empty for both product source `7b4aea8` and evidence head `f53864d`. Actions workflow-run query for product source `7b4aea8` returns zero runs. Local checks are not presented as hosted CI. |
| First full-suite attempt | **FAIL — environment capacity** | 109 passed, 17 fixture/database tests failed with `ENOSPC` because `/tmp` was full. Rerunning with `TMPDIR` on the workspace filesystem passed all non-ignored tests. No assertion failure remained. |
| Native app launch and startup render | **PASS, limited scope** | The installed `e1871f6` build opened the fictional `VECTOR UI CORRECTNESS FIXTURE` on the desktop and a fresh capture showed the chart and Analysis pane. The capture also includes unrelated desktop windows, so it was not added to repository evidence. This does not show the topology summary interaction. |
| Native pointer/scroll review and GPU presentation | **BLOCKED / NOT MEASURED** | `xwininfo` could not open X display `:0`, and `xdotool` could not create an input connection. Headless results do not establish topology-pane scrolling feel or GPU/compositor/input latency. |
| Exact-head hosted CI and IBM interoperability | **OPEN** | Not checked for this candidate. |

## Reproduction

```sh
cargo fmt --all
git diff --check

python3 scripts/generate-chart-fixtures.py --family dense --nodes 10000 --output /tmp/dense-a.case.json
python3 scripts/generate-chart-fixtures.py --family dense --nodes 10000 --output /tmp/dense-b.case.json
cmp /tmp/dense-a.case.json /tmp/dense-b.case.json
python3 -m json.tool /tmp/dense-a.case.json >/dev/null

ARCH_NOTEBOOK_CHART_RENDER_BENCH_CASE=/tmp/dense-a.case.json \
ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=7 \
TMPDIR=/home/sysadmin/.cache/arch-notebook-test-tmp \
CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target \
  cargo test --release --locked --offline \
  benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --nocapture

CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target \
  cargo test --locked --offline \
  hop_group_summary_handles_deep_large_topologies_in_linear_space

TMPDIR=/home/sysadmin/.cache/arch-notebook-test-tmp \
CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target \
  cargo test --locked --offline \
  analyze_large_deep_chain_keeps_group_summary_and_map_bounded

TMPDIR=/home/sysadmin/.cache/arch-notebook-test-tmp \
CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target \
  cargo test --locked --offline \
  headless_proximity_hop_summary_virtualizes_large_row_sets_and_reaches_tail

ARCH_NOTEBOOK_CLINTON_CASE_PATH=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json \
TMPDIR=/home/sysadmin/.cache/arch-notebook-test-tmp \
CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target \
  cargo test --locked --offline clinton_case_topology -- --ignored --nocapture

TMPDIR=/home/sysadmin/.cache/arch-notebook-test-tmp \
CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target \
  cargo test --locked --offline \
  deep_topology_analysis_runs_off_the_chart_update_path

TMPDIR=/home/sysadmin/.cache/arch-notebook-test-tmp \
CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target \
  cargo test --locked --offline proximity_worker_

TMPDIR=/home/sysadmin/.cache/arch-notebook-test-tmp \
CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target \
  cargo test --locked --offline
```

## Handoff status

Current product-source full Rust suite: **PASS** (131 passed, 0 failed, 3 ignored). Summary aggregation, visible-row rendering, background analysis action, stale-result rejection, dense topology production-map culling/rendering, and release launcher acceptance: **PASS** within their measured scope. Native startup window listing: **PASS, limited scope**. Native screenshot/pointer review, GPU/compositor latency, exact-head hosted CI, and IBM interoperability remain **OPEN**. Re-run candidate-bound checks after source changes. The 50,000-group helper test is distinct from the 10,000-entity full-analysis test; neither claims a 50,000-entity import benchmark.
