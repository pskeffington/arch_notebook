# Network bridge incident-record scale QA

**Result: PASS for incident-index stress and bounded headless row visibility. Native desktop acceptance remains pending.**

## Handoff

- **Task / owner:** Bound bridge record inspection work on large charts / Codex implementation and same-session verification.
- **Source commit:** `b3437e7` (`Use indexed names in topology record drilldown`).
- **Scope:** Analysis pane network-bridge incident inspector.
- **Changed paths:** `src/main.rs`, `README.md`, `docs/evidence/vector-ui/BRIDGE-INSPECTOR-SCALE-01-20261129.md`.

## Change

Opening an inspector previously rescanned all links, searched all entities for both endpoints on every record, formatted every record into strings, and rendered the unbounded list on each frame. It now builds an entity-to-incident-link index once per graph revision on first expansion. The index counts self-links once and retains the original link indices. The inspector formats endpoint names and details only for the current 10-record page, using the graph-revision cached entity name/type index. First / Previous / Next / Last controls navigate the complete index. Graph invalidation clears both indexes. The full incident count remains visible above the bounded detail list. A nested virtualized scroll area first proved to have a zero-height row clip in the headless Chart layout; replacing it with pagination inside the existing Analysis scroll area resolved that layout failure.

## Evidence

- **Synthetic hub:** 10,000 entities and 100,000 relationship records.
- **Index regression:** `bridge_record_index_handles_hundred_thousand_hub_links_and_invalidates` passes. It confirms all 100,000 incident indices are present, unchanged access reuses the same `Arc`, and graph invalidation rebuilds to 99,999 after removing one link.
- **Headless row UI regression:** `bridge_record_row_layout_emits_visible_headless_items` passes on a 10,000-entity / 100,000-record hub. It opens the production bridge inspector, scrolls the Analysis pane, and verifies record detail IDs become visible. The implementation displays at most 10 records per page.
- **Full Rust suite:** `cargo test --locked --offline` — exit 0; 142 passed, 0 failed, 3 ignored.
- **Workspace check:** `cargo check --workspace --locked --offline` — exit 0.
- **Optimized release build:** `CARGO_BUILD_JOBS=2 cargo build --release --locked --offline` — exit 0; version `0.1.0`; binary SHA-256 `e6d90f71a5139639508db7522d7e03fd287e4460009b55f4698120a6c63e381a`.
- **Formatting and whitespace:** `cargo fmt --all -- --check` and `git diff --check` — exit 0.
- **Retained Clinton topology/UI:** exit 0; 2 passed. The existing production UI check still renders the 2,813-entity / 6,173-record topology sample with 48 groups, 47 pairs, 1,315 represented records, and crossings `23 -> 3`.
- **Native desktop interaction:** not run in this environment; GPU and compositor presentation are also not measured.

## Next action

Review the expanded bridge inspector in a working desktop session, including page navigation, endpoint labels, record details, and selection of a high-degree record. Native presentation/GPU evidence remains pending. This UI evidence is separate from Clinton PDF/Qwen content processing, which remains `BLOCKED_GPU_UNAVAILABLE` in the [Clinton/Qwen evidence ledger](../sql-automation/CLINTON-CORPUS-QWEN-EVIDENCE-LEDGER-01-20261129.md).
