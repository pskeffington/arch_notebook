# Case file open and large-case loading QA — 2026-12-06

**Task and owner:** UX/UI acceptance for opening case files and retaining responsiveness during large loads; Codex orchestrator/implementer.

**Source:** `ea4c9fb` on `codex/ui-00-chart-nested-conditions`; product implementation is in `c6c20c7` and `38ec255`, based on `fb1d2f3c4208e11af1dd67e39943bc7e02f011b8`. The final `ea4c9fb` commit adds a headless assertion that workspace controls are absent during loading.

## Changes

- **File → Open case…** now opens an in-app case browser with folder navigation, JSON case selection, a full-path field, and an explicit Open action. The toolbar and quick-open command use the same flow.
- Case file reading, JSON parsing, path normalization, and the clean-state snapshot now run on a worker. The loading screen names the file and reports reading, parsing, or preparation while suppressing workspace input. The active case is replaced only after validation succeeds.
- Invalid files leave the active case and its path intact. Unsaved edits retain their confirmation. For active workspaces with at least 10,000 entities or 100,000 relationships, opening or creating a case shows a replacement confirmation without serializing the large case synchronously.
- Folder browsing is bounded to 20,000 directory entries scanned and 2,000 displayed matches; analysts can enter a narrower folder or full file path.

## Acceptance results

| Check | Result | Evidence |
| --- | --- | --- |
| File menu visibility, picker discovery, JSON selection, and unsaved-change prompt | **PASS** | `file_menu_is_visible_and_open_case_preserves_unsaved_changes` |
| Compact 1000×650 window; open and discard path | **PASS** | `file_menu_open_case_remains_accessible_in_compact_window` |
| Cancel after selecting a case preserves current unsaved edits | **PASS** | `cancel_open_case_confirmation_preserves_unsaved_edits` |
| Invalid JSON preserves the active case and displays a load error | **PASS** | `failed_open_case_keeps_the_active_case_and_reports_the_bad_path` |
| Loading screen names the file and phase while workspace controls are absent | **PASS** | `case_loading_progress_overlay_blocks_input_and_shows_file_name` |
| Large-case replacement confirmation avoids a synchronous dirty-snapshot check; Cancel retains the active case | **PASS** | `large_case_open_confirmation_avoids_dirty_snapshot_serialization` |
| 50k entities / 500k relationships opened through File → Open | **PASS** | `open_case_loads_and_renders_50k_entity_500k_relationship_case` |
| External case reload, quick-open, and full suite | **PASS** | 177 passed, 0 failed, 3 ignored |
| Native window pointer/visual review | **BLOCKED** | Winit launch exited 1 with `WaylandError(Connection(NoCompositor))`; `xwininfo` also could not access X11 (`Authorization required`). |

## Large-file measurement

The stress fixture is synthetic and fictional. Its serialized JSON is 226,850,841 bytes with SHA-256 `611c4ef20df8ef177db745eae4735932e48c3c1a443284ffeaa0546edc15ad82`.

- Before the worker change, the same fixture took **21,244 ms** in the synchronous `load()` path; the first frame measured **46 ms**.
- Through the File menu after the change, worker completion took **20,026 ms**; the loading-screen frame took **7 ms**, and the first loaded frame took **29 ms**.

The file still takes about 20 seconds to read, parse, normalize, and prepare on this host. That time is now spent off the UI thread; these are single-run measurements, not a throughput guarantee.

## Reproduction and validation

All Rust commands used `/tmp/arch-notebook-target`; Cargo was locked and offline.

```text
cargo fmt --all -- --check                                      PASS
git diff --check                                                 PASS
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline       PASS
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline       PASS (177 passed, 0 failed, 3 ignored)
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --locked --offline      PASS
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline  PASS (product code at `38ec255`; `ea4c9fb` changes a test assertion only)
```

The installed binary was not launched or changed. The headless UI acceptance and build checks pass; native visual acceptance remains blocked by this session’s window-system access.
