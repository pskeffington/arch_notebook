# Arch Notebook GUI QA review checklist

Use the bundled fictional correctness chart for canvas, route, and method-card checks. Then launch `./run.sh --fixture community-review` for community exploration and findings delivery. Both cases are fictional. The package launches with isolated XDG data/config/cache directories and, by default, a bubblewrap network namespace. `--allow-app-network` uses host networking and does not provide network isolation. The run report records package checks separately from native UI review.

## Native review

- [ ] Window opens and remains responsive for the review session.
- [ ] Correctness chart shows all 8 entities and 8 relationship records.
- [ ] Self-loop and parallel/reversed links are visible as separate records.
- [ ] Selecting each coincident-position relationship resolves to the intended record.
- [ ] Analysis Method Card updates when switching charts or changing relevant graph data.
- [ ] Copy action copies only the documented summary/method metadata.
- [ ] Quick open finds **Fit chart**; Ctrl/Command+0 frames all eight entities.
- [ ] Resize, zoom, pan, and Fit all remain usable; no critical controls are obscured.
- [ ] No crash, unresponsive window, or unexpected data write occurred.

## Community exploration and results delivery

Run the community workflow against `community-review.case.json` (12 entities, 22 relationship records):

- [ ] **Detect communities** shows an explicitly exploratory partition and does not label it as a verified real-world group.
- [ ] The review case shows three detected communities. Cross-community summaries show two community-pair rows totaling four records and three distinct endpoint pairs; direction totals reconcile to three directed and one undirected record.
- [ ] Select each displayed community pair and inspect its exact records. The visible records, endpoint entities, and direction match the summary; **Show both groups** focuses the corresponding members.
- [ ] Save the reviewed fixture copy, then export an analyst packet from that saved copy with default options. `finding.md` reports 12 entities and 22 relationship records, includes community and cross-community summaries, and keeps entity names/IDs redacted. `network.svg` parses and shows the same 12 entities and 22 records.
- [ ] Confirm the saved case copy and the committed fixture remain unchanged by packet export; record the packet source-case SHA-256 from the JSON response.

## Dense topology and quotient drilldown

From the repository checkout, build the debug app, then generate and launch a deterministic fictional dense chart (10,000 entities / 100,000 relationship records):

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --locked --offline

python3 -B scripts/generate-chart-fixtures.py \
  --family dense --nodes 10000 \
  --output /tmp/arch-notebook-native-dense-10k-100k.case.json

XDG_DATA_HOME=/tmp/arch-notebook-dense-review-data \
XDG_CONFIG_HOME=/tmp/arch-notebook-dense-review-config \
XDG_CACHE_HOME=/tmp/arch-notebook-dense-review-cache \
/tmp/arch-notebook-target/debug/arch-notebook \
  --open-case /tmp/arch-notebook-native-dense-10k-100k.case.json \
  --open-topology
```

- [ ] **Initial topology render:** case pane reports 10,000 entities and 100,000 records; topology status exposes graph LOD, hierarchy Q, screen Q, and tie/page scope. Review glyph bounds for overlap or clipping at the current window size.
- [ ] **Parent hover and drilldown:** hover a visible parent/tile and verify its member and internal-tie summary; click it and confirm the focused graph scope changes and the selected members are represented. Check boundary pair, record, and direction totals against the focus summary.
- [ ] **Navigation and recovery:** pan and zoom, toggle **Preserve SCCs** and edge detail, then return to the overview. Confirm the chart remains responsive and the source case is unchanged.
- [ ] **No unexpected writes:** close without saving and compare the generated source-case SHA-256 with the pre-launch value.

This review complements the automated 100k/1m quotient and click tests; it does not assume that headless pointer-event tests establish native readability.

Record each result in `manual-review.json` (copy `manual-review.template.json`) using only `PASS`, `FAIL`, `BLOCKED`, or `PENDING`; include no real case content or free-form notes. The community and packet statuses apply to the `community-review` launch. Attach screenshots only after checking that the image contains no personal or sensitive data.

## Interpretation

Package hash, binary digest, fixture counts, and startup status are automated evidence. They do not prove UI usability. Qwen feedback is advisory; it does not change a `BLOCKED` or `PENDING_HUMAN_REVIEW` status to `PASS`.
