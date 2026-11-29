# PROXIMITY-MAP-CLINTON-STAR-01 — high-fanout starburst stress

## Handoff

- Task / owner: expand Clinton-scale clutter testing with a worst-case high-fanout scenario / implementation session.
- Repository / branch: `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- Source baseline: `6c9bf06eb1d4099faec2da457daed7ce81ba7c28`.
- Scope: deterministic synthetic test only; no real case or row-level data is stored in this evidence.
- Changed paths: `src/proximity.rs`, `README.md`, `docs/build-acceptance.md`, this report.

## Scenario and findings

The new fictional starburst contains 2,813 entities, 6,173 relationship records, and one origin directly contacting each of the other 2,812 entities. This intentionally creates 2,813 singleton contact groups and 2,812 origin-to-group interactions. Repeated records are spread across those endpoint pairs.

The application analysis keeps the map bounded to 48 groups and 47 displayed spokes, while preserving all 2,812 hub interactions in the expanded interaction index. The hub summary reports 2,812 distinct groups, 2,812 distinct counterpart entities, and 6,173 relationship records. Interaction link indices retain all 6,173 source records; each sampled endpoint pair remains one aggregate interaction with its record multiplicity.

This stress shape complements the layered 577-group synthetic case. It demonstrates bounded overview plus complete drill-down indexing for a starburst; it does not show a screenshot or claim that every network shape has a readable layout.

## Acceptance

| Gate | Result | Evidence |
| --- | --- | --- |
| Focused starburst regression | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline clinton_scale_starburst_samples_hub_contacts_without_losing_record_detail -- --nocapture`; exit 0. |
| Full Rust suite | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`; 117 passed, 0 failed, 3 ignored. |
| Format, check, debug and release builds | PASS | Formatting check, offline check/build, and release build exited 0; optimized build completed in 2m 11s. `git diff --check` exited 0. |
| Retained Clinton case topology checks | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target ARCH_NOTEBOOK_CLINTON_CASE_PATH=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json cargo test --locked --offline clinton_case_topology -- --ignored --nocapture --test-threads=1`; 2 passed, exit 0. Aggregate: 2,813 entities, 2,128 reachable, 48 sampled groups, 47 sampled contact pairs, 1,315 represented records, and 23→3 crossings. |
| Native visual/readability review | NOT TESTED | Headless production-frame acceptance is not a substitute for analyst interaction or visual parity against IBM Analyst's Notebook. |
