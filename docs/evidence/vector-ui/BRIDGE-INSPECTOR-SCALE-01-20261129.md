# Network bridge incident-record scale QA

**Result: PASS for incident-index stress and regression suite; BLOCKED for full row-level visual acceptance.**

## Handoff

- **Task / owner:** Bound bridge record inspection work on large charts / Codex implementation and same-session verification.
- **Source commit:** `b3437e7` (`Use indexed names in topology record drilldown`).
- **Scope:** Analysis pane network-bridge incident inspector.
- **Changed paths:** `src/main.rs`, `README.md`, `docs/evidence/vector-ui/BRIDGE-INSPECTOR-SCALE-01-20261129.md`.

## Change

Opening an inspector previously rescanned all links, searched all entities for both endpoints on every record, formatted every record into strings, and rendered the unbounded list on each frame. It now builds an entity-to-incident-link index once per graph revision on first expansion. The index counts self-links once and retains the original link indices. The inspector formats endpoint names and details only for rows in a 120-point `ScrollArea::show_rows` viewport, using the graph-revision cached entity name/type index. Graph invalidation clears both indexes. The full incident count remains visible above the bounded detail list.

## Evidence

- **Synthetic hub:** 10,000 entities and 100,000 relationship records.
- **Index regression:** `bridge_record_index_handles_hundred_thousand_hub_links_and_invalidates` passes. It confirms all 100,000 incident indices are present, unchanged access reuses the same `Arc`, and graph invalidation rebuilds to 99,999 after removing one link.
- **Full Rust suite:** `cargo test --locked --offline` — exit 0; 141 passed, 0 failed, 3 ignored.
- **Workspace check:** `cargo check --workspace --locked --offline` — exit 0.
- **Optimized release build:** `CARGO_BUILD_JOBS=2 cargo build --release --locked --offline` — exit 0; version `0.1.0`; binary SHA-256 `4f0b7d40f24ed7c5b9bc6e39e2c19598ba6b78c42656dc7542dd6094f90aa298`.
- **Formatting and whitespace:** `cargo fmt --all -- --check` and `git diff --check` — exit 0.
- **Retained Clinton topology/UI:** exit 0; 2 passed. The existing production UI check still renders the 2,813-entity / 6,173-record topology sample with 48 groups, 47 pairs, 1,315 represented records, and crossings `23 -> 3`.
- **Row-level headless review:** **BLOCKED.** A synthetic 100k-link production Chart frame opened the bridge inspector and displayed `100000 links touch this entity`. The egui `show_rows` callback selected rows `0..4` and the first link index was valid, but the headless shape capture contained no row text. This harness result does not establish whether the text was clipped by nested scrolling or rendered outside the captured region. The attempted assertion was removed; no row-visibility PASS is claimed.
- **Native desktop interaction:** not run in this environment; GPU and compositor presentation are also not measured.

## Next action

Review the expanded bridge inspector in a working desktop session, including scroll, endpoint labels, record details, and selection of a high-degree record. Revisit the nested-scroll layout if the detail rows appear clipped. This UI evidence is separate from Clinton PDF/Qwen content processing, which remains `BLOCKED_GPU_UNAVAILABLE` in the [Clinton/Qwen evidence ledger](../sql-automation/CLINTON-CORPUS-QWEN-EVIDENCE-LEDGER-01-20261129.md).
