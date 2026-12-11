# Topology Analysis tail-proxy labels at 100k entities — 2026-12-11

## Handoff

- **Task / owner:** current-head recheck of analyst-facing topology label lookup at scale / Codex implementation session.
- **Baseline:** `codex/ui-00-chart-nested-conditions`, source `6670d2aecaca3f58dd60542f63a7fe62121bd437`.
- **Scope:** run the opt-in production Analysis-pane test that scrolls to proxy rows placed at the end of a 100k-entity chart, then measure warm app frames.
- **Changed paths:** `README.md`, the Graphify-Labs review addendum, this report, and the raw run log.
- **Data:** synthetic in-memory entity list with eight injected proxy rows; the case has no chart links. No retained Clinton case or source data was opened or changed.

## Acceptance results

| Gate | Result | Evidence |
| --- | --- | --- |
| Production pane reaches the topology section and final proxy label | **PASS** | The test scrolls to `CROSS-GROUP PROXIES`, verifies `Scale entity 99999` is rendered, and checks the revision-matched UUID index contains all 100,000 entities with no position worker pending. Three release-profile runs passed. [Raw runs](artifacts/TOPOLOGY-PROXY-LABELS-100K-20261211.log). |
| Warm production UI frames | **PASS** | Each run measured 20 frames after five initial frames. Median frame builds were 6.768, 6.912, and 6.741 ms; maximums were 8.622, 8.961, and 10.526 ms. [Raw runs](artifacts/TOPOLOGY-PROXY-LABELS-100K-20261211.log). |
| Current optimized suite | **PASS** | The same source tree's serialized full release suite passed 205 tests, with 13 ignored; see [full release log](artifacts/CHART-ZOOM-REFRESH-FULL-RELEASE-20261211.log). |
| Native visual review / real graph topology | **OPEN** | This test injects proxy analysis over 100k entities without chart links. It measures headless CPU frame construction and label/index behavior only; it does not validate native presentation or proxy correctness on a real imported graph. |

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target \
  cargo test --release --locked --offline \
  topology_analysis_panel_resolves_tail_proxy_labels_at_scale \
  -- --ignored --nocapture --test-threads=1
```

## Handoff status

Tail proxy labels remain reachable and responsive at 100k entity-index scale in the synthetic production-pane test. The broader large-scale UI goal remains active; native display/input acceptance and real imported topology validation are still needed.
