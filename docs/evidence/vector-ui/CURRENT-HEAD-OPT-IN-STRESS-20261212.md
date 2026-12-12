# Current-head opt-in UI stress checks — 2026-12-12

## Task and source

- **Task / owner:** Large-scale Q/A and UI/UX stress verification; implementation session.
- **Repository / branch:** `arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source commit:** `764485d04d600c90b4656bcb4c0098813a739114`.
- **Environment:** Linux headless egui tests, optimized Rust release profile, offline locked dependencies. Build/test outputs are under `/tmp/arch-notebook-target`.
- **Scope:** Opt-in cancellation, GraphML UI import, and graph-topology worker stress tests. Fixtures are synthetic; they do not contain Clinton corpus content.

## Commands and results

Each command exited 0; each ran one ignored test and passed.

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline \
  file_menu_cancels_100k_entity_1m_link_case_load -- --ignored --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline \
  graphml_import_applies_100k_items_without_blocking_the_ui -- --ignored --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline \
  million_link_topology_analysis_runs_in_worker_and_renders_bounded_map -- --ignored --nocapture
```

| Check | Measured behavior | Result |
| --- | --- | --- |
| Cancel 100k-entity / 1m-link case open | 455,593,839-byte case; cancellation requested at 0 ms precision; reader observed cancellation at worker stage 3; existing case retained; immediate replacement case loaded with 8 entities / 8 links | **PASS** |
| GraphML UI import | 5,066,856-byte input; 10,000 entities / 90,000 links; 5,898 ms elapsed; 2,405 UI frames; maximum frame 7.568 ms | **PASS** |
| Topology worker and bounded map | 100,000 reachable entities / 1,000,000 links; worker elapsed 4,240.564 ms; topology poll max 3.369 ms; complete frame max 8.125 ms; map sampled to 48 groups / 48 interactions | **PASS** |

The default optimized suite was also run at this source commit:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline
```

**Exit code 0 — 209 passed, 0 failed, 17 ignored**, finished in 15.16 seconds. Ignored tests are not counted as passing in this suite; the three above were invoked separately.

Two additional 500k-row cancellation/recovery tests were run separately and each exited 0:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline \
  desktop_delimited_import_cancel_keeps_large_case_unchanged -- --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline \
  desktop_delimited_inspection_cancel_clears_stale_preview_on_large_csv -- --nocapture
```

**PASS:** canceling the 500,000-row desktop import preserved the active chart; canceling 500,000-row inspection cleared the stale preview. Both fixtures were temporary synthetic CSVs and removed by their test cleanup.

## Large malformed case-open failure recovery

An additional opt-in Rust regression test now creates a 67,108,912-byte JSON file with a 64 MiB string followed by invalid trailing data, then opens it through the production background case loader. It verifies visible `Opening case` feedback while the worker is active, a maximum headless UI frame below the 16.7 ms budget, a reported `LOAD FAILED`, and preservation of the active case title, entity/link counts, and path.

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline \
  large_malformed_case_load_keeps_active_case_and_ui_responsive -- --ignored --nocapture
```

**PASS — exit code 0:** the end-to-end File → Open flow completed the late parse failure in 161 ms, across 71 UI frames, with a maximum frame duration of 3,651,879 ns; the active case was preserved. The first draft invoked the loader method directly and looked for a status-bar string, while the UI correctly displays a centered `Opening case` overlay. The test now selects the malformed file through the File menu and verifies the actual overlay; the initial failure was a test expectation mismatch, not a product defect.

After the File → Open test flow was finalized, the complete optimized release suite was rerun: **209 passed, 0 failed, 18 ignored**, exit code 0, finished in 16.07 seconds. The new large malformed-file test is counted among ignored cases in the default suite and was run separately as shown above.

## Large-chart pointer and million-record analyst actions

These opt-in tests exercise pointer pan, wheel zoom, selection, high-zoom geometry refresh, and expansion of a selected neighbor backed by one million parallel records. Each command exited 0.

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline \
  large_chart_pointer_pan_zoom_and_selection_remain_responsive -- --ignored --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline \
  large_chart_zoom_refresh_frames_remain_responsive -- --ignored --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline \
  one_million_parallel_records_expand_without_blocking_ui -- --ignored --nocapture
```

| Action | Result |
| --- | --- |
| Pointer pan / zoom / selection on 100k entities and 1m links | **PASS:** measured frames 3.592–6.129 ms; moving one entity took 3.032 ms; selection completed and zoom remained anchored to the pointer. |
| 20-step zoom refresh at 100k/1m | **PASS:** maximum zoom update 6.819 ms; 95th percentile 6.557 ms; latest geometry ready in 11.003 ms at zoom 3.0. |
| Expand one neighbor with 1m parallel records | **PASS, repeated three times:** expansion 987–1,610 ms over 234–278 progress frames; maximum progress frame 5.218, 15.859, and 8.739 ms. The 15.859 ms sample is close to the 16.7 ms frame budget; all three runs remained under budget. |

These are generated graph fixtures and headless CPU frame measurements. They do not measure physical input latency, display compositing, or GPU rendering.

## Dense relationship menus and topology-panel tail access

The menu benchmarks used the existing `/tmp/arch-notebook-qa-40k-400k-varied.case.json` fixture. Its verified aggregate shape was 40,000 entities, 400,000 links, and 100 distinct record labels; the UI contributes five default relationship types, so the expected menu total is 105 options.

```sh
ARCH_NOTEBOOK_RELATIONSHIP_FILTER_STRESS_CASE=/tmp/arch-notebook-qa-40k-400k-varied.case.json \
  CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline \
  benchmark_dense_relationship_filter_opening_latency -- --ignored --nocapture
ARCH_NOTEBOOK_RELATIONSHIP_FILTER_STRESS_CASE=/tmp/arch-notebook-qa-40k-400k-varied.case.json \
  CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline \
  benchmark_dense_link_creation_menu_opening_latency -- --ignored --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline \
  topology_analysis_panel_resolves_tail_proxy_labels_at_scale -- --ignored --nocapture
```

Each command exited 0:

- **Relationship filter:** 105 options prepared over 98 frames; preparation indicator appeared; maximum combined app-update/tessellation frame was **10.737 ms** (16.667 ms target).
- **Link creation menu:** 40,000 entity options and 105 relationship types prepared over 196 frames; preparation indicator appeared; maximum combined frame was **12.939 ms**.
- **Topology panel:** reached all 8 proxy labels at the tail of a 100,000-entity index; 20 warmed frame samples had **2.752 ms median**, **4.527 ms max**, and **4.229 ms p95**.

The first menu attempt used the generic `dense` fixture (16 distinct labels), which did not meet the benchmark's 105-option fixture contract and failed its fixture-shape assertion before measuring the menu. It was rerun successfully with the verified varied 40k/400k fixture above; this was test-input correction, not a product failure.

## Boundaries

- Headless UI frame timings do not measure a native GPU, display compositor, or physical pointer interaction.
- GraphML and topology fixtures are synthetic. Current mailbox corpus ingestion and Clinton-content Qwen/GPU analysis remain unverified because the mailbox inputs are not available in this session.
- No implementation changes were needed from these checks. The source and active case were not modified by the tests.
