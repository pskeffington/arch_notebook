# Current-head 20k-entry case picker virtualization and UI stress

## Finding and fix

The picker scanned directories in a worker and retained no more than 2,000 sorted results, but it built a `selectable_label` for every retained result on each frame. A new 20,500-file stress test measured a **17.339 ms** frame before the fix, above the 16.7 ms UI target.

The picker list now uses egui `ScrollArea::show_rows` with the interaction row height, so it creates widgets only for visible rows while retaining the same sorted, bounded list. The stress test also scrolls through the virtualized list, reaches the last retained item, and selects it.

## Results after fix

Four consecutive release-mode runs passed. Each scanned a generated folder containing 20,500 JSON cases, kept 2,000 sorted visible entries, signaled truncation, and reached and selected the last retained row.

| Run | Dispatch | Scan elapsed | UI frames during scan | Maximum UI frame |
| --- | ---: | ---: | ---: | ---: |
| 1 | 0.091 ms | 50.975 ms | 31 | 6.962 ms |
| 2 | 0.072 ms | 44.312 ms | 27 | 5.879 ms |
| 3 | 0.086 ms | 59.473 ms | 39 | 5.188 ms |
| 4 | 0.112 ms | 70.455 ms | 37 | 12.537 ms |

All measured frames were below 16.7 ms. The maximum observed after the fix was 12.537 ms; the four-run maximum is variable and is not a native compositor measurement.

## Reproduction and suite

Repeat the focused opt-in stress test:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline case_picker_scans_beyond_entry_cap_without_blocking_ui -- --ignored --nocapture
```

Focused test result each run: exit `0`; 1 passed, 0 failed, 0 ignored, 225 filtered. Durations were 0.38–0.49 s including fixture creation.

Full suite and source checks:

```sh
cargo fmt --all -- --check
git diff --check
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline
```

Formatting and diff checks exited `0`. Full suite exited `0`: 209 passed, 0 failed, 17 ignored; duration 15.60 s. The new opt-in test is ignored in the full suite and was run separately above.

## 100k / 1m File → Open compatibility

After the virtualization change, the existing end-to-end large-case open acceptance also passed on commit `e888b4e3102e4480648a9d44e30418dbb26a98c8`:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline file_menu_opens_and_renders_100k_entity_1m_link_case -- --ignored --nocapture
```

The generated 455,593,839-byte case loaded 100,000 entities and 1,000,000 links in 2,187 ms; the loading phase rendered 418 UI frames with a maximum measured frame of 0.683 ms. The first complete dense-chart frame was 5.451 ms after a 31 ms geometry wait. Command exited `0`; 1 passed, 0 failed, 225 filtered; test duration 6.29 s.

## Handoff

- **Task:** Large-scale QA and UI/UX performance repair
- **Owner:** `/root` (single-session implementation and verification; no independent reviewer)
- **Application source baseline before fix:** `696cc114a7e5f6720a2c8c88d03f072c53801025`
- **Changed paths:** `src/main.rs`, this report, and README index.
- **Input:** generated temporary files only; automatic cleanup is guarded by `TemporaryCaseDirectory`.
- **Remaining limits:** native display/scroll feel and physical GPU/compositor timing remain unverified.
