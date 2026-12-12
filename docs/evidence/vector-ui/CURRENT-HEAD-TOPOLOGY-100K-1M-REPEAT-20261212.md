# Current-head production topology stress repeat — 100k entities / 1m links

## Outcome

**PASS, with a near-budget frame observed.** The release-mode production topology worker and bounded analysis panel completed three consecutive generated 100,000-entity / 1,000,000-link runs. Each run reached 100,000 nodes and produced 88,959 groups, 866,169 group interactions, and 100,000 proxies. The UI displayed a bounded sample of 48 groups and 48 interactions.

| Run | Worker elapsed | Topology poll max | Complete frame max |
| --- | ---: | ---: | ---: |
| 1 | 4,478.057 ms | 3.659 ms | 16.363 ms |
| 2 | 4,370.119 ms | 3.869 ms | 9.455 ms |
| 3 | 4,323.592 ms | 7.073 ms | 11.762 ms |

The acceptance target in the test is 16.700 ms. All observed frames remained below it; the smallest margin was 0.337 ms in run 1. Run-to-run timing varied, so this is a headless CPU stress result, not a native desktop/GPU guarantee.

## Reproduction

Run three times:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline million_link_topology_analysis_runs_in_worker_and_renders_bounded_map -- --ignored --nocapture
```

All three commands exited `0`; each focused test reported 1 passed, 0 failed, 222 filtered. The test runs entirely on generated synthetic data.

## Limits

This measures the production worker, headless egui update, and tessellation path. It does not measure physical compositor presentation, GPU rendering, or performance on the Clinton mailbox corpus.
