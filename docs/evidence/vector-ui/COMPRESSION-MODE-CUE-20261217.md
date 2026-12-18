# Topology compression policy cue — 2026-12-17

## Handoff

- **Task / owner:** make the graph-theoretic screen-compression mode legible in the topology controls / Codex.
- **Baseline:** `57cd0982fb754861babe79373a1f957eb239392c` on `codex/ui-00-chart-nested-conditions`.
- **Changed paths:** `src/main.rs`, `README.md`, this report, and focused/full-suite logs.
- **Scope:** distinguish bounded screen compression from SCC-preserving mode at a glance; verify both labels in the existing 10k-vertex / 100k-arc production canvas interaction.

## Change

The toolbar retains the **Preserve SCCs** checkbox and uses its existing heading to show the active policy:

- `TOPOLOGY · BOUNDED` when screen groups may combine distinct SCCs.
- `TOPOLOGY · STRICT SCC` when cross-SCC merges are disabled.

The heading hover and checkbox hover describe the reachability limits. The cue occupies the existing heading, so it does not consume another toolbar control slot.

## Verification

| Check | Result |
|---|---|
| Initial full optimized suite with a separate status widget | **FAIL**, 335 passed / 1 failed / 26 ignored. The narrow-chart pager test expected `community_graph_edge_offset = 240` after clicking **More ties →**, but got 0. The additional widget widened the toolbar and made the pager interaction unreachable. First-failure log SHA-256: `4fd60f4b80e8a7d2b6c681d87082fc47daa93d29ed8348027b19f8ba32ee807c`. |
| Focused debug regression after moving the policy into the existing heading | **PASS**, `tests::headless_ui_drives_geodesic_and_detected_community_actions`, 1 passed / 0 failed. This verifies the 240-item paging action still works. |
| Full optimized offline suite after the layout fix | **PASS**, 336 passed / 0 failed / 26 ignored, 32.06 seconds. Raw log SHA-256: `05e20ac566d8aa8e7e4a0e82d569fa2b3f77344ce7266d34e7cdceebbd612d61`. |
| Final optimized production interaction | **PASS**, 10k SCCs / 100k one-way arcs. Verifies `TOPOLOGY · BOUNDED`, `TOPOLOGY · STRICT SCC`, 4-node bounded view, 10k-node strict view, 2,180-node zoomed viewport, and edge paging. Bounded max canvas frame 6.829 ms; strict first complete 3.572 ms / warmed 1.704 ms; zoomed max transition 0.742 ms; tie pages 1.633 / 1.857 ms. Test execution 7.40 seconds. Raw log SHA-256: `705b661efcb939700e0febfd1f78a656f15e9b0d08ceb2c667b6861b264f6dce`. |
| Final optimized 100k-entity / 1m-link quotient stress | **PASS**, 10k hierarchy communities → 46 visible nodes and 47/47 selected quotient edges painted and center-matched. Maximum preparation frame 5.817 ms; maximum warmed frame 0.765 ms. Forced 10k-group folding conserved 99,980 of 100,000 endpoint pairs, 49,999,996 records, and 9,998 cut members inside 2 screen groups / 1 edge. Raw log SHA-256: `ac82be482e3826b544865ce2f85ce992411099dd67ea95436c8e427604237af7`. |
| `cargo fmt --all -- --check` and `git diff --check` | **PASS**, exit 0 after the fix. |

Raw output: [initial full-suite failure](COMPRESSION-MODE-CUE-FULL-RELEASE-FIRST-FAIL-20261217.log), [full-suite retry](COMPRESSION-MODE-CUE-FULL-RELEASE-RETRY-20261217.log), [10k/100k debug interaction](COMPRESSION-MODE-CUE-10K-100K-DEBUG-20261217.log), [final optimized 10k/100k interaction](COMPRESSION-MODE-CUE-10K-100K-FINAL-RELEASE-20261217.log), and [optimized 100k/1m quotient stress](COMPRESSION-MODE-CUE-100K-1M-FINAL-RELEASE-20261217.log).

## Remaining acceptance

- **PASS:** both active policies are visible in the real toolbar and asserted through the production headless interaction.
- **PASS:** the added policy cue no longer breaks tie paging; the full optimized suite and final large production interaction pass.
- **PASS:** exact endpoint-pair, record, and cut-member accounting under forced 100k/1m quotient screen compression.
- **OPEN:** native desktop readability.
- **NOT VERIFIED:** Clinton-corpus reachability and proxy-rank retention; the retained corpus/share is unavailable in this session.

This change clarifies the graph-theory policy presented to analysts. It does not alter merge behavior or claim that bounded compression preserves reachability, shortest paths, or centrality.
