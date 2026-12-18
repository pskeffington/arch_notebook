# Proxy-anchor behavior in screen compression — 2026-12-17

## Handoff

- **Task / owner:** explain graph-theory integration and verify proxy anchor handling during dense screen compression / Codex.
- **Baseline:** `46df8f3242d566a54b25d287edc93c0fc0face18` on `codex/ui-00-chart-nested-conditions`.
- **Scope:** one production-style regression in `src/main.rs` and this evidence note. No runtime merge behavior changed.

## How compression uses graph theory

The notebook has two reductions. First, a directed modularity hierarchy groups entities. Second, viewport compression contracts hierarchy quotient vertices that share a screen cell.

Ordinary screen contractions require a live quotient edge and positive directed Leicht–Newman modularity gain, using exact aggregate arc weights and separate in/out strengths. The candidate must also avoid worsening directed-volume conductance. Protected proxy representatives, bridges, weak ties, articulation-related separators, and certified two-edge cuts constrain candidates. SCC-aware ordering prefers within-SCC candidates; Preserve SCCs forbids cross-SCC contraction. A separate exact-role pass can group disconnected vertices only when their weighted incoming and outgoing contact profiles match; it invents no internal tie. Component tiles are a separate visual summary and do not invent cross-component ties.

These rules do not make compression a general graph sparsifier. Screen modularity reports fit relative to singleton quotient vertices on the same visible-induced graph. Reachability has a bounded audit and a separate strict mode/backbone path. Shortest-path distances and centrality are not generally preserved by screen contractions. The source graph's proxy ranking remains the analyst-facing score; quotient centrality tests are diagnostics, not reassigned group scores.

## Proxy anchor regression

The production-style test `tests::dense_screen_compression_keeps_top_proxy_and_discloses_coarsened_proxy` builds a dense same-cell topology with two ranked proxy entities. It checks that the top-ranked proxy stays a standalone anchor carrying its source-graph score, while a lower-ranked proxy may coarsen with peers, remains included in the proxy count, and is not mislabeled as the surviving anchor or assigned that anchor's score.

Focused command:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_screen_compression_keeps_top_proxy_and_discloses_coarsened_proxy -- --exact --nocapture
```

**PASS**, exit 0; 1 passed, 0 failed, 361 filtered out.

The full-suite command was started:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline -- --test-threads=1
```

The process ended without a retained exit code or `test result` summary. Its log stops while `connections_overview_virtualizes_pairs_and_opens_pair_records` is running. Full suite status is **BLOCKED / INCOMPLETE**, not PASS. The retained output is `/tmp/arch-notebook-proxy-anchor-suite.log` and is not committed because it has no completion record.

## Acceptance and limits

- **PASS:** focused production-style proxy-anchor regression.
- **PASS:** documented current distinction between graph objectives, structural constraints, and visual aggregation.
- **BLOCKED:** full-suite completion evidence; rerun on a host that retains the process and final exit status.
- **NOT VERIFIED:** Clinton-case rank retention. The retained case file and NFS/SMB mount were absent during this session.
- **OPEN:** native desktop readability and a broader graph-family centrality/rank-retention study.

Next, make the graph-theory tradeoffs visible in analyst language: show the merge reason and invariant/caveat per compressed group, then compare source and quotient reachability/centrality on retained real corpora. Do not imply modularity alone proves information preservation.
