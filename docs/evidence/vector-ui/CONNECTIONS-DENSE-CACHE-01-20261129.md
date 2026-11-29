# CONNECTIONS-DENSE-CACHE-01 — 100k record frame-cost repair

## Handoff

- **Task / owner:** Reproduce and reduce repeated dense Connections-page preparation cost / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Baseline source:** `839e0cf7d4e32cb5bccf1cd33b923b355d2de373`.
- **Candidate source:** `69aceab9d54cccddbe11daaca2b996b08c7c782c`.
- **Current candidate source:** `19d68759b56f58a0fd31c9bc0b743b4a236c71dc`.
- **Changed product path:** `src/main.rs`.

## Finding and repair

Viewport virtualization had bounded the painted rows but still recomputed the full filtered/sorted index and pair grouping on every repaint. On a synthetic 10,000-entity / 100,000-record case with 5,000 entity-pair groups, a production Connections frame took 857 ms in one headless debug-profile observation, despite painting only 19 visible pair actions.

The app now caches prepared relationship indices and grouped pair rows by active chart, graph revision, search query, source filter, selected-entity scope, timeline filter/range, pair filter, and sort. Existing graph invalidation clears the cache; view changes lazily prepare groups when needed. Search/filter/sort changes produce a different key. The same change also avoids recomputing entity degree counts on Connections and Link records pages, where that result is unused.

The follow-up UI pass found the Data → Entities pane still rebuilt all row widgets on each repaint and recalculated the full graph degree map. It now virtualizes entity rows, truncates long cell values with full-value hover text, and caches degree counts by active chart and graph revision. The 100k fixture also exercises this pane and verifies scrolling to entity 9,999 and degree-cache reuse/invalidation.

## Acceptance results

| Gate | Result | Evidence |
| --- | --- | --- |
| 100k-record Connections production frame | **PASS, headless stress** | `connections_overview_virtualizes_pairs_and_opens_pair_records`: 10,000 entities, 100,000 records, 5,000 pairs; all records and pairs are counted while 19 visible pair actions are built. |
| Cache reuse | **PASS** | Test asserts the prepared index `Arc` is reused across five unchanged repaint frames. Two debug-profile observations: cold/cached median-style sample 506.5/58.6 ms and 579.9/71.6 ms. Earlier uncached observation: 857.2 ms. These sequential headless debug measurements are host-specific and not interleaved; they show an observed reduction, not a release latency guarantee. |
| Search-key invalidation | **PASS** | Setting query `PAIR-000001` builds a new one-record result; clearing the query restores all 100,000 rows. The cache index pointer changes for both query transitions. |
| Graph invalidation | **PASS** | The regression calls the production graph invalidation method and verifies the connection-row cache is cleared before the subsequent UI repaint. |
| 10k-entity table virtualization and degree-cache reuse | **PASS, headless stress** | The same 10k-entity / 100k-record production-pane test paints fewer than 100 entity rows, scrolls to `Stress Entity 09999`, verifies degree-count `Arc` reuse, and verifies graph invalidation clears the cache. |
| Pair drilldown and tail access | **PASS** | 2,000-pair overview regression drills into the chosen pair; 10,000 Link records regression reaches record 9,999. |
| Full Rust suite | **PASS** | `CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --locked --offline`: 137 passed, 0 failed, 3 ignored (one stress test extended; total remains 140). |
| Workspace check | **PASS** | `CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo check --locked --offline`: exit 0 on the current candidate. |
| Retained Clinton topology UI | **PASS, bounded** | 2 tests passed on candidate source: 2,813 entities, 6,173 records, 48 sampled groups, 47 pairs, 1,315 represented records, crossings 23→3. Production-frame topology-visible/hidden medians: 73.46/68.76 ms app frame build, 4.18/2.52 ms CPU tessellation. Excludes GPU, compositor, input-to-display, and FPS. Corpus opened read-only. |
| Formatting and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check`: exit 0 on the current candidate. |
| Optimized app build and version | **PASS** | `CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo build --release --locked --offline` completed successfully. Current binary SHA-256 `3a99d021a7d1aef6d320a6cbd1943ac90184daeb37e4385baef8eda0437c5adc`; `--version --json` reports `0.1.0`. |
| Native input and GPU presentation | **BLOCKED / NOT MEASURED** | X11 cannot connect and `/dev/dri` and `/dev/kfd` are absent in this session. |

All new graph fixtures are synthetic and based on the checked-in fictional UI fixture. Clinton testing used the retained case only for the existing topology UI regression; no case or source database was changed. Clinton Qwen email-content inference remains blocked as recorded in the [Clinton/Qwen ledger](../sql-automation/CLINTON-CORPUS-QWEN-EVIDENCE-LEDGER-01-20261129.md).

## Reproduction

```sh
cargo fmt --all -- --check
git diff --check
CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target \
  cargo test --locked --offline
CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target \
  cargo check --locked --offline
ARCH_NOTEBOOK_CLINTON_CASE_PATH=/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json \
  CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target \
  cargo test --locked --offline clinton_case_topology -- --ignored --nocapture
CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target \
  cargo build --release --locked --offline
```

## Handoff status

The Connections and Entities panes now reuse prepared data between unchanged repaint frames and invalidate on the relevant query/filter/sort or graph changes. Debug-profile full-suite, current optimized build, and retained Clinton topology gates pass. Commit `19d68759b56f58a0fd31c9bc0b743b4a236c71dc` is local; push was attempted but DNS lookup for `github.com` failed, so remote sync is **BLOCKED** and the cached remote-tracking ref remains at `b1f1edbf2e4b74b490c23d54244dd13dcf94e782`. Native pointer review, GPU presentation, and Clinton Qwen email-content analysis remain open. The Clinton/Qwen processing scope remains as documented in the [Clinton/Qwen evidence ledger](../sql-automation/CLINTON-CORPUS-QWEN-EVIDENCE-LEDGER-01-20261129.md); this UI stress result does not change its inference status. See the prior [dense Connections table QA](CONNECTIONS-DENSE-VIRTUALIZATION-01-20261129.md) for empty-query repair, row virtualization, and pair drilldown.
