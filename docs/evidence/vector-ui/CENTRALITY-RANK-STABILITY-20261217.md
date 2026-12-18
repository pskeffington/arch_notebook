# Proxy centrality rank retention under screen contraction — 2026-12-17

## Handoff

- **Task / owner:** measure rank changes among source entities that remain singleton screen nodes / Codex implementer.
- **Baseline:** `146f6cf3b7e52a536c79cf2978a9a0eb4d84b375` on `codex/ui-00-chart-nested-conditions`.
- **Scope:** test-only directed motif and rank metric in `src/main.rs`; runtime scores and compression remain unchanged.
- **Source digest:** `src/main.rs` SHA-256 `78ee45cc59287ad77e53004aa8d7832477fc16deb931c917094842ea40ab69e8`.
- **Metric:** exact all-source directed Brandes scores from the app helper; Spearman rank correlation with average ranks for ties; top-four intersection among singleton nodes. Source and quotient scores are ranked within their own graph. Folded members are excluded rather than assigned an invented group score.

## Fixture and result

The eight-node directed broker mesh contracts vertices 0 and 1 into one screen node. Six other vertices remain singletons. Among those singletons, source-vs-quotient score ordering has Spearman **ρ = 0.853**. The source and quotient top-four sets retain **3/4** entities. In particular, source vertex 4 outranks vertex 7 before contraction, while their screen-quotient centralities reverse that order.

The exact displayed score vectors for singleton vertices 2–7 are:

```text
source:   [0, 83333333, 47619048, 333333333, 166666667, 35714286]
quotient: [0, 50000000, 0, 400000000, 233333333, 50000000]
```

Targeted command:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::screen_quotient_centrality_rank_audit_measures_singleton_retention -- --exact --nocapture
```

Observed exit code: **0**, 1 passed. Raw focused output: [rank fixture log](CENTRALITY-RANK-STABILITY-DEBUG-20261217.log). Full command:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline -- --test-threads=1
```

Observed exit code: **0**. Result: **333 passed, 0 failed, 26 ignored**, 262.51 seconds. Raw output: [full debug suite log](CENTRALITY-RANK-STABILITY-FULL-DEBUG-20261217.log).

## Limits and next work

This fixture demonstrates that contraction can change proxy ordering. It is one small motif and does not estimate stability across graph families, sampled Brandes sources, top-k values beyond four, or the Clinton corpus. The app retains source-graph proxy scores on visible anchors; these quotient measurements are diagnostic and are not a replacement ranking. Extend the fixture matrix across chains, articulation brokers, dense communities, hubs, and realistic imports before drawing general conclusions.
