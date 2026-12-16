# Million-link topology UI acceptance — 2026-12-16

**Task / owner:** Large-scale topology analysis and graph rendering acceptance / Codex  
**Source commit:** `e464c2e8e9365a982179370106d7579cfa307faf`  
**Scope:** Exercise the production worker, frame polling, bounded contact-map rendering, disclosure, and full virtualized group index on a generated 100k-entity / 1m-link case.

## Acceptance evidence

Command:

```text
ARCH_NOTEBOOK_TOPOLOGY_100K_1M_FRAME_BUDGET=1 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::million_link_topology_analysis_runs_in_worker_and_renders_bounded_map -- --ignored --exact --nocapture --test-threads=1
```

**Result: PASS**, exit 0; 1 passed, 0 failed. The test ran with the explicit 16.7 ms launch, poll, and complete-frame gates enabled.

| Metric | Result |
|---|---:|
| Reachable entities | 100,000 |
| Contact groups in full index | 88,959 |
| Cross-group interactions | 866,169 |
| Ranked proxies | 100,000 |
| Groups / interactions drawn in bounded map | 48 / 48 |
| Topology worker completion | 3,642.261 ms |
| Maximum topology polling slice | 3.605 ms |
| Maximum complete frame including tessellation | 12.648 ms |
| Launch frame | 0.035 ms |

The 48-item map is a disclosed nearest-hop preview. The UI reports how many groups, contacts, and records it omits, and the full group list remains virtualized and reachable. The test scrolls to the sampled map, cross-group proxy section, and top-ranked proxy. It also confirms all 100,000 reachable entities, all 866,169 contact interactions, and the full cross-group record accounting remain in the analysis result.

This is a synthetic, headless release-mode CPU test. It demonstrates responsiveness and data retention, not native pointer/GPU behavior or readability of the map at analyst workstation scale. It does not use the Clinton corpus. Review the sample policy with the actual corpus and a native rendering pass before treating the topology view as analyst-accepted.

## Source identity

`src/main.rs` SHA-256: `b7143a2f96bbee91883fa62267fac08c40b2fb0e465605c94de5694cbb653b61`  
Optimized test executable SHA-256: `04714dd03fc005c9177b8c1da114eb9dd76ce342750ce2fe03bfcd8a81c2877e`

## Handoff

- **Result:** Headless 100k/1m topology worker and UI frame-budget acceptance **PASS**.
- **Not covered:** Clinton-corpus Qwen analysis, mounted-share source validation, native visual and GPU acceptance, and whether 48-map-item sampling is sufficient for analyst workflows.
- **Next action:** Re-run this evidence against the Clinton case, inspect the map and virtualized index in the native UI, and tune sampling based on preserved silo/proxy groups rather than nearest-hop proximity alone.
