# CASE-PICKER-WORKER-RECOVERY-01 — folder scan startup recovery

- **Source:** `1dc5b2800a0f063e0f1554cb411876efd28e857a` plus this follow-up regression-test commit.
- **Scope:** File → Open folder scan worker creation, large directory listing, compact picker error display and recovery.
- **Change:** Replaced infallible `thread::spawn` with a named fallible `thread::Builder::spawn`. If the OS refuses the worker, the picker clears its loading state and displays the startup error in its existing folder-error area rather than panicking. Successful scans remain off the UI thread and continue to discard results for stale folder paths.
- **Focused checks:** `cargo fmt --all -- --check` — pass. `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline case_picker_worker_start_failure_stops_spinner_and_shows_error -- --nocapture` — exit 0, 1 passed; the File menu and Open dialog are clicked, worker-start failure is injected, and visible error/spinner/Cancel states are asserted. `case_picker_scans_large_folders_off_the_ui_thread_and_bounds_results` and `compact_case_picker_reports_bad_folder_and_recovers_after_go` — each exit 0, 1 passed.
- **Full Rust suite:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` — exit 0, 193 passed, 0 failed, 7 ignored (83.83 s).
- **Release validation:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --release --locked --offline` — exit 0, 6.06 s. A release build command also updated the binary (14,500,984 bytes), but its session did not return an exit status; that build result remains **NOT VERIFIED**.
- **Native display:** `wayland-info` connected once and showed a 2560×1440 HDMI display; a later probe failed with `Operation not permitted`. The built app exited at startup with `WaylandError(Connection(NoCompositor))`. Native visual interaction is **BLOCKED / NOT VERIFIED** for this session.

## Stale-scan cancellation follow-up

Folder navigation and dialog close now set a cooperative cancellation token for the active directory worker; the scanner checks it between directory entries. This avoids leaving superseded scans to enumerate up to the 20,000-entry cap while a newer folder is being loaded. The regression `case_picker_folder_change_cancels_the_stale_scan` confirms the old token is set, the replacement scan is active, and dialog cancellation clears its worker state. All five `case_picker_` tests passed (5 passed, 0 failed); `cargo fmt --all -- --check`, `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --release --locked --offline` (exit 0, 6.05 s), and `git diff --check` passed.

## Rapid navigation and reopen flow

`rapid_folder_navigation_discards_stale_rows_and_opens_selected_case` drives File → Open at the UI level, submits a new folder with Go while the initial scan may still be active, confirms rows from the prior folder are absent, selects a valid case from the new folder, and opens it successfully. The end-to-end regression and deterministic `case_picker_folder_change_cancels_the_stale_scan` check both passed (1 passed each). `cargo fmt --all -- --check`, `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --release --locked --offline` (exit 0, 6.01 s), and `git diff --check` passed.

## Compact overflow and narrow-folder recovery

`compact_overflowed_case_picker_guides_user_to_narrow_folder` opens File → Open at 1000×650 with 2,100 JSON files and a nested valid case. It verifies the 2,000-entry cap, visible truncation guidance, absence of the nested target from the root rows, navigation through Go into the target folder, and successful case load. The test passed (1 passed, 0 failed). All six `case_picker_` tests passed; release check, formatting, and whitespace validation passed.
