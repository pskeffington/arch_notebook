# Current-source 100k/1m quotient paint recheck — 2026-12-16

**Task / owner:** Verify large quotient compression and paint evidence after the graph-theory updates / Codex
**Baseline:** `108ba33ca0a8dddda1d597c01f78de9807b94950`
**Scope:** Correct the opt-in 100k-entity / 1m-link quotient stress harness so its warm-frame edge checks use the current graph after it swaps to the 10k-community ring fixture.

## Current branch debug recheck

**Source:** `ceb9f0be59f3b22d6e2ebf5fb8d5cad18c8dfc61` (includes the test-only label correction). The opt-in test initially failed because it still expected the old `DETECTED COMMUNITIES · … groups` text. Rendered UI evidence showed the current label is `10000 communities · 0 cross-community links`; the actual topology frame was present with 10,000 topology groups, 112 on-screen nodes, and 183 aggregate ties. The assertion now checks the current label and prints rendered labels if it regresses.

| Command / check | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_ -- --test-threads=1` | **PASS**, 47 passed, 0 failed, 4 ignored, 13.88 s |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 1 passed, 0 failed, 45.73 s |

The current debug stress rendered 111/111 selected backbone edges and all 183 detail ties. Forced 10k-cycle screen folding reduced 10,000 groups to 3 nodes / 3 aggregate edges, accounting for all 100,000 distinct endpoint pairs and 50,005,000 records (99,970 pairs / 49,989,999 records folded; 30 pairs / 15,001 records visible). The maximum first-render preparation frame was 30.587 ms; the maximum warmed frame was 10.337 ms. These are debug CPU timings; the earlier optimized release measurements above remain the performance reference. Native GPU and Clinton-corpus review remain open.

## Current branch optimized scale recheck

**Source commit:** `699d3fdd407ee13dcd257a8e5a22127e3c596aea` (current feature-branch tree; graph code is in source commit `ceb9f0be59f3b22d6e2ebf5fb8d5cad18c8dfc61`).

| Command / check | Result |
|---|---|
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 1 passed, 0 failed, 3.33 s |

The optimized 100k-entity / 1m-link run built the 10k-community quotient and painted all 111 selected backbone ties plus all 183 detail ties. It condensed the forced 10k-group ring to 3 nodes / 3 edges, conserving 100,000 distinct endpoint pairs and 50,005,000 records. Maximum first preparation frame: **5.752 ms**; maximum warmed update: **1.368 ms**; 113 selected quotient edges had 113 center-matched painted segments among 208 rendered line segments. This is headless CPU timing, not native GPU utilization. The native host renderer/window check is documented separately.

## Finding and correction

The prior stress test replaced the interaction list and cleared the topology overview cache, then sampled only a fixed 20 frames. The replacement graph is prepared asynchronously. The test could therefore inspect an empty cache while its diagnostic still printed the original graph's `GRAPH LOD` label; a permissive assertion passed through a nonzero displayed-interaction count. The zero endpoint match did not mean the renderer omitted all edges.

The test now waits for the replacement graph's 10k-community overview cache and completed `GRAPH LOD` frame before warm sampling. It derives selected edges and expected endpoints from that current cache. It requires a nonempty selected edge set, at least one rendered line shape per selected edge, and reports exact center-matched edge segments separately. The independent first-frame check still verifies all 111 selected backbone edges and all 183 detail ties are painted.

## Verification

| Command / check | Result |
|---|---|
| `cargo fmt --all` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, three consecutive runs; each 1 test passed, 0 failed, 323 filtered |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_chart_paints_community_quotient_edges_instead_of_sampled_routes -- --exact --nocapture --test-threads=1` | **PASS**, 1 passed, 0 failed; rendered proxy anchor hover resolves its entity name, directed and undirected betweenness, distinct neighboring entities by direction, and distinct community contacts by direction |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` | **PASS**, current optimized suite: 299 passed, 0 failed, 25 ignored, 33.14 s |

The run used generated data: 100,000 entities, 1,000,000 source links, and 10,000 injected quotient communities. Its initial production canvas compressed to 112 screen nodes, selected 111 of 183 aggregate ties for the backbone, painted all 111 selected ties, and painted all 183 on the all-ties view. After replacing the graph with a 10k-community cycle, screen folding conserved all **100,000 distinct endpoint pairs** and **50,005,000 records**: 99,970 pairs / 49,989,999 records were folded into screen nodes and 30 pairs / 15,001 records remained on visible edges. All 10,000 certified cut-member indicators remained accounted for (9,997 folded, 3 visible).

Across three consecutive runs, the current warmed stress frame reported **113 selected quotient edges**, **113 center-matched edge segments**, and **208 total line segments** on every run. Maximum preparation frames were **4.708–6.168 ms**; maximum warmed update plus tessellation was **1.264–5.201 ms**, below the 16.667 ms optimized target. These are generated headless CPU measurements; they do not validate native GPU presentation or the Clinton corpus.

## Status

**PASS** for current-cache synchronization, compressed edge selection, frame line-shape count, center-matched topology edges, aggregate/detail painting, conservation of folded pair/record/cut counts, and the optimized frame budget. **OPEN** for native visual inspection, imported Clinton corpus QA, and GPU presentation.

**Changed paths:** `src/main.rs`, `README.md`, this report, and the follow-up note in `UNDIRECTED-BACKBONE-OVERVIEW-20261216.md`.

## Post-compression-change optimized rerun

**Source commit:** `b22d78157f1d8410546005eb3276857e9d431427`, including informative initial LOD selection and explicit same-cell isolate summaries.

| Command / check | Result |
|---|---|
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-validation-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 1 passed, 0 failed, 3.47 s test time; optimized test build completed in 3m08s. |

The 100k-entity / 1m-link fixture displayed 112 quotient nodes, painted all 111 selected backbone edges, and painted all 183 detail ties. The forced 10k-group ring reduced to 3 nodes / 3 edges and conserved 100,000 distinct pairs plus 50,005,000 records (99,970 pairs / 49,989,999 records folded; 30 pairs / 15,001 records visible). All 10,000 certified cut-member indicators remained accounted for (9,997 folded, 3 visible). Maximum preparation frame was **5.083 ms** and the maximum warmed frame was **2.614 ms**. This confirms the changed source retains the optimized quotient and ring behavior; it does not resolve the 821-node native overview readability failure or establish Clinton-corpus or GPU acceptance.
