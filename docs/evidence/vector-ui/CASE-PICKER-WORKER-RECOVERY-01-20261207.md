# CASE-PICKER-WORKER-RECOVERY-01 — folder scan startup recovery

- **Source:** `3eed80c447299a8e02eac529754773e7815ffb0b` plus the picker worker change recorded in the following commit.
- **Scope:** File → Open folder scan worker creation, large directory listing, compact picker error display and recovery.
- **Change:** Replaced infallible `thread::spawn` with a named fallible `thread::Builder::spawn`. If the OS refuses the worker, the picker clears its loading state and displays the startup error in its existing folder-error area rather than panicking. Successful scans remain off the UI thread and continue to discard results for stale folder paths.
- **Focused checks:** `cargo fmt --all -- --check` — pass. `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline case_picker_scans_large_folders_off_the_ui_thread_and_bounds_results` — exit 0, 1 passed. `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline compact_case_picker_reports_bad_folder_and_recovers_after_go` — exit 0, 1 passed.
- **Full Rust suite:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` — exit 0, 193 passed, 0 failed, 7 ignored (83.83 s).
- **Release build:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline` was started and updated the release binary (14,500,984 bytes); the command session failed to return an exit status, so build result is **NOT VERIFIED**.
- **Native display:** `wayland-info` connected once and showed a 2560×1440 HDMI display; a later probe failed with `Operation not permitted`. The built app exited at startup with `WaylandError(Connection(NoCompositor))`. Native visual interaction is **BLOCKED / NOT VERIFIED** for this session.
