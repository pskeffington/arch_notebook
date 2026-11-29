# PROXIMITY-MAP-CLINTON-SCALE-02 — synthetic stress and real-corpus verification

## Handoff

- **Task / owner:** Verify and continuously test contact-group condensation at Clinton-scale graph size; implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Product source:** `5cbb1a9d65441feb9d3f5edc04e77fcf4060cff5`; the new change is test-only in `src/proximity.rs`.
- **Real case:** retained local Clinton case, SHA-256 `6143c16d3f66964991f80184d6e2a4d165553bf9443ac3cb6bfbeea930fa255b`; no names or identifiers are written to this report.
- **Release binary:** optimized build SHA-256 `819dd79ea6cc1da1ed5b26066273e6d2a4ff77a007474e09a8b2510710f8add2`.

## Synthetic Clinton-scale scenario

A deterministic, non-ignored Rust test now constructs a fictional graph with 2,813 entities, 6,173 relationship records, 2,128 reachable entities, 685 isolates, 577 same-hop groups over 10 hop columns, 64 direct origin group contacts, and repeated parallel records. It verifies that:

- the overview samples 48 groups while spanning the hop columns;
- omitted groups and contacts stay in the complete interaction index;
- proxy summaries separately count distinct groups, distinct counterpart entities, and relationship records (the synthetic origin reports 64 groups, 256 counterpart entities, and 512 records);
- parallel records increase record counts without inflating distinct endpoint-pair counts.

## Retained Clinton case

The real corpus tests passed against 2,813 entities and 6,173 records. The selected origin reaches 2,128 entities across 9 shortest-path layers (10 displayed columns including the origin). The map samples 48 groups and 47 contact pairs, representing 1,315 relationship records while retaining the complete virtualized interaction index. Deterministic group ordering reduced crossings from 23 to 3. The 1440×1600 headless production chart frame rendered successfully.

The frame timing is diagnostic only, not a speedup claim: twenty measured samples with the map displayed averaged 279.6 ms frame-build time and 124.1 ms CPU tessellation; without the map they averaged 275.4 ms and 123.5 ms. GPU, compositor, presentation, input-to-display latency, and FPS are outside this measurement. Native pointer review and IBM visual parity remain open.

## Acceptance

| Gate | Result | Evidence |
| --- | --- | --- |
| Deterministic synthetic Clinton-scale test | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline clinton_scale_synthetic_hubs_and_parallel_records_condense_into_bounded_map`; exit 0. |
| Full Rust suite | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`; 113 passed, 0 failed, 3 ignored. |
| Locked offline check and optimized release build | PASS | Both commands exited 0. Release SHA-256 is recorded above. |
| Retained Clinton sampling and production UI render | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target ARCH_NOTEBOOK_CLINTON_CASE_PATH=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json cargo test --locked --offline clinton_case_topology -- --ignored --nocapture --test-threads=1`; 2 passed, exit 0, 64.67 seconds. |
| Native real-case screenshot/input review | NOT TESTED | Real email content is not included in Git; the current process cannot reliably send native input. |
