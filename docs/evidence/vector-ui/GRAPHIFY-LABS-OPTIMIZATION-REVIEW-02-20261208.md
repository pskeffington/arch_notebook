# Graphify-Labs follow-up: indexed topology labels — 2026-12-08

## Handoff

- **Task / owner:** Remove repeated large-list entity name scans from the Chart analysis topology panes.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline:** `814a143919629b53b81f339ebc0a81236276052f`.
- **Scope:** Reuse the chart's revision-tagged UUID-to-index cache for topology panel labels. No dependency, graph result, ordering, or rendered label changes.

## Finding and change

Topology analysis rows resolved names with `entities.iter().find(...)`. In a large imported case, every visible row could scan much of the entity vector on every frame. The Chart analysis pane now obtains the existing cached chart UUID index once and uses indexed access for geodesic centers, cross-group proxies, network groups, visible community names, relationship endpoints, community proxies, and network bridges. Lookup cost is expected O(1) per visible label after cache construction, instead of O(entity count). The cache remains keyed to active chart and graph revision.

## Evidence

| Gate | Result | Evidence |
| --- | --- | --- |
| Rust compile | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` exited 0. |
| Formatting / whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check` exited 0. |
| Topology UI regression | **PASS** | `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_proximity_map_culls_before_sampling_without_losing_visible_routes -- --test-threads=1` exited 0 (1 passed). This test validates dense map route culling, not a direct frame-time A/B for analysis labels. |
| Release-mode topology test | **BLOCKED** | Release test runner made no progress and had no cargo/rustc process visible in the process table; stopped after polling. No release result claimed. |
| Large-scale visual/frame acceptance | **OPEN** | No matched before/after timing was captured for the analysis pane, and native compositor presentation remains outside this headless check. |

## Graphify-Labs review outcome

This follows Graphify-Labs' general advice to avoid repeating graph work, using an existing index/cache boundary. It does not port its Canvas 2D export or density-based hiding controls; those could obscure record-level relationships and need native visual and selection benchmarks first.
