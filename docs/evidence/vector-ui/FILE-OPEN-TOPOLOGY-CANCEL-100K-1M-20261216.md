# Current-source File → topology and cancellation stress — 2026-12-16

**Task / owner:** large-scale graph UI and recovery QA / Codex orchestrator  
**Branch / source commit:** `codex/ui-00-chart-nested-conditions` / `5f33c51630dcefd7794c415c3753d41845e7485f`  
**Scope:** current-source release test binary; generated 100,000-entity / 1,000,000-link File → Open, production community analysis, topology render, and cancellation followed by replacement-case open.

## Build provenance

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline --no-run
```

**PASS**, exit code 0; release test executable:
`/tmp/arch-notebook-target/release/build/arch-notebook/61d7f5861b49ab99/out/arch_notebook-61d7f5861b49ab99`

SHA-256: `b9616f19fb09998591165179cab2fe3cd592276ec272be11c6e81b111ecf4a03`

## Successful open and topology render

Command:

```sh
/tmp/arch-notebook-target/release/build/arch-notebook/61d7f5861b49ab99/out/arch_notebook-61d7f5861b49ab99 --ignored --exact --nocapture --test-threads=1 tests::file_menu_opens_and_renders_100k_entity_1m_link_case
```

**PASS**, exit code 0; 1 passed, 0 failed, 0 ignored; 21.68 seconds. The test generated a 455,593,839-byte fixture with SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`.

```text
FILE_OPEN_MILLION width=1000 height=650 bytes=455593839 sha256=e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97 entities=100000 links=1000000 load_ms=17556 loading_frame_ms=0 loading_ui_frames=597 max_loading_ui_frame_ns=577767 first_canvas_ns=1569151 geometry_wait_ms=26 first_complete_frame_ns=2609701 community_analysis_ms=14462 hierarchy_levels=2 base_communities=50000 topology_frame_ms=1.504
```

The File menu loaded all entities and links, showed 597 loading updates with a maximum update of 0.578 ms, ran production community analysis into 50,000 base communities and 2 hierarchy levels, and rendered the topology graph. The first complete overview (2.610 ms) and topology frame (1.504 ms) met the test's 16.7 ms budget.

## Cancellation and recovery

Command:

```sh
/tmp/arch-notebook-target/release/build/arch-notebook/61d7f5861b49ab99/out/arch_notebook-61d7f5861b49ab99 --ignored --exact --nocapture --test-threads=1 tests::file_menu_cancels_100k_entity_1m_link_case_load
```

**PASS**, exit code 0; 1 passed, 0 failed, 0 ignored; 1.80 seconds.

```text
FILE_OPEN_CANCEL_MILLION bytes=455593839 entities=100000 links=1000000 cancellation_ms=0 worker_stage=3 replacement_load=success replacement_entities=8 replacement_links=8
```

The interrupted million-link load was cancelled and the replacement case loaded with all 8 entities and 8 links.

## Large malformed-input failure

Command:

```sh
/tmp/arch-notebook-target/release/build/arch-notebook/61d7f5861b49ab99/out/arch_notebook-61d7f5861b49ab99 --ignored --exact --nocapture --test-threads=1 tests::large_malformed_case_load_keeps_active_case_and_ui_responsive
```

**PASS**, exit code 0; 1 passed, 0 failed, 0 ignored; 0.25 seconds.

```text
CASE_OPEN_MALFORMED_LARGE bytes=67108912 payload_bytes=67108864 elapsed_ms=118 ui_frames=51 max_ui_frame_ns=922573 case_preserved=true
```

The 64 MiB JSON string followed by invalid trailing data triggered a late parse failure. The active case remained intact while the app rendered 51 UI frames; the slowest measured frame was 0.923 ms.

Both checks use generated data and headless UI frames. They do not validate the absent real Clinton corpus, native pointer interaction, or GPU/compositor rendering. The large fixture is test-owned and its temporary directory is removed by the test cleanup guard.
