# GEODESIC-DEEP-LAYERS-01 — 10k-hop Analysis pane repair

## Handoff

- **Task / owner:** Reproduce and bound deep geodesic layer rendering / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline:** local candidate `aa77c160ca3c5fcbd46afa2f777d16f0ddc904ea`.
- **Current candidate:** `d6e3ec82325d1dd7fc45acd61a396c0ebf24fedf`.
- **Changed product path:** `src/main.rs`.

## Finding and repair

The Analysis pane rendered every geodesic hop as widgets. For each hop it also searched the full entity list separately for up to three preview names. On a deep chain this created work proportional to hop count × entity count and constructed all row widgets in one frame.

The pane now builds one entity-ID/name index for preview lookup and uses a bounded-height `ScrollArea::show_rows` for hop rows. “Show layer” retains its existing selection, focus, and fit behavior; the action is applied after the row callback so the index can be borrowed safely during rendering.

## Acceptance results

| Gate | Result | Evidence |
| --- | --- | --- |
| 9,999-hop Analysis pane stress | **PASS, headless UI** | `geodesic_layer_rows_virtualize_deep_ten_thousand_entity_chain`: 10,000 entities, 9,999 one-entity layers; all layer counts are summarized, fewer than 100 “Show layer” actions are painted, and scrolling reaches the final hop. |
| Full Rust suite | **PASS** | `CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --locked --offline`: 138 passed, 0 failed, 3 ignored. |
| Retained Clinton topology UI | **PASS, bounded** | Both ignored retained-case tests passed: 48 sampled groups, 47 contact pairs, 1,315 represented records, crossings 23→3. Full-frame topology visible/hidden frame-build medians 70.51/63.01 ms; CPU tessellation medians 3.36/2.39 ms. GPU/compositor and input-to-display are excluded. |
| Workspace check | **PASS** | `CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo check --locked --offline`: exit 0. |
| Optimized build and version | **PASS** | `CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo build --release --locked --offline`: exit 0. `--version --json` reports `0.1.0`; binary SHA-256 `dba0349019f73dc4deb3ec2401611c7645402a39db56f410ad59798d58f3e2b4`. |
| Format and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check`: exit 0. |
| Native visual/input and GPU presentation | **BLOCKED / NOT MEASURED** | No current native UI or GPU evidence is added by this headless regression. |

## Reproduction

```sh
CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target \
  cargo test --locked --offline geodesic_layer_rows_virtualize_deep_ten_thousand_entity_chain -- --nocapture
CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target \
  cargo test --locked --offline
ARCH_NOTEBOOK_CLINTON_CASE_PATH=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json \
  CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target \
  cargo test --locked --offline clinton_case_topology -- --ignored --nocapture
CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target \
  cargo check --locked --offline
CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target \
  cargo build --release --locked --offline
```

This UI regression uses a synthetic chain and synthetic names. It does not change or extend the Clinton/Qwen evidence ledger: Clinton saved-SQL and topology results remain bounded passes, while Clinton PDF email-content Qwen inference remains blocked. See the [Clinton/Qwen evidence ledger](../sql-automation/CLINTON-CORPUS-QWEN-EVIDENCE-LEDGER-01-20261129.md).
