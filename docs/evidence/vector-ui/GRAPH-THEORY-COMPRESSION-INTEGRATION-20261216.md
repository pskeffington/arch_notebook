# Graph theory integration in node compression — 2026-12-16

**Task / owner:** Explain how graph theory controls analyst-facing node compression / Codex  
**Source commit:** `b2f965f224cb6f2172f777baf993557b786944ed`  
**Scope:** Document the current hierarchy and screen quotient contract, identify the reachability limitation, and record a repeat of the production 100k/1m hierarchy frame stress.

## How compression works

The app applies two separate graph reductions:

1. **Community hierarchy:** production analysis groups entities into base communities and builds coarser levels using directed modularity. In the 100k-entity / 1m-link synthetic case, the analysis produced 50,000 base communities and 8 parent groups.
2. **Screen-space quotient:** the active hierarchy quotient is laid out, then vertices sharing a visible screen cell become merge candidates. Same-SCC neighbors are ordered first. A candidate is accepted only if its *current exact aggregate directed edge weight* has positive Leicht–Newman modularity gain, the merge does not worsen conductance for either component, and structural guards allow it. Bridge, articulation, non-trivial core, weak-tie, proxy-anchor, and uniquely paired two-edge-cut constraints protect informative structure. Folded endpoint-pair and record counts, cut-member counts, proxy summaries, and the number of represented SCCs are retained for node details.

For dense displayed edges, a DAG can use transitive reduction, which preserves reachability between the displayed quotient vertices, with certified two-edge-cut ties restored. Cyclic or oversized views use an undirected maximum-spanning-forest overview with cut ties restored; analysts can switch to all ties or finer hierarchy levels.

## Graph-theoretic limits

Screen compression is a readability-driven quotient, not a formal graph sparsifier. The same-SCC rule is a processing preference, not a hard constraint. Accepted cross-SCC merges can combine distinct reachability components, and the node hover reports when a screen node spans multiple SCCs. This warns about possible reachability overstatement but does not preserve all paths, cycles, shortest paths, cuts of arbitrary size, or centrality values. The exact invariants are counts and structural labels carried into node details; analysts must zoom, drill down, or use all ties for finer topology.

The next graph-theory integration candidate is an explicit **SCC-preserving screen mode** alongside the current bounded overview. In that mode, cross-SCC screen merges would be prohibited; if the node budget cannot be met, the UI would disclose the larger count and direct the analyst to hierarchy drill-down. This is a deliberate behavior choice because it trades bounded node count for reachability fidelity, so it should be validated on representative cases before becoming the default.

## Current-source stress recheck

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1
```

| Result | Observation |
|---|---|
| Repeat A | **FAIL**, exit 101: one cold quotient frame measured 18.728 ms against a 16.7 ms diagnostic gate; its app-update phase was 13.167 ms. |
| Repeat B | **PASS**, exit 0: cold frame 6.219 ms, warm maximum 2.532 ms; measured app update 4.375 ms. The run completed in 25.03 s. |
| Stress structure | **PASS**: 100k entities / 1m links; 50,000 base communities → 8 parents; 8 quotient nodes / 19 edges; parent drill-down exposed 4,938 communities, 9,876 entities, 36,394 boundary ties, and 43,460 endpoint pairs/records. |

The initial cold-frame threshold miss was not reproduced and did not justify a code change. Treat this frame budget as host-sensitive until repeated measurements establish stable variance. The large File → Open stress also passed on current source with responsive loading frames, but load time varied to 29.749 s, versus the earlier 18.401 s result; these are separate end-to-end and rendering measurements.

## Acceptance and remaining work

- **PASS:** source inspection confirms directed modularity, live aggregate edge reweighting, conductance, structural guards, SCC disclosure, tie-count accounting, and DAG reachability reduction are integrated.
- **PASS:** repeated 100k/1m hierarchy stress, including production graph render and drill-down, passed on the second run.
- **FAIL (first attempt only):** one cold frame exceeded its diagnostic threshold; the exact rerun passed comfortably. Do not report the gate as consistently stable based on this pair.
- **BLOCKED:** no SCC-preserving screen mode exists yet; the current mode may aggregate multiple SCCs.
- **BLOCKED:** native visual/GPU review and named Clinton-corpus validation are unavailable in this session.

**Next action:** implement and benchmark an opt-in SCC-preserving screen-compression mode, then review its larger-node fallback in a native display and compare its counts against the Clinton corpus when mounted.
