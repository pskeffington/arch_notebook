# Large topology current-source QA — 2026-11-29

- **Task / owner:** Large-scale graph UI QA; orchestration session.
- **Source:** `7e13fb50574c0596a597a65d92acb9ae23436eef` on `codex/ui-00-chart-nested-conditions`.
- **Scope:** Re-run focused topology and virtualized UI regressions against the synced source. No product code changed in this QA pass.
- **Fixture/data:** Synthetic in-memory test cases only. No corpus or saved case was opened or modified by these four test commands.

## Results

| Gate | Result | Evidence |
| --- | --- | --- |
| Deep-chain topology and bounded sample | **PASS** | `analyze_large_deep_chain_keeps_group_summary_and_map_bounded`: 10,000 entities, 9,999 directed links, all reachable, 10,000 groups/summaries, 40 sampled map columns/groups, and bounded proxy map. Exit 0; 1 test passed in 0.55 s. |
| Deep summary helper | **PASS** | `hop_group_summary_handles_deep_large_topologies_in_linear_space`: 50,000 hop groups; counts and summary length asserted. Exit 0; 1 test passed in 0.03 s. This is a helper stress check, not end-to-end analysis of 50,000 entities. |
| Analysis off chart-update path | **PASS** | `deep_topology_analysis_runs_off_the_chart_update_path`: 10,000-entity chain analysis is dispatched without doing the full analysis synchronously in the chart update path. Exit 0; 1 test passed in 0.79 s. |
| Production summary virtualization | **PASS** | `headless_proximity_hop_summary_virtualizes_large_row_sets_and_reaches_tail`: 10,000 summary rows, fixed viewport rendering, scroll-to-tail and bounded visible-row assertions. Exit 0; 1 test passed in 0.13 s. |
| Dense 10k/100k frame timing | **NOT MEASURED** | The benchmark wrapper and a direct optimized benchmark-test invocation yielded no timing report in this session and were interrupted. The deterministic fixture itself generated successfully (10,000 entities, 100,000 relationship records, SHA-256 `8f7127eee91ab5ea912e0865755202f3b05b35d0347012774c056ddd948318a8`). No performance pass/fail is inferred. |
| Native display, input and presentation | **BLOCKED** | No Xvfb, Weston, reachable X11 display, or working Wayland compositor is available in this session. These tests do not establish visual quality, pointer behavior, GPU time, compositor time, or input-to-display latency. |

## Commands

All commands used the already-built workspace cache at `/home/sysadmin/.cache/arch-notebook-qa-target` and exited 0:

```sh
CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --locked --offline large_deep -- --nocapture
CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --locked --offline hop_group_summary_handles_deep_large_topologies_in_linear_space -- --nocapture
CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --locked --offline deep_topology_analysis_runs_off_the_chart_update_path -- --nocapture
CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --locked --offline headless_proximity_hop_summary_virtualizes_large_row_sets_and_reaches_tail -- --nocapture
```

**Handoff:** Synthetic large-topology correctness and headless virtualization **PASS** on the synced source. Dense chart frame performance and native UI acceptance remain unmeasured/blocked. Next meaningful acceptance requires an input-capable desktop session; rerun the release-profile dense benchmark separately when the test runner can complete it and capture the report.
