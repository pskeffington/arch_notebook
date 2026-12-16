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

## Graphify-Labs v0.9.128 follow-up review

Reviewed the current upstream release notes on 2026-12-08. v0.9.128 adds same-output watch-path changes that parse the existing graph once per reconcile, skip Markdown reconciliation when no Markdown was re-extracted, and index prior community members when checking saved labels. These optimize Graphify's repository extraction and incremental file graph pipeline; Arch Notebook has no equivalent source-file reconciliation stage, so those changes do not justify a direct port. The earlier v0.9.127 parallel symbol-resolution and path-index changes likewise target code extraction, not relationship analysis.

One new Arch Notebook candidate is visible in the current chart path: `chart_visible_entity_paint_indices_from_entities` and `chart_dense_entity_overview_from_positions` scan the entity list and perform a position-map lookup for every entity when dense chart geometry/overview caches are rebuilt. The chart position worker performs these scans asynchronously, and the dense overview is cached for the current chart/transform, so this is not repeated on every paint frame. At high zoom with a small visible subset, the refresh still does O(V) work and can delay updated geometry after a pan/zoom. A revision-tagged spatial index over normalized entity coordinates could reduce candidate enumeration to nearby tiles, but coordinate edits, viewport edge padding, locked entities, fit/zoom transforms, and hit-test parity make correctness nontrivial. **Recommendation: profile this path first on 100k/1m entity fixtures; only implement a spatial index if matched release measurements show meaningful transform-refresh improvement and preserve visible markers and pointer selection.** No code change was made in this review.

The 600-route sampling cap keeps `chart_dense_relationship_sample_indices`' vector membership checks bounded, so replacing those checks with a more complex set structure is not currently a justified optimization. Existing cached UUID lookups, route culling, bounded dense sampling, and capacity-aware community scratch reuse already apply the relevant avoid-repeated-work patterns. Native GPU/compositor timing and the real Clinton case remain open acceptance gaps.

### Outcome

| Review item | Result |
| --- | --- |
| Current Graphify-Labs release checked | **PASS** — v0.9.128 marked Latest on the upstream releases page. |
| Directly portable upstream change found | **NONE** — current same-output wins target incremental code extraction/reconciliation. |
| New in-repository optimization candidate | **IMPLEMENTED** — defer synchronous duplicate UUID-index construction to the existing dense chart position worker; retain a benchmark-first spatial-index investigation for cache refresh scans. |
| Scope change or dependency | **NONE** — no dependency or analysis-output change; the follow-up stays within chart UI cache reuse. |

### High-zoom scale probe

On 2026-12-09, the opt-in release-profile full-app chart probe used the synthetic 100k-entity / 1m-link fixture at 3× zoom. Before the change, two 12-sample / 3-warmup runs **FAILED** the 16.7 ms cold-frame target at 17.292 ms and 20.175 ms. Diagnostics showed the topology analysis pane synchronously building a UUID-to-index map while the dense chart position worker was already building the same index; the UI-thread map build took 6.715 ms in the diagnostic repeat. The analysis pane now reuses the revision-valid cache when ready and defers to the active dense position worker while it is being built, showing a brief preparation message meanwhile. This removes duplicate UI-thread work without changing the cached index or topology results.

| Gate | Result | Evidence |
| --- | --- | --- |
| 100k / 1m, 3× zoom, cold first frame before fix | **FAIL** | 17.292 ms and 20.175 ms; [run 1](artifacts/GRAPHIFY-LABS-ZOOM3-100K-1M-BEFORE-01-20261209.log), [run 2](artifacts/GRAPHIFY-LABS-ZOOM3-100K-1M-BEFORE-02-20261209.log). |
| 100k / 1m, 3× zoom, cold first frame after fix | **PASS** | 9.953 ms / 10.930 ms in first run; 9.286 ms / 9.713 ms in repeat. Both culling variants stayed below 16.7 ms. See [run 1](artifacts/GRAPHIFY-LABS-ZOOM3-100K-1M-AFTER-01-20261209.log) and [run 2](artifacts/GRAPHIFY-LABS-ZOOM3-100K-1M-AFTER-02-20261209.log). |
| Warm frame build after fix | **PASS** | Median 7.06–7.15 ms; P95 7.62–9.40 ms across the two 12-sample runs. CPU tessellation median ~0.64 ms. |
| Index cache deferral regression | **PASS** | `dense_chart_analysis_reuses_position_worker_index_without_ui_rebuild` verifies pending-worker deferral, no synchronous cache construction, and index availability after the worker is gone. |
| 100k tail proxy labels after deferred index | **PASS** | Two release runs, each with 20 steady frames, resolved the last entity label after worker completion. Median 7.16 / 7.30 ms, P95 8.63 / 8.78 ms, max 9.47 / 9.70 ms. The acceptance now waits for the actual tail label and checks the full revision-matched index; see [raw run](artifacts/GRAPHIFY-LABS-TOPOLOGY-LABELS-100K-20261209.log). |
| File → Open at 100k entities / 1m links | **PASS** | Two release runs loaded the 455,593,839-byte case in 1.675 / 1.779 s; maximum loading poll frames were 0.516 / 0.494 ms and first complete chart frames were 10.594 / 9.868 ms. See the [repeated run log](artifacts/GRAPHIFY-LABS-FILE-OPEN-100K-1M-20261209.log). |
| Pointer interaction at 100k entities / 1m links | **PASS** | Drag 8.919 ms; linked-record expansion completed in 94.429 ms with a 9.923 ms maximum progress frame; navigator pan gesture 16.485 ms; zoom 9.066 ms; selection press/release 7.970 / 8.738 ms. See [raw run](artifacts/GRAPHIFY-LABS-POINTER-100K-1M-20261209.log). Headless CPU only. |
| Single-neighbor expansion with 1m parallel records | **PASS** | Full history returned in 703.178 ms over 279 progress frames; maximum frame was 3.820 ms; all 1,000,000 records remain represented. See [raw run](artifacts/GRAPHIFY-LABS-PARALLEL-RECORDS-1M-20261209.log). |
| Full optimized release suite | **PASS** | 203 passed, 0 failed, 12 ignored; [full run log](artifacts/GRAPHIFY-LABS-FULL-RELEASE-20261209.log). |
| Spatial index for viewport refresh scans | **PROFILED — NO CHANGE INDICATED (2026-12-11)** | The 100k-entity / 1m-link zoom-refresh run reached 3× zoom with maximum frames at 12.362–13.049 ms and final geometry ready in 7.593–8.096 ms. These results stay within the measured frame budget, so the extra index is not justified by this workload. See the [transform-refresh profile](CHART-ZOOM-REFRESH-100K-1M-20261211.md); revisit if larger or real imported cases miss the frame budget. |

The production Analysis pane's tail-proxy label path was also rechecked at current source `6670d2a`: an injected eight-proxy analysis over a 100k-entity synthetic chart scrolled to the last proxy label, and three release runs stayed below 10.6 ms maximum frame build. See [current-head tail-proxy QA](TOPOLOGY-PROXY-LABELS-100K-20261211.md). This remains a synthetic entity-index/UI test, not real-corpus or native-display acceptance.

Exact benchmark command for each scale run:

```sh
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target ARCH_NOTEBOOK_CHART_RENDER_BENCH_ITERATIONS=12 ARCH_NOTEBOOK_CHART_RENDER_BENCH_WARMUPS=3 ARCH_NOTEBOOK_CHART_RENDER_BENCH_ZOOM=3 cargo test --release --locked --offline benchmark_headless_chart_ui_and_tessellation_cpu -- --ignored --nocapture --test-threads=1
```

The before measurements use baseline `d496e26`; the after measurements use the source patch recorded with this evidence. Results cover synthetic aggregate-only data and headless CPU frame construction, not GPU/compositor presentation or real Clinton content. The lower-iteration run with one warmup was discarded because asynchronous shape counts changed before steady state. Diagnostic records are preserved in the [before](artifacts/GRAPHIFY-LABS-ZOOM3-100K-1M-BEFORE-DIAGNOSTICS-20261209.jsonl) and [after](artifacts/GRAPHIFY-LABS-ZOOM3-100K-1M-AFTER-DIAGNOSTICS-20261209.jsonl) files.

The before runs exited 101 on the cold-frame assertion; after runs, the focused regressions, the full release suite, formatting, and whitespace checks exited 0. The fixture SHA-256 is `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`. Raw artifact digests are recorded in [the SHA-256 manifest](artifacts/GRAPHIFY-LABS-OPTIMIZATION-20261209-SHA256SUMS).

Source: Graphify-Labs [v0.9.128 release notes](https://github.com/Graphify-Labs/graphify/releases/tag/v0.9.128).

## Release-mode A/B and current pointer stress

The 100k-tail-proxy frame benchmark was also run with the optimized release profile. The old variant temporarily restored the original linear lookup for the first visible cross-group proxy row; the checked-in source was restored and verified byte-identical before final validation.

| Release variant | Median frame build | P95 | Max | Result |
| --- | ---: | ---: | ---: | --- |
| Old linear lookup | 12.117 ms | 14.076 ms | 14.206 ms | **PASS**, 20 samples |
| Cached UUID index | 8.014 ms | 9.315 ms | 9.315 ms | **PASS**, 20 samples |

The release median decreased 33.9% and P95 decreased 33.7% for this fixture. The candidate result is below the 16.7 ms CPU frame budget for all 20 measured frames. This is a headless CPU frame-build benchmark, not GPU/compositor acceptance.

The current release pointer stress test passed with 100,000 entities and 1,000,000 records: drag update 7.824 ms, maximum linked-row progress frame 10.735 ms (8 progress frames), navigator click pan 20.055 ms, zoom 9.459 ms, selection press/release 10.214/9.605 ms. The pan measurement includes both click press and release frames; per-frame average is about 10.03 ms. Existing opt-in diagnostics measured navigator CPU submission at 0.192 ms maximum. A repeat pointer run measured drag 8.584 ms and linked-row max frame 12.361 ms. Pan remains within frame budget per input frame, and no navigator bottleneck was found.

## High-zoom geometry refresh follow-up — 2026-12-15

The previously recommended high-zoom refresh profile showed a second full `entities` scan after paint-visible indices had already been collected. The worker now reuses those indices when building the dense overview. Against the full-scan output, the 100k/1m parity fixture matched visible entity count, marker contents, hit-test indices, and community centers exactly. Three optimized release runs at 3× zoom passed with 20-frame maxima of 2.838–3.369 ms and latest geometry ready in 15.469–18.700 ms. The single baseline observation on `85c0af6` took 34.990 ms; this is a promising 46.6%–55.8% reduction, but it is not a repeated matched A/B. See [visible overview candidate QA](VISIBLE-ENTITY-OVERVIEW-CANDIDATES-01-20261215.md). Native compositor/GPU presentation remains unmeasured.
