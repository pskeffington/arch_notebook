# Large import and topology QA — 2026-11-29

## Handoff

- **Task / owner:** large-case import, graphing, and UI-path QA / Codex session.
- **Baseline:** branch `codex/ui-00-chart-nested-conditions`, source `dd7c8956a1b2866377942fde351418379e01dc77`; clean worktree and remote tracking ref matched before testing.
- **Scope:** offline Rust unit suite, 10,000-entity synthetic topology workloads, CPU geometry and community-layout production benchmarks, 7,121-row SQL scale capture/replay, and debug/release build gates. Synthetic fixtures contain fictional data only and live under `/tmp`.
- **Changed product paths:** none. This entry records observed QA evidence.

## Results

| Gate | Result | Evidence |
| --- | --- | --- |
| Formatting | **PASS** | `cargo fmt --all -- --check`, exit 0. |
| Rust tests | **PASS** | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline`, exit 0: 119 passed, 0 failed, 3 ignored. Ignored tests require the locally retained Clinton case. |
| Workspace check / debug build | **PASS** | `cargo check --locked --offline` and `cargo build --locked --offline`, target directory `/tmp/arch-notebook-target`, exit 0. |
| Optimized release build | **PASS** | `cargo build --release --locked --offline`, target directory `/tmp/arch-notebook-target`, exit 0. |
| Dense topology at chart-vector production path | **PASS** | `scripts/generate-chart-fixtures.py --family dense --nodes 10000` produced 10,000 entities and 100,000 relationship records. Fixture SHA-256: `8f7127eee91ab5ea912e0865755202f3b05b35d0347012774c056ddd948318a8`. `arch-notebook --benchmark-chart-vectors ... --iterations 5` exited 0; all 100,000 records had valid endpoints and were visible to the CPU geometry path; median frame preparation plus pointer-pick was 802,897,450 ns (debug profile). |
| Community grouping/layout at 10k scale | **PASS** | `arch-notebook --benchmark-community-layout ... --iterations 1 --samples 3` exited 0 on the same 10k/100k fixture; detected 4,462 communities. Median G0 connectivity layout was 12,106,787 ns; median community force layout was 145,142,266 ns. |
| Disconnected topology fixture generation | **PASS** | `scripts/generate-chart-fixtures.py --family disconnected --nodes 10000` produced 10,000 entities, 20,000 relationship records, and 9 weak components. SHA-256: `c992763516c22eef34cfbf069c6b612aba7a491f2824dccf667503eb98c3f565`. This run validated deterministic fixture generation; no separate renderer benchmark was run on this fixture. |
| SQL large-import/capture workflow | **PASS** | `python3 scripts/test-sql-scale-acceptance.py --binary /tmp/arch-notebook-target/debug/arch-notebook`, exit 0: 7,121/7,121 relationship rows, 1,500 endpoint entities, 7,121 distinct composite record IDs, zero skipped rows, two snapshots, deliberate confidence decline detected, atomic case persistence, nullable attributes handled, and source DB unchanged during both captures. Baseline/current capture durations: 397/550 ms. |
| Real Clinton corpus rerun | **BLOCKED** | Clinton case file was not found at the previously documented local path or in the checked accessible candidate roots. Three Clinton-dependent Rust tests remained ignored. Historical Clinton acceptance evidence remains in `docs/evidence/sql-automation/CLINTON-CORPUS-QA-c653f31-20261128.md`; it is not a result from this source checkpoint. |
| Interactive desktop visual/input review | **NOT MEASURED** | Headless production-pane UI regression passed in the Rust suite, but this run did not inspect a live desktop window, pointer interaction, GPU presentation, or input-to-display latency. |

## Commands and observations

All successful commands above exited 0. Two exploratory benchmark invocations exited 1 because they intentionally used values below the CLI minimum; corrected invocations used 5 vector iterations and 1 layout iteration with 3 samples. No code defect or reproducible product failure was found, so no product code was changed.

## Acceptance

Large synthetic workload and SQL scale gates: **PASS**. Full real-corpus/UI release validation: **BLOCKED / NOT MEASURED** for the reasons above. Next action: restore the retained Clinton case file to the documented local QA path and run `scripts/test-clinton-corpus-acceptance.py` against the exact candidate; then complete interactive desktop visual/input review when the native session is available.
