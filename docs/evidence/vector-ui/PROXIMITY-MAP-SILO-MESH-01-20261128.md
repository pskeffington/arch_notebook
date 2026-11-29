# PROXIMITY-MAP-SILO-MESH-01 — Clinton-scale silo and broker stress

## Handoff

- **Task / owner:** Expand fictional topology stress coverage for condensed communities and proxy discovery / implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline:** `bb419a274d899dc7ee88441ad9eada9ff92fad8b`.
- **Scope:** Deterministic synthetic reducer and production headless Chart/Analysis-pane regressions in `src/proximity.rs` and `src/main.rs`; no product algorithm or corpus changes.
- **Fixture:** 2,813 fictional entities and 6,173 relationship records, shaped as eight separate 350-member silos, one central origin, eight brokers with sparse cross-silo contacts, repeated records, and four isolates.

## Result

The topology roll-up returns one origin group, eight broker groups, and eight large silo groups across two hop layers. The complete group index remains visible because there are only 17 groups. Every broker is ranked as contacting the origin group and all eight silo groups, with 358 distinct counterpart entities. All 6,173 records remain accounted for as cross-group interactions or within-group records. The four isolates remain unreachable.

The production headless UI regression opens the same case through Arch Notebook, invokes **Measure hop layers**, verifies the rendered summary and sampled contact topology, sets a broker group selection, and confirms its nine group contacts appear in the drilldown.

This fixture complements the existing 577-group layered case and 2,813-node starburst. It tests structural condensation and proxy counts only; it does not establish semantic accuracy, visual readability in the native desktop, or IBM application compatibility.

## Acceptance

| Gate | Result | Evidence |
| --- | --- | --- |
| Focused silo-mesh regression | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline clinton_scale_silo_mesh_condenses_communities_and_surfaces_brokers -- --nocapture`; exit 0, 1 passed. |
| Production headless Chart/Analysis-pane regression | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline clinton_scale_silo_mesh_renders_in_production_analysis_pane -- --nocapture`; exit 0, 1 passed. |
| Full Rust suite | PASS | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`; exit 0, 119 passed, 0 failed, 3 ignored. |
| Formatting | PASS | `cargo fmt --all -- --check`; exit 0. |
| Native UI screenshot/input review | NOT TESTED | Headless production-pane rendering does not establish native display, pointer, or keyboard behavior. |
| IBM ANX / Series Import compatibility | NOT TESTED | No IBM application or vendor schema was used. |
| Clinton corpus row-level analysis | NOT TESTED | The new fixture is fictional and does not read or copy the retained Clinton corpus. |
