# Current-source File → topology and recovery stress — 2026-12-16

**Task / owner:** Large-scale graph UI and recovery QA / Codex
**Branch / source commit:** `codex/ui-00-chart-nested-conditions` / `270c174c0b85603f59e8a49084853e4bce56dc5d`
**Scope:** Release-profile tests for generated 100,000-entity / 1,000,000-link File → Open, production community analysis, topology render, cancellation/replacement, and malformed-input recovery.

## Build provenance

Release profile: `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1`; target directory `/tmp/arch-notebook-target`.

Test executable:
`/tmp/arch-notebook-target/release/build/arch-notebook/61d7f5861b49ab99/out/arch_notebook-61d7f5861b49ab99`

SHA-256: `a50d916b268bba80ab000a1171bbbf43c49503670c56e41f8ea468ac54bdeec0`

## Successful open and topology render

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::file_menu_opens_and_renders_100k_entity_1m_link_case -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit code 0; 1 passed. Generated case: 455,593,839 bytes, SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`.

```text
FILE_OPEN_MILLION width=1000 height=650 bytes=455593839 sha256=e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97 entities=100000 links=1000000 load_ms=18364 loading_frame_ms=0 loading_ui_frames=638 max_loading_ui_frame_ns=574353 first_canvas_ns=1436489 geometry_wait_ms=32 first_complete_frame_ns=4918636 community_analysis_ms=15047 hierarchy_levels=2 base_communities=50000 topology_frame_ms=1.908
```

Loading took 18.364 seconds across 638 updates; the slowest loading UI update was 0.574 ms. Production analysis created 50,000 base communities and 2 hierarchy levels. The first complete chart frame was 4.919 ms and the topology frame was 1.908 ms.

## Cancellation and recovery

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::file_menu_cancels_100k_entity_1m_link_case_load -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit code 0; 1 passed.

```text
FILE_OPEN_CANCEL_MILLION bytes=455593839 entities=100000 links=1000000 cancellation_ms=0 worker_stage=3 replacement_load=success replacement_entities=8 replacement_links=8
```

The interrupted million-link load was cancelled and the replacement case loaded with all 8 entities and 8 links.

## Large malformed-input failure

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::large_malformed_case_load_keeps_active_case_and_ui_responsive -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit code 0; 1 passed.

```text
CASE_OPEN_MALFORMED_LARGE bytes=67108912 payload_bytes=67108864 elapsed_ms=61 ui_frames=28 max_ui_frame_ns=1088720 case_preserved=true
```

The 64 MiB JSON payload followed by invalid trailing data triggered a late parse failure. The active case remained intact while the app rendered 28 UI frames; the slowest measured frame was 1.089 ms.

These are generated-data, headless UI checks. They do not validate the absent real Clinton corpus, native pointer interaction, or GPU/compositor rendering. Test-owned temporary files are removed by test cleanup.

## Current source recheck

On 2026-12-16, the three opt-in gates above were rerun against current Rust source commit `70ac65370b7f65a5f7ee90d2f9c9c2352a3abdc2`; later branch commits changed documentation only. The release test executable SHA-256 was `a50d916b268bba80ab000a1171bbbf43c49503670c56e41f8ea468ac54bdeec0`.

The file-open test passed (exit 0, 1 passed):

```text
FILE_OPEN_MILLION width=1000 height=650 bytes=455593839 sha256=e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97 entities=100000 links=1000000 load_ms=18401 loading_frame_ms=0 loading_ui_frames=623 max_loading_ui_frame_ns=838088 first_canvas_ns=1451606 geometry_wait_ms=26 first_complete_frame_ns=3587322 community_analysis_ms=15168 hierarchy_levels=2 base_communities=50000 topology_frame_ms=1.653
```

The cancellation test passed (exit 0, 1 passed):

```text
FILE_OPEN_CANCEL_MILLION bytes=455593839 entities=100000 links=1000000 cancellation_ms=0 worker_stage=3 replacement_load=success replacement_entities=8 replacement_links=8
```

The large malformed-input test passed (exit 0, 1 passed):

```text
CASE_OPEN_MALFORMED_LARGE bytes=67108912 payload_bytes=67108864 elapsed_ms=66 ui_frames=30 max_ui_frame_ns=1015863 case_preserved=true
```

All three outcomes passed. They are synthetic, headless release-profile checks; the named Clinton case and native desktop/GPU rendering remain unverified.
