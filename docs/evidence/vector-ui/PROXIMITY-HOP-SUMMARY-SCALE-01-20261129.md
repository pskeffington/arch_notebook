# PROXIMITY-HOP-SUMMARY-SCALE-01 — deep topology summary and viewport QA

## Handoff

- **Task / owner:** large-scale topology-pane QA and repair / Codex implementation session.
- **Baseline:** `codex/ui-00-chart-nested-conditions`, source `05d82b6d0fd31f1d815ec9c7db50a9ee4b85696e`.
- **Scope:** eliminate repeated full-group scans and offscreen hop-row creation in the hop summary above the sampled contact map.
- **Changed product paths:** `src/proximity.rs`, `src/main.rs`.
- **Data handling:** fictional in-memory regression fixture only; no retained Clinton case or source records read or changed.

## Finding and repair

The topology pane previously built every hop row on every repaint. For each hop it filtered the full group list, then counted contacts for the matching groups. A deep chain with `G` groups and `H` hops therefore did work proportional to `G × H`, despite the pane showing only 190 px of rows. This reintroduced a large-scale UI cost above the already bounded 48-group map.

Hop summaries now compute once with the cached analysis in a single pass across groups and their contact indexes. The pane uses egui row virtualization at a fixed 20 px row height and builds only rows intersecting the visible scroll range. The full virtualized group and contact indexes remain available below the summary.

## Acceptance results

| Gate | Result | Evidence |
| --- | --- | --- |
| Deep synthetic summary regression | **PASS** | 50,000 hop groups with contact and entity counts; `hop_group_summary_handles_deep_large_topologies_in_linear_space` passed. Focused test runtime 0.15 s on the first candidate; the test passed again after summaries moved into cached analysis. This exercises the summary helper, not end-to-end 50k-entity graph analysis. |
| Full Rust suite | **PASS** | `TMPDIR=/home/sysadmin/.cache/arch-notebook-test-tmp CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --locked --offline`: 126 passed, 0 failed, 3 ignored. |
| Formatting and whitespace | **PASS** | `cargo fmt --all` and `git diff --check`, exit 0. |
| First full-suite attempt | **FAIL — environment capacity** | 109 passed, 17 fixture/database tests failed with `ENOSPC` because `/tmp` was full. Rerunning with `TMPDIR` on the workspace filesystem passed all non-ignored tests. No assertion failure remained. |
| Native app launch and startup render | **PASS, limited scope** | The installed build opened the fictional `VECTOR UI CORRECTNESS FIXTURE` on the desktop and a fresh capture showed the chart and Analysis pane. The capture also includes unrelated desktop windows, so it was not added to repository evidence. This does not show the topology summary interaction. |
| Native pointer/scroll review and GPU presentation | **BLOCKED / NOT MEASURED** | `xwininfo` could not open X display `:0`, and `xdotool` could not create an input connection. Headless results do not establish topology-pane scrolling feel or GPU/compositor/input latency. |
| Exact-head hosted CI and IBM interoperability | **OPEN** | Not checked for this candidate. |

## Reproduction

```sh
cargo fmt --all
git diff --check

CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target \
  cargo test --locked --offline \
  hop_group_summary_handles_deep_large_topologies_in_linear_space

TMPDIR=/home/sysadmin/.cache/arch-notebook-test-tmp \
CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target \
  cargo test --locked --offline
```

## Handoff status

Summary aggregation and visible-row rendering: **PASS**. Native app launch/startup rendering: **PASS, limited scope**. Topology-pane interaction, GPU/compositor latency, exact-head CI, and IBM interoperability remain **OPEN**. Re-run candidate-bound checks after source changes. Do not treat the helper stress case as a full 50,000-entity import benchmark.
