# CASE-OPEN-BROWSER-ASYNC-01 — asynchronous case browser and 100k/1m open QA

## Handoff

- **Task / owner:** Stress and repair File → Open case UX for large folders and large case files / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline source:** `a896e1baff21f6a3a9e67f617032cdbc7eada856`.
- **Candidate source:** `22507fb849fd1609e1d1e8053d4ae254b80d9e13`.
- **Changed product path:** `src/main.rs`.
- **Large fixture:** deterministic fictional JSON case with 100,000 entities and 1,000,000 links; 440,882,408 bytes; SHA-256 `44bfbfae2ee9dedb765e30c73f575f41f08b3c15bfcab74fb183d51768f365ed`. The fixture was read through a temporary symbolic link and was not modified.
- **Measurement boundary:** headless desktop UI and CPU work. GPU, compositor, native window interaction, and physical frame pacing are not established by these results.

The generated 440.9 MB fixture was removed from the temporary directory after testing to keep that workspace clean. Reproduction requires supplying the same deterministic bytes at the documented path and checking the digest above; the large generated case is not stored in Git.

## Reproduced issue and repair

The File → Open case picker synchronously enumerated folders, checked each entry’s directory metadata, and called `is_file()` on the selected-path field during every frame. On a busy or network-mounted directory, those filesystem operations could block the UI before the asynchronous case loader even started.

Folder scanning and directory checks now run on a worker. The picker shows a loading indicator, reports folder errors, and discards stale results if the folder field changes while a scan is running. It continues to scan at most 20,000 entries and display at most 2,000 matches. Opening the picker chooses its starting directory from the current path shape without `is_dir()` metadata probes. The Open button checks only the `.json` extension in the UI; the existing case-load worker validates and reads the selected path.

## Acceptance results

| Gate | Result | Evidence |
| --- | --- | --- |
| Large directory scan does not run on the UI thread | **PASS** | `case_picker_scans_large_folders_off_the_ui_thread_and_bounds_results`: 2,100 JSON entries; picker request immediately installs a worker; scan returns 2,000 entries and marks the list truncated. Test passed in 0.03 s. |
| Stale scan does not leave the picker spinner active | **PASS** | `case_picker_discards_stale_folder_results_without_leaving_spinner_active`: changing the typed folder before applying the scan discards its entries and clears loading. |
| File menu and unsaved-change flow | **PASS** | `file_menu_is_visible_and_open_case_preserves_unsaved_changes`; existing compact-window, cancel, invalid-case, and loading-overlay regressions also pass in the full suite. |
| Full Rust suite | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`: exit 0; 181 passed, 0 failed, 4 ignored; 65.92 s. |
| Release workspace check | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --release --locked --offline`: exit 0. |
| Formatting and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check`: exit 0. |
| 100k entity / 1m link File → Open | **PASS for loading responsiveness; first-frame target narrowly missed** | Optimized opt-in test passed: worker completed in 1,998 ms, loading frame measured 0 ms at whole-millisecond timer precision (<1 ms), and first loaded chart frame measured 17 ms versus the 16.7 ms CPU target. The exact debug test also passed; it measured 39,305 ms worker time, a 7 ms loading frame, and a 61 ms first loaded frame. Debug timing is included for contrast, not as the optimized UX target. |
| Native display / GPU / compositor | **NOT MEASURED** | These checks run headlessly; they do not substitute for native visual review or physical presentation timing. |

## Reproduction

The large case must be present at the fixture path and match the SHA-256 above.

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --release --locked --offline
```

Optimized 100k/1m File → Open run:

```sh
ARCH_NOTEBOOK_UI_STRESS_CASE=/home/sysadmin/tmp/arch-notebook-ui-stress-100k-1m-20261207.case.json \
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
cargo test --release --locked --offline \
  file_menu_opens_and_renders_100k_entity_1m_link_case -- --ignored --nocapture
```

## Handoff status

Large-folder browser responsiveness, bounded listing, stale-result handling, and loading-screen responsiveness: **PASS** in the tested headless scope. Optimized first loaded frame: **17 ms**, a narrow miss against 16.7 ms; continue reducing cold first-frame chart work. Native input, GPU, and compositor review remain **OPEN / NOT MEASURED**.
