# Current-source 20k-entry case picker stress — 2026-12-16

**Task / owner:** Large-folder navigation and UI responsiveness QA / Codex
**Branch / tested source:** `codex/ui-00-chart-nested-conditions` / `3919578f2ebd090a91324b13acf88d9b39254cbe`
**Profile:** Optimized release test harness; synthetic folder with 20,500 JSON files

Test executable SHA-256: `a50d916b268bba80ab000a1171bbbf43c49503670c56e41f8ea468ac54bdeec0`.

## Command and result

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::case_picker_scans_beyond_entry_cap_without_blocking_ui -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit code 0; 1 passed in 0.57 seconds.

```text
CASE_PICKER_20K files=20500 visible=2000 truncated=true dispatch_ms=0.113 scan_elapsed_ms=51.498 frames=32 max_frame_ms=5.648
```

Folder enumeration was dispatched off the UI path in 0.113 ms. The 20,500-entry scan took 51.498 ms while 32 frames rendered; the slowest measured frame was 5.648 ms. The picker sorted and retained the earliest 2,000 JSON files, disclosed truncation, and its virtualized scrolling reached and selected the last retained entry (`case-01999.json`). The test's explicit 16.7 ms frame bound passed.

The test owns and removes its generated folder. This is a synthetic headless CPU result; it does not measure native file-dialog behavior, network shares, or the Clinton corpus.
