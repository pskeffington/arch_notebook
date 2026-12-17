# Viewport-scaled topology compression grid — 2026-12-16

**Task / owner:** Reduce large overview clutter through graph-structural LOD / Codex  
**Source commit:** `343703843c9c0652804d1a4ce736104943811e56`  
**Scope:** Adapt screen-cell candidate resolution to viewport size, fit the initial topology view within its selected hierarchy level, and keep the graph legend inside the canvas while preserving graph-based merge acceptance and count invariants.

## Change

The screen collision grid now derives its cell width from visible canvas area, targeting about 300 cells on large canvases, with 40 px and 96 px lower/upper bounds. A larger cell only proposes more same-cell merges. Acceptance still requires a real quotient tie, positive current directed-modularity gain, non-worsening conductance, and compliance with SCC mode and proxy/articulation/bridge/weak-tie/two-edge-cut guards. Smaller canvases retain the prior 40 px minimum.

The initial topology zoom now uses the greatest zoom still mapped to its chosen hierarchy level. This prevents the automatic overview from unnecessarily using the exact level-center zoom (0.25 at the coarsest level in a four-level hierarchy). The dense topology legend is concise and measured/truncated to the visible chart width so its encoding key cannot paint beyond the canvas.

## Validation

| Check | Result |
|---|---|
| Cell-size bounds regression | **PASS**: a 500×300 canvas retains 40 px; a 1440×900 canvas scales up; a 20,000×20,000 canvas is capped at 96 px. |
| Screen compression regressions | **PASS**, 9 passed, 0 failed. |
| Optimized 100k entity / 1m link quotient stress | **PASS**, 1 passed. 10,000 quotient communities → 46 screen nodes and 47 aggregate edges; all 47 were painted. The post-compression graph was sparse, so no forest edge omission applied. Folded internal and external endpoint-pair counts matched the full expected count. Maximum preparation 7.058 ms; warmed maximum 0.988 ms. |
| Forced 10k-group ring | **PASS**: 2 screen nodes / 1 edge; 99,980 folded endpoint pairs and 49,999,996 folded records; 20 visible pairs and 5,004 visible records; all 9,998 detected cut-pair members were folded and both visible cut members remained represented. |
| Full debug suite, first run | **FAIL** only due to a stale hover-text assertion after hierarchy-internal groups were intentionally removed from the label. 310 passed, 1 failed, 26 ignored. The assertion was corrected to match the current metric fields. |
| Full debug suite, corrected source | **PASS**, 311 passed, 0 failed, 26 ignored, 97.05 s. |
| Zoom-level and legend regressions | **PASS**: informative-level selection, every-level auto-fit boundary, and text-width constraints; the dense production-style topology paint regression also passes. |
| Full debug suite, final source | **PASS**, 312 passed, 0 failed, 26 ignored, 97.14 s. `cargo fmt --all -- --check` and `git diff --check` passed. |
| Optimized app build, final source | **PASS**, `cargo build --release --locked --offline`, 2m16s; 16 existing dead-code warnings. |
| Native current-release synthetic case | **PASS, visual review partial**: launched `/tmp/arch-notebook-native-10k.case.json` with `--open-topology`; X11 window captured at 2528×1402. The UI reports 10,000 entities / 30,000 relationships; the quotient pane reports level 3/3, 22 topology groups → 22 screen nodes, 22 external aggregate edges, 346 internal ties, and `VISIBLE EDGES COMPLETE`. The viewport-scaled graph uses more canvas than the prior 0.25 center-zoom capture; the short legend fits inside the plot. Screenshot: [`ADAPTIVE-TOPOLOGY-NATIVE-10K-20261216.png`](artifacts/ADAPTIVE-TOPOLOGY-NATIVE-10K-20261216.png), SHA-256 `61eeb3fe640c68f4c13e11f4978b62bd8f226ff058d9ae1bf85bc523baf87acd`. |
| Named Clinton corpus / 821-node native case | **BLOCKED / NOT RUN**: the retained Clinton case remains unavailable; the 1,300-community/821-node screenshot is a different prior fixture and was not regenerated here. |

Optimized command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-validation-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1
```

## Acceptance and next action

- **PASS:** larger canvases create a coarser candidate grid without relaxing any graph-theoretic merge guard.
- **PASS:** the optimized synthetic stress remains under the 16.667 ms preparation diagnostic and conserves aggregate endpoint pairs and records.
- **PASS:** viewport-scaled candidates reduce the release stress quotient from 56 to 46 visible nodes without losing any of the 47 remaining aggregate edges or endpoint-pair counts.
- **PASS:** native current-release direct open builds and shows the synthetic 10k topology graph; the initial overview uses more canvas and the legend no longer overflows horizontally.
- **PARTIAL:** the 22-node native sparse fixture is readable in this capture, but it does not reproduce the separate 1,300-community/821-node dense view. Pointer-driven node selection and detail drilling were not exercised in this native session.
- **BLOCKED:** repeat native interaction/readability on the exact 821-node fixture and run the retained Clinton case when its share is mounted.

**Next action:** use a deterministic version of the 10k / 1,300-community fixture from the earlier native capture to compare 40 px vs viewport-scaled node counts, edge readability, structural anchors, and exact count conservation; then review the current result in the native UI.
