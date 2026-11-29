# Selected entity linked-neighbor panel scale QA

**Result: PASS for bounded headless stress coverage. Native interaction review remains pending.**

## Handoff

- **Task / owner:** Reduce selected-entity Linked Entities sidebar work for large hubs / Codex implementation; self-reviewed test evidence.
- **Source commit:** `afa824ff51f62ede52f602d7557d44ab312c0a04` (`afa824f`).
- **Scope:** `src/main.rs`, README summary, and this evidence note on `codex/ui-00-chart-nested-conditions`.
- **Changed paths:** `src/main.rs`, `README.md`, `docs/evidence/vector-ui/LINKED-HUB-CACHE-01-20261129.md`.

## Change

Previously, each sidebar repaint walked all entities once per incident record to validate neighbors and again once per unique neighbor to recover entity data. It also sorted and rendered every neighbor row, making a high-degree hub expensive even when the panel was collapsed. The updated path indexes entities once, scans links once, groups and deterministically sorts unique neighbors once, then caches rows by chart ID, graph revision, and selected entity. Graph invalidation clears the cache. The panel displays 25 neighbors per page and offers First / Previous / Next / Last controls. The duplicate Linked Entities collapsing-header ID warning was also fixed.

## Evidence

- **Stress fixture:** 10,000 entities, 100,000 relationship records, 9,999 unique neighbors.
- **Assertions:** production headless Chart UI renders the complete unique-neighbor count without the duplicate-widget-ID warning; cached rows represent all 100,000 records; five same-state repaints reuse the same `Arc`; graph invalidation drops and rebuilds the cache; pagination ranges cover first, middle, last, oversized page index, and empty results.
- **Observed debug timings:** first whole-app headless frame `681,623,936 ns`; median of five subsequent whole-app frames `213,403,168 ns`. These measurements include the rest of the application frame, are host/debug-build specific, and do not establish release latency or native presentation performance.
- **Full Rust suite:** 139 passed, 0 failed, 3 ignored.
- **Retained Clinton topology tests:** 2 passed; 48 sampled groups, 47 pairs, 1,315 represented records, crossings reduced `23 -> 3`. This is structural topology/UI evidence, not email-content analysis.
- **Workspace check:** PASS, exit 0.
- **Optimized release build:** PASS, locked and offline; version `0.1.0`; binary SHA-256 `edae13adb26e14c533df0dc36754a755b49172f1c03f15ab72afa3c092c3086c`.
- **Formatting and whitespace:** `cargo fmt --all -- --check` PASS; `git diff --check` PASS.

## Clinton and Qwen evidence boundary

The Clinton SQL/replay and redacted topology result remains `PASS_BOUNDED` in the [Clinton/Qwen evidence ledger](../sql-automation/CLINTON-CORPUS-QWEN-EVIDENCE-LEDGER-01-20261129.md). Clinton PDF extraction completeness and human content review are not established. Clinton PDF content inference with Qwen remains `BLOCKED_GPU_UNAVAILABLE`; no accepted Clinton email-content result exists. The separate ten-document NARA Qwen batch does not establish Clinton processing. This UI change does not alter those findings.

## Remaining acceptance

- **Native pointer/UI acceptance:** BLOCKED in the current environment; headless widget interaction does not prove desktop input or visual quality.
- **GPU/Qwen Clinton content processing:** BLOCKED as recorded in the ledger.
- **Next action:** Run native sidebar paging/selection review in a working desktop session; keep it separate from corpus inference acceptance.
