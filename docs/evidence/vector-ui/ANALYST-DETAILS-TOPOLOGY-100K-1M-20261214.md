# Analyst topology and detail panels at scale

- **Task / owner:** Large-scale graph Q/A and UI/UX acceptance / Codex verification session
- **Source:** `d70ba627b12d4fb61a0a65232f4f28ed1c1369e0` on `codex/ui-00-chart-nested-conditions`
- **Profile:** optimized release; headless UI and CPU measurements
- **Fixtures:** generated synthetic graphs, no Clinton mailbox content

## Production proximity topology worker

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::million_link_topology_analysis_runs_in_worker_and_renders_bounded_map -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed. On 100,000 entities / 1,000,000 links, the worker completed in 3,717.592 ms. It reached all entities, produced 88,959 contact groups, 866,169 group interactions, and 100,000 proxies, then sampled the rendered map to 48 groups and 48 interactions. Launch frame: 0.025 ms; maximum topology poll: 3.975 ms; maximum complete frame: 4.984 ms.

## Connections overview and pair-record interaction

Command, run twice:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::connections_overview_virtualizes_pairs_and_opens_pair_records -- --exact --nocapture --test-threads=1
```

Both runs **PASS**, exit 0; 1 passed each. The 10,000-entity / 1,000,000-record / 5,000-distinct-pair overview builds only 18 visible pair actions, loads pair details, filters to one relationship record, and restores the cached overview after clearing the search.

| Measure | Run 1 | Run 2 |
|---|---:|---:|
| First overview frame | 14.103 ms | 11.901 ms |
| First ready frame | 10.301 ms | 6.975 ms |
| Warm cached median | 5.000 ms | 4.856 ms |

All measured frames remained under the 16.7 ms target. The first run was closer to the limit, so both repetitions are retained rather than presenting only the faster sample.

## Selected hub and paged neighbors

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::selected_hub_panel_handles_hundred_thousand_records_and_pages_all_neighbors -- --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed. With 10,000 entities, 100,000 records, and 9,999 unique neighbors, the selected-hub first frame took 11.654 ms. Expanding and paging neighbors took 199.963 ms over 66 progress frames; the maximum progress frame was 4.588 ms. The cached frame median was 0.547 ms.

## Proxy labels at scale

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::topology_analysis_panel_resolves_tail_proxy_labels_at_scale -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed. The 100,000-entity panel exposed all eight tail proxy labels. Across 20 frames at 1,440 × 1,600, maximum frame-build time was 0.582 ms, median 0.452 ms.

These results validate optimized headless rendering and analyst interactions. Native GPU/compositor performance, pointer interaction in the deployed desktop, and the real Clinton corpus remain unverified.
