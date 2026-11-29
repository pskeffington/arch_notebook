# PROXIMITY-MAP-ENTITY-LABELS-01 — identify groups while browsing contact topology

## Handoff

- Task / owner: improve analyst orientation in dense contact-group drilldown / implementation session.
- Repository / branch: `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- Source baseline: `511e9b18c23cf4bf3045f69c4cdf2e58ebe375eb`.
- Scope: local UI rendering and headless interaction checks. No case or row-level data is written by this evidence.
- Changed paths: `src/main.rs`, `README.md`, `docs/build-acceptance.md`, this report.

## Change

The sampled contact-map node hover text, selected-group contact rows, and exact-pair summary now identify the groups by up to two member names, followed by a remaining-member count when applicable. Contact rows remain single-line and truncate to the available width; hover text retains the group names. The full virtualized group/contact index and record drilldown remain available.

## Acceptance

| Gate | Result | Evidence |
| --- | --- | --- |
| Headless select-group/contact/exact-record workflow | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline headless_ui_drives_geodesic_and_detected_community_actions -- --nocapture`; exit 0. Confirms the selected contact row includes an endpoint name and exact-pair summary uses named groups. |
| Full Rust suite | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`; 117 passed, 0 failed, 3 ignored. |
| Formatting, locked check, debug and optimized release builds | PASS | All required commands exited 0; `git diff --check` exited 0. Optimized build completed in 2m 13s. |
| Retained Clinton corpus topology/render checks | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target ARCH_NOTEBOOK_CLINTON_CASE_PATH=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json cargo test --locked --offline clinton_case_topology -- --ignored --nocapture --test-threads=1`; 2 passed, exit 0. Aggregate result: 48 sampled groups, 47 sampled contact pairs, 1,315 represented records, 23→3 crossings, and a successful 1440×1600 headless production frame. |
| Live native analyst review | NOT TESTED | Headless event and frame checks do not prove desktop pointer/keyboard usability or visual parity with IBM Analyst's Notebook. |
