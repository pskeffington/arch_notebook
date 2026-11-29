# Contact topology name lookup scale QA

**Result: PASS for cache behavior, full regression suite, and retained Clinton headless UI.**

## Handoff

- **Task / owner:** Remove repeated linear entity-name searches from contact-topology rendering / Codex implementation; regression checks by the same session.
- **Source commit:** `cfcfaf6` (`Cache and page selected entity neighbors`).
- **Changed paths:** `src/main.rs`, `README.md`, `docs/evidence/vector-ui/TOPOLOGY-NAME-INDEX-01-20261129.md`.
- **Scope:** Chart Analysis pane geodesic labels and sampled/full contact-topology group labels.

## Change

The group-name helper previously searched the complete entity vector for each of the first two members of every displayed or hovered contact group. That repeated work across up to 48 sampled map nodes, visible full-index rows, interaction tooltips, and previews on each repaint. The exact-record drilldown also searched all entities separately for both endpoints of each visible record. The UI now uses a cached UUID-to-name index keyed by active chart ID and graph revision. It reuses that index for geodesic layer labels, topology group labels, and exact-record endpoints; group labels resolve only the names needed by visible topology elements. `invalidate_network_groups` clears it with graph edits. A regression verifies that unchanged access reuses the same `Arc` and graph invalidation rebuilds the index with changed entity text.

## Evidence

- **Cache regression:** `proximity_entity_name_index_is_reused_and_invalidated_with_graph` passed in the full suite.
- **Retained Clinton topology/UI:**
  - Command: `ARCH_NOTEBOOK_CLINTON_CASE_PATH=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json TMPDIR=/home/sysadmin/.cache/arch-notebook-test-tmp CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --locked --offline clinton_case_topology -- --ignored --nocapture --test-threads=1`
  - Result: exit 0; 2 passed. Production headless UI rendered 2,813 entities, 6,173 records, 48 sampled groups, 47 contact pairs and 1,315 represented records; sampled crossings remained `23 -> 3`.
  - Matched full-frame observation at 1440×1600: topology visible median frame build 56.64 ms and tessellation 3.08 ms; topology hidden 50.99 ms and 2.52 ms. This is one noisy headless CPU observation, not evidence of a speedup or native/GPU responsiveness.
- **Full Rust suite:** `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --locked --offline` — exit 0; 140 passed, 0 failed, 3 ignored.
- **Workspace check:** `cargo check --workspace --locked --offline` — exit 0.
- **Optimized release build:** `cargo build --release --locked --offline` with `CARGO_BUILD_JOBS=2` — exit 0; version `0.1.0`; binary SHA-256 `62a2f718196e965e80991e12fbb000b1b7dd2fa530bf7bbd40d78eac34d4726f`.
- **Formatting / whitespace:** `cargo fmt --all -- --check` and `git diff --check` — exit 0.

## Boundaries and next action

This proves structural topology rendering and headless UI behavior, not Clinton PDF extraction completeness, Qwen email-content processing, physical desktop interaction, GPU presentation, or compositor latency. Clinton email-content Qwen remains `BLOCKED_GPU_UNAVAILABLE` in the [Clinton/Qwen evidence ledger](../sql-automation/CLINTON-CORPUS-QWEN-EVIDENCE-LEDGER-01-20261129.md). Next acceptance should exercise the topology panel in a working native desktop session; GPU/Qwen content processing needs separate evidence.
