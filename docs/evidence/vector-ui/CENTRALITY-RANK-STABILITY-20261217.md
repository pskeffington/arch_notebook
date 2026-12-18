# Proxy centrality rank retention under screen contraction — 2026-12-17

## Handoff

- **Task / owner:** measure rank changes among source entities that remain singleton screen nodes / Codex implementer.
- **Baseline:** `146f6cf3b7e52a536c79cf2978a9a0eb4d84b375` on `codex/ui-00-chart-nested-conditions`.
- **Scope:** test-only directed motif and rank metric in `src/main.rs`; runtime scores and compression remain unchanged.
- **Source digest:** `src/main.rs` SHA-256 `53d2f755c2b0e8977b523639ff85e5acae8419ee7492b982147addee3911ec8d`.
- **Metric:** exact all-source directed Brandes scores from the app helper; Spearman rank correlation with average ranks for ties; top-four intersection among singleton nodes. Source and quotient scores are ranked within their own graph. Folded members are excluded rather than assigned an invented group score.

## Fixture and result

The eight-node directed broker mesh contracts vertices 0 and 1 into one screen node. Six other vertices remain singletons. Among those singletons, source-vs-quotient score ordering has Spearman **ρ = 0.853**. The source and quotient top-four sets retain **3/4** entities. In particular, source vertex 4 outranks vertex 7 before contraction, while their screen-quotient centralities reverse that order.

A separate 10,000-vertex directed chain contracts just the two middle vertices. Among the 9,998 surviving singleton vertices, sampled Brandes (64 deterministic sources) yields Spearman **ρ = 0.999938** and top-four retention **3/4**. Thus a very high global rank correlation can still miss one analyst-relevant top-four candidate.

Four additional directed motifs exercise hub, articulation, chain, and diamond-hub structures:

| Motif | Singleton candidates | Spearman ρ | Top-four retention |
|---|---:|---:|---:|
| Hub fan contracted into hub group | 6 | 0.904 | 3/4 |
| Articulation with exact twin branches merged | 7 | 1.000 | 4/4 |
| Broker chain with local contraction | 6 | 1.000 | 4/4 |
| Diamond hub contracted with first branch | 7 | 0.972 | 4/4 |

Focused matrix output: [motif rank log](CENTRALITY-RANK-STABILITY-MOTIFS-DEBUG-20261217.log).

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

The 10k focused test passed in 0.19 seconds; raw output: [10k rank log](CENTRALITY-RANK-STABILITY-10K-DEBUG-20261217.log). Four-motif matrix test: **1 passed**. Full-suite command observed exit code: **0**. Result: **335 passed, 0 failed, 26 ignored**, 263.27 seconds. Raw output: [full debug suite log](CENTRALITY-RANK-STABILITY-FULL-DEBUG-20261217.log).

## Limits and next work

These fixtures demonstrate rank reversal on a small broker mesh and localized top-four loss on a 10k chain. They do not estimate stability across broad graph families, top-k values beyond four, dense communities, hubs, or the Clinton corpus. The retained case at `/home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json` was absent, and no NFS/SMB mount was active during this run, so corpus rank retention is **NOT VERIFIED**. The app retains source-graph proxy scores on visible anchors; these quotient measurements are diagnostic and are not a replacement ranking. Extend the fixture matrix and run it against the retained Clinton case when available before drawing general conclusions.
