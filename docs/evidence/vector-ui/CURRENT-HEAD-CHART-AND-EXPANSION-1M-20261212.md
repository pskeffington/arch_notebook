# Current-head million-record chart and selected-node expansion

## Outcome

**PASS.** The release-mode UI stress scenario rendered a chart with two entities and 1,000,000 parallel relationship records, picked a sampled route by exact record identity, exercised zoom and all-label disclosure, then expanded the selected node to all 1,000,000 inspectable records.

| Measurement | Result |
| --- | ---: |
| Initial chart frame | 3.870 ms |
| Settled chart frame | 0.608 ms |
| Default sampled routes | 96 |
| Maximum-zoom sampled routes | 600 |
| Maximum-zoom settled frame | 2.475 ms |
| All-label settled frame | 1.888 ms |
| Selected-node full expansion | 1,068.417 ms |
| Expansion progress frames | 245 |
| Maximum expansion UI update | 4.945 ms |
| Neighbor entities / accessible records | 1 / 1,000,000 |

## Provenance and reproduction

- **Task:** Large-scale graph and UI/UX QA
- **Owner:** `/root` (single-session verification; no independent reviewer)
- **Source commit:** `56ed70f806de66c619f87f46fe73c676f57400b3`
- **Input:** generated synthetic chart with deterministic parallel record IDs; no external or production data.

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline one_million_parallel_records_expand_without_blocking_ui -- --ignored --nocapture
```

Observed result: exit `0`; 1 passed, 0 failed, 0 ignored, 224 filtered; test duration 2.59 s.

## Limits

This checks headless egui update and tessellation plus full record expansion on synthetic data. It does not measure native compositor/GPU presentation or behavior on the Clinton mailbox corpus.
