# Production graph hierarchy and hub-skew scale run

- **Task / owner:** Large-scale graph Q/A and UI/UX stress / Codex implementation session
- **Source:** `0053c613abf7210eb28164d224671a271cbcd2ae` on `codex/ui-00-chart-nested-conditions`
- **Input:** generated Rust fixtures; no Clinton mailbox content or external data
- **Profile:** optimized release, offline, one Cargo build job

## Production hierarchy and parent focus

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed. The actual production worker handled 100,000 entities and 1,000,000 relationships, yielding 50,000 base communities and 8 parent communities. The parent quotient retained all 100,000 entities and 100,000 proxy counts in 8 nodes / 19 ties. The clicked parent drilled into 4,938 communities / 9,876 entities, with 36,394 focus ties, 43,460 endpoint pairs and records.

| Measure | Result |
|---|---:|
| Community-analysis elapsed time | 12.792 s |
| Cold quotient UI frame | 9.844 ms (<16.7 ms gate) |
| Warm quotient UI frame | 3.593 ms (<16.7 ms gate) |
| Exact full-case dirty fingerprint | 1,572.121 ms |
| Cached dirty-state hint | 0.250 μs |
| Peak RSS after worker | 1,212,376 KiB (~1.16 GiB) |

The dirty-fingerprint measurement is a synchronous exact check, not the quotient frame; it is retained as a scale risk because a caller that invokes it on a large case can pause interaction. The test also verifies the cached dirty hint independently. The checked `request_case_action` path short-circuits to a scale confirmation for cases with at least 10,000 entities or 100,000 links.

## Hub-skew and repeated-record topology

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::hub_skew_and_parallel_records_preserve_structural_topology_at_scale -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed. A second 100,000-entity / 1,000,000-record graph contained 100 hubs, 100,000 unique pairs and 900,000 repeated records. Analysis retained 100 base communities, ranked all 100 hubs as proxies and articulation entities, and rendered a 100-node / 100-edge quotient while conserving all entities.

| Measure | Result |
|---|---:|
| Cold graph frame | 10.387 ms (<16.7 ms gate) |
| Warm graph frame | 3.572 ms (<16.7 ms gate) |
| Analysis elapsed time | 1.188 s |
| Peak RSS after analysis | 764,736 KiB (~747 MiB) |

One initial invocation used the wrong test name and matched zero tests; it was not counted as verification. The correctly named exact test above passed.

These are optimized headless CPU results. They do not establish native compositor/GPU timing, native pointer interaction, Clinton-corpus behavior, or mailbox Qwen/GPU processing.


## Screen modularity follow-up — 2026-12-17

**Source baseline:** `a0f20fa9f8fb8116d597ba396e81bb51201b7937` on `codex/ui-00-chart-nested-conditions`.

The current debug build reran the hub-skew fixture after screen-partition modularity was added. It verifies a difficult data shape: 100,000 entities, 1,000,000 records, 100,000 unique endpoint pairs, and 900,000 repeated records on one pair. The quotient retains 100 communities, 100 hubs as proxies and articulation entities, and 100 visible quotient nodes / 100 edges. Accounting assigns 99,900 unique pairs and 999,900 records inside hierarchy groups, with 100 pairs and 100 records on visible quotient edges.

The production chart reports `SCREEN Q +0.989 · ΔQ +0.000 · 100/100`. With one screen node per selected hierarchy vertex, the folded partition matches its singleton baseline. Directional arc summaries are available, so this result does not use `PAIR EST.`.

| Measure | Current debug result |
|---|---:|
| Community analysis plus render test elapsed | 14.780 s |
| Cold graph frame | 47.197 ms |
| Maximum warmed graph frame | 21.033 ms |
| Peak RSS after worker | 811,164 KiB |
| Test result | 1 passed / 0 failed |

Command:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::hub_skew_and_parallel_records_preserve_structural_topology_at_scale -- --ignored --exact --nocapture --test-threads=1
```

The command exited 0 in 59.26 s. Debug frame measurements are diagnostic only and are not compared with the release frame budget. The prior optimized figures above were measured on earlier source and are not a current screen-Q performance claim. The full debug suite was not rerun during this follow-up; the new scale regression and other focused checks passed separately.
