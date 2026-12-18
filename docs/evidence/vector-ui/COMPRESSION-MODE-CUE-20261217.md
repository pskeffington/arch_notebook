# Topology compression policy cue — 2026-12-17

## Handoff

- **Task / owner:** make the graph-theoretic screen-compression mode legible in the topology controls / Codex.
- **Baseline:** `57cd0982fb754861babe79373a1f957eb239392c` on `codex/ui-00-chart-nested-conditions`.
- **Changed paths:** `src/main.rs`, `README.md`, this report, and the debug/release production-test logs.
- **Scope:** distinguish bounded screen compression from SCC-preserving mode at a glance; verify both labels in the existing 10k-vertex / 100k-arc production canvas interaction.

## Change

The toolbar retains the **Preserve SCCs** checkbox and now shows a nearby state label:

- `BOUNDED · SCC MIXING POSSIBLE` when screen groups may combine distinct SCCs.
- `CROSS-SCC MERGES OFF` when SCC preservation is enabled.

The status label hover explains that SCC grouping alone does not guarantee every reachability property: the reduction also needs complete bounded graph data and supported conditions. Bounded mode points analysts to per-node SCC counts and the reachability audit.

## Verification

| Check | Result |
|---|---|
| `cargo fmt --all` and `git diff --check` | **PASS**, exit 0 before focused runs. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::production_quotient_overview_condenses_one_way_sccs_and_discloses_mixed_groups -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 1 passed / 0 failed. The production headless interaction verifies both policy labels on 10k SCCs / 100k one-way arcs, bounded compression to 4 nodes, strict view at 10k nodes, and the 2,180-node zoomed viewport. Raw log SHA-256: `281f028aa975252b3e0e86c678dd0c077cbaeac43eba636bf0977470fea34b2c`. |
| Debug frame diagnostics | **NOT PERFORMANCE ACCEPTED**: cold bounded canvas 41.758 ms; strict first complete frame 26.737 ms; tie-page frames 21.528 / 18.889 ms; warmed strict frame 14.916 ms; strict zoomed warm max 8.138 ms. These are debug results and do not establish optimized deployment performance. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::production_quotient_overview_condenses_one_way_sccs_and_discloses_mixed_groups -- --ignored --exact --nocapture --test-threads=1` | **PASS**, exit 0, 1 passed / 0 failed. Optimized maximum canvas frames: bounded 6.509 ms, strict 5.881 ms first complete / 1.822 ms warmed, zoomed strict 1.621 ms maximum transition; tie pages 2.056 / 2.147 ms. Release compile plus test took 3m 19s; test execution 7.62s. Raw log SHA-256: `ca3355287d3fd37147479bc624a4d7d941fdd332dce0ddba0cccc5a13bd2d082`. |

Raw output: [10k/100k debug log](COMPRESSION-MODE-CUE-10K-100K-DEBUG-20261217.log) and [optimized 10k/100k log](COMPRESSION-MODE-CUE-10K-100K-RELEASE-20261217.log).

## Remaining acceptance

- **PASS:** both active policies are visible in the real toolbar and asserted through the production headless interaction.
- **PASS:** optimized 10k/100k frame timing in this run; native desktop readability remains open.
- **NOT VERIFIED:** Clinton-corpus reachability and proxy-rank retention; the retained corpus/share is unavailable in this session.

This change clarifies the graph-theory guarantee presented to analysts. It does not alter merge behavior or claim that bounded compression preserves reachability, shortest paths, or centrality.
