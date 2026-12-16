# Full debug suite recheck — 2026-12-16

## Latest current-source run

**Branch / source commit:** `codex/ui-00-chart-nested-conditions` / `a04d9529245f858861ac44d5495838f713cac132`

Command:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline
```

**PASS**, exit code 0. Result: **294 passed, 0 failed, 22 ignored**, 0 measured, 0 filtered; suite time 95.75 seconds. This run includes the SCC mutual-reachability oracle for all directed graphs through four vertices, the iterative 100k-vertex chain, quotient hierarchy fallback and page-invariance checks, and all other default debug tests. The 50k-entity / 500k-relationship case-open UI test passed.

The 22 ignored tests remain opt-in or fixture-dependent. In particular, the locally retained Clinton corpus is absent, so fresh corpus processing was not part of this run. Native visual/GPU acceptance and opt-in release-scale gates remain separate.

## Optimized release-profile run

**Branch / source commit:** `codex/ui-00-chart-nested-conditions` / `e957b34ab1cabcebadfd54d81a6c6c5aaa020890`

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline
```

**PASS**, exit code 0. Result: **294 passed, 0 failed, 22 ignored**, 0 measured, 0 filtered; test phase 19.04 seconds after a 3m09s optimized build. This is the same complete default test set as the latest debug run, executed with release optimizations. Opt-in scale fixtures and corpus-dependent checks remain separately gated.

**Task / owner:** large-scale graph and UI regression QA / Codex orchestrator  
**Branch / source commit:** `codex/ui-00-chart-nested-conditions` / `0ea1ab1c26f65af8555b2114f789a1c3075e9497`  
**Scope:** complete default Rust test suite at the current source commit; serial execution to keep the large UI and graph cases isolated.

## Command and result

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked -- --test-threads=1
```

**PASS**, exit code 0. Result: **285 passed, 0 failed, 22 ignored**, 0 measured, 0 filtered; suite time 239.91 seconds. The test binary compiled from the current worktree and includes the directed community, quotient compression, conductance, cut preservation, graph UI, case opening, and analyst workflow tests.

Notable passing graph checks included directed-arc and duplicate-record semantics; compression against positive modularity and conductance; preservation of bridge, articulation, and low-strength multi-edge-cut signals; hierarchy drill-down; and synthetic Clinton-scale compression. The 50k-entity / 500k-relationship open-and-render case also passed.

The 22 ignored checks are opt-in scale or fixture-dependent tests. The two real-Clinton-corpus UI/topology checks require the locally retained case and were not run because the corpus is absent. This suite is debug/headless evidence; it does not establish release frame budgets, native pointer interaction, GPU rendering, or real-corpus analysis.

## Source availability at run time

The expected PDF path `/home/sysadmin/Research.Databases/TRANSCRIBE/hillary-clinton-emails-august-31-release.pdf` was absent, and `findmnt -t nfs,nfs4,cifs,smb3` reported no mounted research share. No substitute PDF was treated as the Clinton corpus.
