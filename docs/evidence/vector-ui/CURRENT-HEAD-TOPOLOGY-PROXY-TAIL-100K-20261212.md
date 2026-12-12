# Current-head topology proxy label visibility at 100k entities

## Outcome

**PASS — tail proxy labels remain reachable in the production analysis pane.** The release-mode test rendered the production chart/analysis frame with 100,000 entities and eight proxy entities positioned at the end of the entity vector. It scrolled to the **CROSS-GROUP PROXIES** section and verified the final proxy's label (`Scale entity 99999`) was visible. The entity index cache held all 100,000 IDs for the current chart and revision.

Twenty warm frame-build samples at a 1440×1600 viewport:

| Metric | Result |
| --- | ---: |
| Minimum | 2.256 ms |
| Median | 2.850 ms |
| Mean | 3.135 ms |
| p95 | 4.963 ms |
| Maximum | 5.397 ms |

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline topology_analysis_panel_resolves_tail_proxy_labels_at_scale -- --ignored --nocapture
```

Observed result: exit `0`; 1 passed, 0 failed, 0 ignored, 224 filtered; test duration 0.25 s.

- **Task:** Large-scale graph UI/UX QA
- **Owner:** `/root` (single-session verification; no independent reviewer)
- **Source commit:** `791d512e07f7e6374a2afcfd9b9d84ef57877ff7`
- **Input:** generated synthetic entity list; no external or production data.

## Limits

This verifies headless egui text visibility and frame construction. It does not verify physical scroll behavior, native GPU/compositor presentation, semantic correctness of proxy ranking, or the Clinton mailbox corpus.
