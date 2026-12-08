# Case-picker stable large-folder listing QA — 2026-12-08

## Handoff

- **Task / owner:** Improve File → Open case discovery in large folders; Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline:** `68b103a51b012639c226fd3f74cd87579559d0dc`.
- **Scope:** `src/main.rs`, README progress summary, and this acceptance record.

## Finding and change

The case picker stopped collecting as soon as it encountered 2,000 eligible entries, then sorted that partial list. Directory enumeration order is filesystem-dependent, so a valid case among the first 20,000 scanned entries could be hidden even though alphabetically earlier cases would make the visible list more predictable and useful.

The worker now gathers eligible folders and `.json` files within the existing 20,000 scanned-entry cap, sorts them (folders first, case-insensitive name order), then truncates to 2,000. It marks the list as truncated when either cap excludes entries. The UI thread still only dispatches the scan and polls its result.

## Acceptance

| Gate | Result | Evidence |
| --- | --- | --- |
| Large folder listing has stable alphabetical bounds | **PASS** | `case_picker_scans_large_folders_off_the_ui_thread_and_bounds_results`: generated 2,100 case files in reverse name order; picker returned exactly 2,000, flagged truncation, and exposed `case-0000.json` through `case-1999.json`. |
| Picker dispatch stays off the UI thread | **PASS** | Same regression verifies dialog dispatch completes below 250 ms and leaves the background scan active before polling. |
| Full Rust test suite | **PASS** | `cargo test --locked --offline -- --test-threads=1`: 202 passed, 0 failed, 10 ignored; exit 0, 182.42 seconds. |
| Locked offline check | **PASS** | `cargo check --locked --offline`: exit 0. |
| Formatting and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check` exit 0 after final patch. |

## Reproduction

```sh
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target \
  cargo test --locked --offline \
  case_picker_scans_large_folders_off_the_ui_thread_and_bounds_results \
  -- --nocapture
```

Raw focused output: [CASE-PICKER-STABLE-2000-20261208.log](artifacts/CASE-PICKER-STABLE-2000-20261208.log).
Full suite output: [CASE-PICKER-STABLE-2000-FULL-TESTS-20261208.log](artifacts/CASE-PICKER-STABLE-2000-FULL-TESTS-20261208.log).

Artifact SHA-256: focused output `f368ecf456125bd343e9713940b5992fcf92e215b3bb22f1a4e03e7baf803bb1`; full suite `4f906f12daaa43bc066853c1a1e0fc0643ed9cae2b412f4760d3b2b9d80481ab`.

## Limits

This is a headless picker-state and worker-dispatch check; it does not validate native display behavior. The 20,000 scanned-entry cap can still omit cases later in a larger folder; the UI explains the cap and directs the user to a narrower folder. Native display/GPU acceptance and real Clinton-corpus interaction remain open.
