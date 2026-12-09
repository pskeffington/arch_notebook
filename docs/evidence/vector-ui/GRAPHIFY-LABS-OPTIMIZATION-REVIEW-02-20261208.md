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

## Matched large UI benchmark follow-up

Added opt-in `tests::topology_analysis_panel_resolves_tail_proxy_labels_at_scale`, which renders the full production Chart frame at 1440×1600 with 100,000 entities and eight cross-group proxies placed at the end of the entity vector. It asserts the `CROSS-GROUP PROXIES` section and the tail entity label are actually visible, then records 20 warm frame-build samples.

| Variant / run | Median frame build | P95 | Max | Result |
| --- | ---: | ---: | ---: | --- |
| Old linear proxy-name lookup, run 1 | 67.299 ms | 72.700 ms | 74.407 ms | **PASS**, 20 samples |
| Cached UUID-index lookup, run 1 | 55.789 ms | 60.939 ms | 61.944 ms | **PASS**, 20 samples |
| Old linear proxy-name lookup, adjacent run 2 | 69.221 ms | 77.476 ms | 79.402 ms | **PASS**, 20 samples |
| Cached UUID-index lookup, adjacent run 2 | 59.173 ms | 83.600 ms | 83.713 ms | **PASS**, 20 samples |

The median improved 17.1% in run 1 and 14.5% in the adjacent second pair. P95/max varied in the second pair, so this headless debug benchmark supports a lower median frame-build cost but does not establish a tail-latency improvement. Measurements include unrelated chart work and are not release-mode or native presentation results.

Run the benchmark with:

```sh
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline topology_analysis_panel_resolves_tail_proxy_labels_at_scale -- --ignored --nocapture --test-threads=1
```

A release-mode run was attempted but `/tmp` reached 97% utilization (578 MB available of 16 GB) and the compiler process disappeared while the command session remained open. It was stopped without claiming a release result. The regular compile, formatting checks, and focused dense-map regression pass on the candidate.

### Release retry after target cleanup

The project target was cleaned with `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo clean` (3.2 GiB regenerated artifacts removed, leaving 4.8 GiB free). A fresh release test compiled dependencies and reached `arch-notebook`, but its process disappeared while the tool session remained open; no cargo/rustc process was visible, `/tmp` still had 4.3 GiB free, and no test result was produced. The session was stopped. Release acceptance remains **BLOCKED** by the current build execution failure, independently of the earlier low-disk attempt.

## Current full-suite validation

On commit `9ae0214`, `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline -- --test-threads=1` exited 0: **202 passed, 0 failed, 12 ignored**, 189.47 s. This includes the 10k-entity/100k-record community-analysis worker stress test, the 50k/500k file-open case, and existing 100k entity/100k-record chart topology tests. The new 100k label-frame benchmark is ignored by default and was run separately.

The old/current label benchmark comparison used the same fixture and process test implementation. For the old variant, only the cross-group proxy name expression was temporarily changed back to `entities.iter().find(...)`; the source was restored before commit. The reported medians describe headless debug frame construction and vary between runs; they do not demonstrate GPU or compositor presentation performance.

## Release-mode A/B and current pointer stress

The 100k-tail-proxy frame benchmark was also run with the optimized release profile. The old variant temporarily restored the original linear lookup for the first visible cross-group proxy row; the checked-in source was restored and verified byte-identical before final validation.

| Release variant | Median frame build | P95 | Max | Result |
| --- | ---: | ---: | ---: | --- |
| Old linear lookup | 12.117 ms | 14.076 ms | 14.206 ms | **PASS**, 20 samples |
| Cached UUID index | 8.014 ms | 9.315 ms | 9.315 ms | **PASS**, 20 samples |

The release median decreased 33.9% and P95 decreased 33.7% for this fixture. The candidate result is below the 16.7 ms CPU frame budget for all 20 measured frames. This is a headless CPU frame-build benchmark, not GPU/compositor acceptance.

The current release pointer stress test passed with 100,000 entities and 1,000,000 records: drag update 7.824 ms, maximum linked-row progress frame 10.735 ms (8 progress frames), navigator click pan 20.055 ms, zoom 9.459 ms, selection press/release 10.214/9.605 ms. The pan measurement includes both click press and release frames; per-frame average is about 10.03 ms. Existing opt-in diagnostics measured navigator CPU submission at 0.192 ms maximum. A repeat pointer run measured drag 8.584 ms and linked-row max frame 12.361 ms. Pan remains within frame budget per input frame, and no navigator bottleneck was found.
