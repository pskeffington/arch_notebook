# One-million parallel-record chart and inspector recheck — 2026-12-11

## Handoff

- **Task / owner:** Continue large-scale UI and UX stress testing / Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook`, `codex/ui-00-chart-nested-conditions`.
- **Source commit:** `5dde9b625278de580df372b545b06751e3c234c1`.
- **Scope:** Re-run the opt-in million-record chart and linked-row inspector stress test, then recheck the synthetic contact-topology pane.
- **Data:** Synthetic in-memory chart data only. No real email corpus or source files were read or modified.

## Results

| Gate | Result | Evidence |
| --- | --- | --- |
| One million parallel records, production Chart and linked-row expansion | **PASS** | Optimized headless test passed. It retained all 1,000,000 records, selected exact record `PARALLEL-0500000`, showed the sampled-route count, and completed the expansion in 2,675.832 ms over 360 progress frames. Maximum measured progress frame was 11.611 ms. Initial Chart frame was 3.590 ms; maximum-zoom and all-label frame samples were at most 1.859 ms. [Raw output](artifacts/CHART-1M-PARALLEL-RECORDS-RECHECK-20261211.log). |
| 2,813-entity / 6,173-record production grouped-topology pane | **PASS** | The production UI action and pane rendering test passed in optimized mode, including its 17 groups, 2,809 reachable entities, four isolates, and broker-group assertions. [Raw output](artifacts/CHART-1M-PARALLEL-RECORDS-RECHECK-20261211.log). |
| Native GPU/compositor and real-corpus presentation | **OPEN** | These are headless CPU tests over generated data. They do not verify native pointer behavior, GPU presentation, or real-corpus semantics. |

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline one_million_parallel_records_expand_without_blocking_ui -- --ignored --nocapture --test-threads=1
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline clinton_scale_silo_mesh_renders_in_production_analysis_pane -- --nocapture --test-threads=1
```

The million-record run passed the 16.7 ms per-progress-frame CPU target. Its total expansion time varied from earlier runs, so only the measured run above is claimed; the sample is not a native responsiveness measurement.
