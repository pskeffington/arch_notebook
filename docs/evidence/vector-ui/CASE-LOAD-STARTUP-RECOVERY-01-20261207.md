# CASE-LOAD-STARTUP-RECOVERY-01 — File → Open worker start and recovery — 2026-12-07

## Handoff

- **Task / owner:** Large-load UI/UX QA and loader failure recovery / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source base:** `dc2354f673a8281988a187788712e3768475274c`.
- **Changed path:** `src/main.rs`.

## Change

The File → Open case loader now uses a named `thread::Builder` and handles `spawn` errors explicitly. Failure to create the worker reports a visible `LOAD FAILED` status and leaves the active case untouched instead of panicking in the UI callback.

## Verification

| Check | Result | Evidence |
| --- | --- | --- |
| Loading overlay behavior | **PASS** | Focused `case_loading_progress_overlay_blocks_input_and_shows_file_name`: exit 0, 1 passed. |
| Automation workspace controls | **PASS** | Full suite initially exposed an invalid test setup (Chart page while asserting Data / Automation controls). Test setup corrected to Data / Automation; isolated rerun passed. |
| Full locked offline suite | **PASS** | 192 passed, 0 failed, 7 ignored; 82.98 s. |
| Release check | **PASS** | `cargo check --release --locked --offline`: exit 0; 6.11 s. |
| Format and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check`: exit 0. |
| Forced OS thread-creation failure | **NOT SIMULATED** | The error branch is explicit and compile-checked; there is no injected spawn seam to deterministically emulate resource exhaustion. |

Raw command results: [recovery run log](artifacts/case-load-startup-recovery-20261207.log), SHA-256 `d5a828141984d0e68f1d1827321cfe62f40c3329786d80f7fbfb431f219c32e3`.

## Remaining QA

Large-scale case open and repeated loading frames pass headless CPU acceptance. Native window/input/GPU/compositor acceptance remains blocked by the Winit/X11 connection failures documented in the [native display probe](artifacts/native-desktop-launch-probe-20261207.log).

