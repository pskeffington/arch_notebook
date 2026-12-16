# Analyst detail and Connections scale QA — 2026-12-15

**Task / owner:** large-scale notebook UI QA / Codex orchestrator

**Branch:** `codex/ui-00-chart-nested-conditions`

**Tested product source:** `f5bda2616c1147f5398bf6d45c1320700e535221`, release test executable SHA-256 `6bba14d03ec6fd9cef2bc58e71548da5bc4646156e5e6d7f165aeec437fa59f7`. Checkout HEAD when these focused runs were made was `bf73ddea692a816be59de633285b4df9490ec439`; `git diff --exit-code f5bda2616c1147f5398bf6d45c1320700e535221..HEAD -- src` passed, confirming product sources match the test binary.

## Acceptance

| Scenario | Result |
|---|---|
| Connections overview: 10,000 entities, 1,000,000 records, 5,000 pairs | **PASS** — staged loading; first frame 12.281 ms, first ready frame 7.708 ms, warm cached median 3.409 ms; 18 pair actions visible/virtualized. Filter replacement and pair-record opening are covered by the test. |
| Selected hub detail: 10,000 entities, 100,000 records, 9,999 distinct neighbors | **PASS** — collapsed detail avoids the record scan; expansion completes in 384.289 ms over 90 progress frames; worst update 6.435 ms; cached frame median 4.103 ms. |
| Path record inspector with 100,000 parallel records | **PASS** — bounded record inspector regression passes; test runtime 0.46 s. |
| Actual native pointer/keyboard interaction | **NOT VERIFIED** — current host X11 input injection is unavailable; headless UI events do not substitute for native pointer acceptance. |

Raw focused release outputs:

- [Connections overview](CONNECTIONS-OVERVIEW-10K-1M-CURRENT-20261215.log)
- [Selected hub detail](SELECTED-HUB-DETAIL-10K-100K-CURRENT-20261215.log)
- [Path record inspector](PATH-RECORD-INSPECTOR-100K-CURRENT-20261215.log)

Each test was invoked on the built executable with its exact `tests::<name>` filter, `--exact --nocapture --test-threads=1`. The tests run the production egui UI using headless frame/input events. They do not measure native GPU/compositor latency or replace analyst pointer review.
