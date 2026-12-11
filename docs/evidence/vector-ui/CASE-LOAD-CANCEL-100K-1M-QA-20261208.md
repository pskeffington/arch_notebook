# Large case-load cancellation QA — 2026-12-08

## Handoff

- **Task / owner:** Stress the File → Open cancel path and stop abandoned background work without slowing successful loads; Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline:** `f75c31b916df2732bfbb9e11ae1d54f5ad69b318`.
- **Workload:** Generated fictional case, 100,000 entities, 1,000,000 relationships, 455,593,839 bytes; fixture SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`.

## Finding and change

Canceling File → Open previously discarded the result receiver but left the worker reading, parsing, normalizing, and serializing the entire case. The loader now reads through a cancellation-aware `Read` wrapper. It checks the token between buffered file reads, and checks again after reading, parsing, and path normalization. On cancellation, it exits without sending or applying a result; the active case and path remain intact. The original input text is retained for the existing disk-synchronization behavior. JSON parsing continues to use the optimized string-slice path after the read completes.

## Acceptance

| Gate | Result | Evidence |
| --- | --- | --- |
| Cancel File → Open at 100k / 1m | **PASS** | `file_menu_cancels_100k_entity_1m_link_case_load` — 1 passed. Cancellation was observed by the worker in under 1 ms (logged as 0 by the integer-millisecond timer); progress reached the canceled terminal stage. The previous case, entity/link counts, path, and cancellation message remained intact. |
| Successful File → Open at 100k / 1m | **PASS** | `file_menu_opens_and_renders_100k_entity_1m_link_case` — 1 passed. Load 2,338 ms; 445 loading updates; maximum loading update 0.704 ms; first canvas update 9.833 ms; first complete frame 10.157 ms. The test enforces a <16.7 ms bound on each loading update and the first complete frame. |
| Full optimized Rust suite | **PASS** | 202 passed, 0 failed, 10 ignored. The added cancellation stress is opt-in; real Clinton case-specific tests remain ignored without the case file. |
| Formatting and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check` exited 0. |
| Locked offline check | **PASS** | `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` exited 0 (7.63 s). |
| Debug build | **PASS** | `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --locked --offline` exited 0 (2m16s). |
| Production release build | **PASS** | `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline` exited 0 (3m25s). |
| Native display / GPU / real Clinton case | **OPEN** | The native app launch still fails with `WaylandError(Connection(NoCompositor))`; no processed Clinton case is present in the workspace or mounted Research share. Headless synthetic results do not prove these gates. |

## Reproduction and artifacts

- Cancel stress: `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline file_menu_cancels_100k_entity_1m_link_case_load -- --ignored --nocapture --test-threads=1`.
- Successful open stress: `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline file_menu_opens_and_renders_100k_entity_1m_link_case -- --ignored --nocapture --test-threads=1`.
- Full suite: `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1`.
- Raw cancel output: [FILE-OPEN-CANCEL-100K-1M-20261208.log](artifacts/FILE-OPEN-CANCEL-100K-1M-20261208.log).
- Raw successful-open output: [FILE-OPEN-100K-1M-BUFFERED-READER-20261208.log](artifacts/FILE-OPEN-100K-1M-BUFFERED-READER-20261208.log).
- Full suite: [FILE-OPEN-CANCEL-FULL-RELEASE-20261208.log](artifacts/FILE-OPEN-CANCEL-FULL-RELEASE-20261208.log).
- Locked offline check: [FILE-OPEN-CANCEL-CHECK-20261208.log](artifacts/FILE-OPEN-CANCEL-CHECK-20261208.log).
- Debug build: [FILE-OPEN-CANCEL-DEBUG-BUILD-20261208.log](artifacts/FILE-OPEN-CANCEL-DEBUG-BUILD-20261208.log).
- Release build: [FILE-OPEN-CANCEL-RELEASE-BUILD-20261208.log](artifacts/FILE-OPEN-CANCEL-RELEASE-BUILD-20261208.log).
- SHA-256: cancel log `40135c66f31d3924f8751a5abaa2377b39cd05be060a7c6ff195b6ad1a39622d`; successful-open log `4ce0a32a8eb4d582093ac3e08324040b622006a5a6c679000bc7db3b8531428c`; suite log `ae2957f3fe4cc9956ae1a12e5c86d17a63095f1c5fcc08b01b385c8dc3df67f0`; build log `4efcd16b1bae99f91c1ff1b81efbc3fb0b0c43fa7c068fa208c9bd5b5a0e541f`.
- Check log `3603920ec2cae8dbda422ede1f0126934554813f947ceb011de6d0b1d9471b10`; debug-build log `14f63f67d067f35a7317ad732035d7db58025223c7d0ce3353cfe0dcbb02401f`.
- Built executable SHA-256: `bf961440e28d2c9c54094501df4f8cdeb5351b57d882d764af1f1436f28fa262` at `/tmp/arch-notebook-target/release/arch-notebook`.
- Debug executable SHA-256: `b6feed0f897c0ef9c8fd7e0c8d1e0b07b6742837311d53b4c38255d69c998253` at `/tmp/arch-notebook-target/debug/arch-notebook`.

## Limits

Headless UI input and CPU timing do not establish native window input, GPU rendering, compositor presentation, or real-corpus behavior. The [exact-head File → Open record](FILE-OPEN-MILLION-EXACT-HEAD-01-20261207.md) tracks those remaining gates.

## Current-head replacement-load recheck — 2026-12-11

- **Source baseline:** `17484892710d74247b6b977bad4b6b9faa378993`.
- **Finding exercised:** the earlier stress canceled the million-record worker and verified that the current case stayed intact, but did not start a new load until the canceled worker had exited. This recheck starts a valid replacement load immediately after cancellation, before waiting for the old worker's cancellation checkpoint.
- **Result:** PASS, two optimized repetitions. The generated 455,593,839-byte, 100k-entity/1m-link case reached cancellation stage 3; the replacement load ran concurrently with worker wind-down and loaded eight entities plus eight links. The active case and path remained unchanged at cancellation, then changed to the replacement case after its load completed.
- **Focused command:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline file_menu_cancels_100k_entity_1m_link_case_load -- --ignored --nocapture --test-threads=1`, exit 0 on each run.
- **Full optimized suite:** PASS, 205 passed, 0 failed, 12 ignored, exit 0. See [full-suite raw log](artifacts/FILE-OPEN-CANCEL-REPLACEMENT-FULL-RELEASE-20261211.log).
- **Formatting and whitespace:** PASS, `cargo fmt --all -- --check` and `git diff --check` exit 0.
- **Focused logs:** [run 1](artifacts/FILE-OPEN-CANCEL-REPLACEMENT-100K-1M-20261211.log), [run 2](artifacts/FILE-OPEN-CANCEL-REPLACEMENT-100K-1M-20261211-REPEAT.log).
- **SHA-256:** run 1 `926d25a41553de01f7810f6d32ae24824149a20515b35a1be8b632fa709d419d`; run 2 `96cca04645afac519dcd970b9f859b37deddf0609300c246227606e856a4d867`; full suite `3ce9c679834b324ecca5078a3f2a358c3f4e8d89d972a20048f29095afc5ac55`.

This is synthetic headless behavior. It does not establish native window interaction, GPU/compositor presentation, or real-corpus behavior.
