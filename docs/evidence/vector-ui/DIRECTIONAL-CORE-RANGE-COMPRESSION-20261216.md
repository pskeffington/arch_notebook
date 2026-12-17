# Directional core ranges in screen compression — 2026-12-16

**Task / owner:** Integrate graph theory into analyst-facing screen compression / Codex  
**Source commit:** `f3299d8265c0e33fae0ddd40aec23ddcbf3f47c6` (`codex/ui-00-chart-nested-conditions`)  
**Scope:** Permit coarsening distinct directed core leaders while preserving score summaries and key undirected topology anchors.

## Policy change

Screen compression still forms only same-cell merges along real quotient ties. It accepts a candidate only when live directed modularity gain is positive, conductance does not worsen, and graph-structural guards permit it. Each occupied cell retains its deterministic representative from the maximum undirected k-core. Proxy anchors, entity and quotient articulation vertices, bridges, weak ties, and certified uniquely paired two-edge cuts continue to constrain folding.

Previously, the maximum directed in-core and out-core vertices were also pinned as separate visible marks in each cell. Those separate marks could prevent otherwise valid local merges and increase visual clutter. They may now coarsen. The resulting node summary and hover retain exact minimum-to-maximum directed in-core and out-core values, so the analyst sees the range without requiring two extra anchor marks. This is a display quotient: the score range summarizes members; it does not assert that the aggregate node itself has either extremal score.

The graph-theory help text describes the distinction and existing reachability limits. Compression does not preserve shortest paths or centrality, and bounded cross-SCC mode may overstate reachability. Use **Preserve SCCs** for screen folds that must not cross SCC boundaries; hierarchy drill-down exposes finer structure.

## Validation

| Check | Result |
|---|---|
| Focused `dense_screen_compression_` regressions | **PASS**, 9 passed, 0 failed. Includes distinct directed core leaders coarsening, exact hover ranges, preserved undirected core anchor, and edge/pair conservation. |
| Full debug suite: `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-validation-target cargo test --locked --offline` | **PASS**, 310 passed, 0 failed, 26 ignored; 96.95 s. |
| Opt-in 100k entity / 1m link quotient stress, debug | **PASS**. 56 screen nodes; 60 of 60 aggregate edges painted; post-compression quotient was sparse, so no spanning-forest edge omission. Folded internal plus external endpoint-pair counts matched the full expected cross-hierarchy pair total. Forced ring: 10,000 groups → 2 nodes / 1 edge; 99,980 folded pairs and 4,999,996 folded records; 20 visible pairs and 5,004 visible records. |
| Opt-in 100k entity / 1m link quotient stress, optimized release | **PASS** on the same compression implementation. 56 screen nodes; all 60 edges shown; forced-ring pair/record totals conserved. Maximum preparation 5.846 ms; warmed maximum 4.354 ms. The pair-conservation assertion was added after this optimized run and was verified by the debug stress. |
| `cargo fmt --all` | **PASS**, applied before suite run. |
| Native topology screenshot/input | **BLOCKED**, X display unavailable in this session; the prior 821-node screenshot predates this policy. |
| Fresh retained Clinton-corpus run | **BLOCKED**, case file unavailable at the documented host path. Synthetic Clinton-scale tests are not corpus evidence. |

Optimized command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-validation-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1
```

Focused regression command:

```sh
CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-validation-target cargo test --locked --offline dense_screen_compression_ -- --nocapture --test-threads=1
```

## Acceptance and next work

- **PASS:** directed core scores remain visible as exact ranges while their separate extrema marks may merge.
- **PASS:** the screen quotient conserves endpoint-pair and record counts in the stress fixture; the reduced graph becomes sparse enough to paint all remaining quotient edges.
- **PARTIAL:** this policy improves graph-aware visual coarsening, but no native screenshot has verified that the resulting layout is readable to an analyst.
- **BLOCKED:** fresh named Clinton-corpus UI and Q/A validation depends on restoring access to the case file/share.

**Next action:** inspect the updated overview in the native display, then measure node/edge clutter and score-range discoverability on the retained Clinton corpus. Continue topology integration with explicit analyst controls for the tradeoff between sparse readable summaries and reachability-preserving SCC views.
