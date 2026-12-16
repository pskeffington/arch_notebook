# Current-head topology compression and worker QA — 2026-12-15

**Task / owner:** large-scale topology UI QA / Codex orchestrator

**Branch / source commit:** `codex/ui-00-chart-nested-conditions` / `b21336c4918f731b7eb09e4d0cf01e2abf1a88eb`

**Scope:** release-profile synthetic tests for the production community quotient renderer and production proximity-analysis worker at 100,000 entities and 1,000,000 relationship records.

**Source SHA-256:** `src/main.rs` `9ff87e419823acb9f16bf3850c865da731f6e11339dc9ca8f0781a8b90af65db`; `src/community.rs` `265134d846041191dd14f43f9a500ad9a4dcb868f775fd604698ddf774025f25`.

## Build provenance

Built the locked, offline release test target from this worktree:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-validation-target cargo test --release --locked --offline --no-run
```

Result: **PASS**, exit 0; finished in 8m 52s. Test executable SHA-256: `6bba14d03ec6fd9cef2bc58e71548da5bc4646156e5e6d7f165aeec437fa59f7`.

The built executable ran the full release suite with `--test-threads=1`: **PASS**, 282 passed, 0 failed, 22 ignored, 35.21 s. Raw output: [`FULL-RELEASE-SUITE-100K-1M-CURRENT-20261215.log`](FULL-RELEASE-SUITE-100K-1M-CURRENT-20261215.log).

## Acceptance

| Scenario | Result |
|---|---|
| Dense quotient compression, 100k entities / 1m links / 10k generated communities | **PASS** — 113 displayed nodes, 240 displayed edges; 6.766 ms maximum preparation frame, 0.206 ms dense-overview phase, 1.955 ms maximum warmed frame. |
| Production proximity worker and bounded map, 100k entities / 1m links | **PASS** — all 100k entities reachable; 88,959 groups, 866,169 interactions, 100k proxy candidates; 48 groups / 48 interactions sampled; 5.282 ms maximum complete frame, below the 16.667 ms test target. |
| High-zoom chart refresh, 100k entities / 1m links, 3 repeated runs | **PASS** — latest complete geometry in 12.379–15.423 ms; maximum 20-step zoom frame 3.153–4.147 ms; 34,998 visible entities and 1,533 rendered shapes each run. |
| Native GPU/compositor timing and pointer/visual review | **NOT VERIFIED** — these are headless CPU tests. |
| Real Clinton corpus topology | **NOT RUN** — the required mounted corpus is absent in this environment; synthetic fixtures do not substitute for it. |

The stress commands used the built executable above, each with `--ignored --exact --nocapture --test-threads=1` and the named test filter:

```sh
<test-executable> tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links --ignored --exact --nocapture --test-threads=1
ARCH_NOTEBOOK_TOPOLOGY_100K_1M_FRAME_BUDGET=1 <test-executable> tests::million_link_topology_analysis_runs_in_worker_and_renders_bounded_map --ignored --exact --nocapture --test-threads=1
```

Raw measurements are retained in [`TOPOLOGY-QA-100K-1M-CURRENT-20261215.log`](TOPOLOGY-QA-100K-1M-CURRENT-20261215.log) and [`PROXIMITY-QA-100K-1M-CURRENT-20261215.log`](PROXIMITY-QA-100K-1M-CURRENT-20261215.log).

The three high-zoom refresh runs are in [`HIGH-ZOOM-100K-1M-CURRENT-20261215.log`](HIGH-ZOOM-100K-1M-CURRENT-20261215.log).

## Findings and next work

The tested graph view uses a community quotient with graph-aware screen contraction. Candidate contractions are adjacent vertices in the same screen cell; the deterministic greedy pass requires positive directed modularity gain and non-worsening defined conductance. Bridge and articulation vertices, proxy anchors, and maximum-core representatives receive protection. Directional arcs and record/pair totals remain aggregated for inspection. The 100k/1m production cases pass the current headless frame target.

This is not a formal cut sparsifier or an optimal modularity partition. The fixed candidate ordering is a bounded heuristic; performance and topology quality remain sensitive to graph shape. Continue with repeated runs under competing load, native GPU/pointer review, and fresh Clinton-corpus validation when its share is mounted.

The release app's current native startup render is recorded separately in [NATIVE-RENDER-10K-CURRENT-20261215](NATIVE-RENDER-10K-CURRENT-20261215.md). It confirms initial case rendering, but X11 input is unavailable here, so it does not verify the Detect communities action or compressed-graph interaction.
