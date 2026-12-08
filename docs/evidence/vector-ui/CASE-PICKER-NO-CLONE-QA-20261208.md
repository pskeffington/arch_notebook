# Case-picker render allocation QA — 2026-12-08

## Handoff

- **Task / owner:** Reduce repeated work while the File → Open case picker is rendered; Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline:** `afc42afa73513369fafd51a30673eb65bba7792d`.
- **Scope:** `src/main.rs`, README progress summary, and this acceptance record.

## Finding and change

Each picker frame cloned `case_open_entries`, a vector that can contain up to 2,000 `(PathBuf, is_directory)` rows. That copied every path and allocated a second vector just to iterate the rows during UI rendering. The picker now borrows the existing entry vector for iteration, avoiding that per-frame deep copy.

## Acceptance

| Gate | Result | Evidence |
| --- | --- | --- |
| Picker regression coverage | **PASS** | `case_picker_` filter: 6 passed, 0 failed, covering large-folder stable bounds, worker scan, stale-result/cancel behavior, and compact recovery/overflow. |
| Locked offline compile check | **PASS** | `cargo check --locked --offline`: exit 0. |
| Full Rust test suite | **PASS** | `cargo test --locked --offline -- --test-threads=1`: 202 passed, 0 failed, 10 ignored; exit 0, 170.43 seconds. |
| Optimized File → Open at 100k / 1m | **PASS** | `file_menu_opens_and_renders_100k_entity_1m_link_case`: generated 455,593,839-byte fixture; load 2,110 ms; 402 loading updates; maximum loading update 0.562 ms; first complete frame 11.311 ms; all measured frames within 16.7 ms. |
| Optimized cancellation at 100k / 1m | **PASS** | `file_menu_cancels_100k_entity_1m_link_case_load`: 1 passed; cancellation was observed at a read boundary (logged as 0 ms by integer timer); progress reached canceled stage. |
| Formatting and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check`: exit 0. |

## Reproduction

```sh
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target \
  cargo test --locked --offline case_picker_ -- --nocapture
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target \
  cargo test --locked --offline -- --test-threads=1
```

Focused output: [CASE-PICKER-NO-CLONE-FOCUSED-20261208.log](artifacts/CASE-PICKER-NO-CLONE-FOCUSED-20261208.log). Full output: [CASE-PICKER-NO-CLONE-FULL-TESTS-20261208.log](artifacts/CASE-PICKER-NO-CLONE-FULL-TESTS-20261208.log).
Optimized open: [CASE-PICKER-NO-CLONE-100K-1M-OPEN-20261208.log](artifacts/CASE-PICKER-NO-CLONE-100K-1M-OPEN-20261208.log). Optimized cancellation: [CASE-PICKER-NO-CLONE-100K-1M-CANCEL-20261208.log](artifacts/CASE-PICKER-NO-CLONE-100K-1M-CANCEL-20261208.log).

Artifact SHA-256: focused output `37197d56a7ab7801225b943ddbb2edb6d00a8e5f61b764fa8b1951df21caa154`; full suite `8c20ec0c96e6fc492b668846a1da08a78baf4c20d1b1ea1e1ef7dc7c97c45edd`.
Large open output `6f541b621db34f7e7f9cc99efb44f6852eb50195f577b6ca18a17351717a346c`; cancellation output `4acebecb18bfe7abc594c57ae51fb94b2611aec81c39d0d534f731058489f5bb`.

## Limits

This change removes the source-level vector/path clone; no before/after rendering benchmark was run. Headless tests do not establish native GPU/compositor presentation. Native desktop and real Clinton-corpus acceptance remain open.
