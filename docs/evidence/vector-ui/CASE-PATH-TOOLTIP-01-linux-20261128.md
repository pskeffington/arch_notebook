# CASE-PATH-TOOLTIP-01 — full case path on hover

## Handoff

- **Task / owner:** Keep the full case path discoverable when the single-line field truncates it; implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline:** `ff7ac9880ac841955f44ece36a185d388977f2e1`.
- **Scope:** `src/main.rs`; the Case file text field now shows its full current value on hover. Its width and editing behavior are unchanged.
- **Data boundary:** headless UI check uses `/tmp/automation-workspace-ui.case.json`; the install acceptance uses the fictional `correctness.case.json` fixture.

## Acceptance

| Gate | Result | Evidence |
| --- | --- | --- |
| Focused headless regression | PASS | `cargo test --locked --offline automation_workspace_hides_duplicate_navigation_and_file_exchange_fields`; verifies hovering the displayed path reveals the full tooltip. Exit 0. |
| Full Rust tests | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`; 112 passed, 0 failed, 3 ignored. Exit 0. |
| Formatting and whitespace | PASS | `cargo fmt --all -- --check` and `git diff --check`. Exit 0. |
| Locked offline check | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline`. Exit 0. |
| Optimized release build | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline`. Exit 0. |
| Linux user install acceptance | PASS | `scripts/test-linux-user-install-acceptance.py`; report `/tmp/LOCAL-INSTALL-18-case-path-tooltip.json`, SHA-256 `738e7f545acbef6975498dbdd46fafc685f89b7ba7ed5642da3a75eeef89442d`. Installer, launchers, desktop validation, icons, helper, MIME definition, and version metadata passed. |
| Installed release identity | PASS | Installed `/home/sysadmin/.local/bin/arch-notebook` byte-matches the release. Both SHA-256 `819dd79ea6cc1da1ed5b26066273e6d2a4ff77a007474e09a8b2510710f8add2`; `--version --json` reports 0.1.0. |
| Native hover visual check | NOT RUN | Headless interaction regression covers tooltip content. No native screenshot was captured for this change. |
| IBM application parity | NOT TESTED | IBM Analyst's Notebook was not available for comparison. |

The GPU inference path remains separately **BLOCKED** in this sandbox because the host GPU device/runtime is not exposed; this UI change does not claim GPU processing success.
