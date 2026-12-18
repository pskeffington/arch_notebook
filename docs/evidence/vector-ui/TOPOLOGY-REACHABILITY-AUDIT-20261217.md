# Screen compression reachability audit — 2026-12-17

## Handoff

- **Task / owner:** connect screen-node compression diagnostics to directed graph reachability and hop-distance behavior / Codex.
- **Source baseline:** `3c797aa5a6868d48b376ce3ec2702a7de090b59e` on `codex/ui-00-chart-nested-conditions`.
- **Scope:** bounded audit budget, its early-rejection regression, and an extended 100k directed-DAG stress. Compression partition policy is unchanged.
- **Changed paths:** `src/main.rs`, `README.md`, this report, and four raw logs linked below.

## Why this change

The reachability audit previously capped estimated work at 250,000. That caused the 100,000-vertex / 1,000,000-arc synthetic fixture to skip auditing even when compression reduced it to only four screen groups. The cap is now 20,000,000 estimated operations. The estimate includes hierarchy slots, source summaries, and screen nodes; a 2,700-node early-rejection regression confirms larger screen quotients still fail closed before adjacency construction.

The 100k fixture has 100,000 singleton SCCs and exactly 1,000,000 directed arcs. Bounded compression forms four groups. The production audit compared all 12 ordered pairs between distinct groups and found **0 overstated** and **0 understated** reachability pairs. Six group pairs were reachable in both graphs; contraction shortened three geodesics, lengthened none, and the maximum hop-count delta was **9,989**. Thus quotient reachability passed this fixture, while within-group and node-level path lengths are plainly not preserved. This is a measured synthetic example, not a guarantee for arbitrary inputs.

The production 10,000-SCC / 100,000-arc headless chart also computed and displayed the audit: 4 bounded screen groups, 12 ordered pairs, 0/0 reachability differences, 3/0 shorter/longer geodesics out of 6, and maximum delta 989. Strict 10,000-node and zoomed 2,180-node views reported “reachability audit not computed” because their work estimates exceed the cap; the UI discloses that status.

## Verification

- **PASS** — `cargo fmt --all -- --check` and `git diff --check` (exit 0).
- **PASS** — `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline screen_reachability_audit -- --test-threads=1` (5 passed, 0 failed).
- **PASS** — optimized 100k / 1m directed SCC compression plus reachability audit (1 passed, 0 failed). Bounded compression: 1,251.758 ms; strict: 829.251 ms; audit: 59.807 ms.
- **PASS** — optimized 10k / 100k production headless canvas interaction (1 passed, 0 failed). Bounded overview max frame: 6.231 ms; strict first complete frame: 4.554 ms; zoomed first complete frame: 0.774 ms.
- **PASS** — current release compression regression set (10 passed, 0 failed), covering directional core ranges, aggregate conservation across edge pages, negative-modularity separation, proxy anchors, disconnected components, weak cuts, articulation vertices, and bridge cuts. See [release regression log](TOPOLOGY-COMPRESSION-REGRESSIONS-RELEASE-20261217.log), SHA-256 `2f586c61ecd660250c1c3662120cd5006523313197cb70e90fd49f6445332d39`.
- **PASS** — current release reachability audit regression set (5 passed, 0 failed), including invented-path detection, an exact DAG oracle, summarized/protected topologies, direction-data limits, and early work-budget rejection. See [release regression log](TOPOLOGY-REACHABILITY-REGRESSIONS-RELEASE-20261217.log), SHA-256 `64a246e40a22b0c1ab023674f0959b9b50157d532f404f6840102f15eb119d0e`.
- **PASS** — exhaustive directed-modularity comparison against the volume-based oracle for all 4-vertex digraphs (1 test passed; internal oracle covers all 4,096 arc masks). [Raw log](TOPOLOGY-MODULARITY-ORACLE-RELEASE-20261217.log), SHA-256 `00427a1496bd4b8817d364bd8fdadf3d5a49aeb44713bff83979a3214791e468`.
- **PASS** — quotient SCC labels match mutual-reachability truth across every directed graph through four vertices. [Raw log](TOPOLOGY-SCC-ORACLE-RELEASE-20261217.log), SHA-256 `da06a749f74a9be9b4ba433b11f40982e5f246520d271af04eb6b0e3f3ba6990`.
- **PASS** — quotient bridge detection matches edge-removal connectivity and protected bridges survive screen compression. [Raw log](TOPOLOGY-BRIDGE-ORACLE-RELEASE-20261217.log), SHA-256 `8439e365f857d1c2e24d1c495e6904d628b4b96c90f50584e7a63bfd0842c75a`.

## UI scope clarification — 2026-12-17

Inspection found the painted audit label could be read as a claim about the currently drawn edge subset. The audit actually compares reachability and hop counts on the **full compressed screen quotient**, using complete aggregate ties; the canvas may separately paint a transitive reduction or a maximum spanning forest. The label now uses compact “quotient reach” and down/up hop counts; topology help explains the full-quotient scope and its relationship to the drawn edge set. This is a wording correction; the graph calculation and compression policy are unchanged.

- **PASS** — the production overview test confirms the quotient-specific label and geodesic counts. [Release output](TOPOLOGY-QUOTIENT-AUDIT-LABEL-RELEASE-20261217.log), SHA-256 `795f70bbc16747b2b0e6d8ded6bcedc333a186e850bbd3f71474483e875d026a`.
- **PASS** — the topology-help regression confirms the full-quotient versus drawn-subset explanation. [Release output](TOPOLOGY-HELP-SCOPE-RELEASE-20261217.log), SHA-256 `f8e7d7e32d04f0669b9a38304d39148d0164f4e1e34ab941c7f627947c204afe`.
- **PASS** — latest release reachability regression log: 5 passed, 0 failed. SHA-256 `64a246e40a22b0c1ab023674f0959b9b50157d532f404f6840102f15eb119d0e`.
- **PASS** — the final optimized release suite passes **336 tests, 0 failures, 26 ignored** (30.05 s). The component-tile regression covers 1,300 hierarchy vertices, 1,202 disconnected components, and a 270-mark viewport; it now verifies the condensed readout fits. [Full-suite log](TOPOLOGY-FULL-RELEASE-SUITE-20261217-PASS.log), SHA-256 `f38e6b3ff0b6a44348a0ae34e0318fd7167b03395287d1390f117cda8b7c5e3b`.
- **PASS** — opt-in strict cyclic reachability-backbone stress on a 10,000-node, 100,000-arc strongly connected graph selected 19,000 ties and retained one SCC in 16.222 ms. [Release log](TOPOLOGY-SCC-BACKBONE-10K-RELEASE-20261217.log), SHA-256 `112ec2f3ffaad41ac1ee2e965e33baeb9e3d867c42636ef072bf4980d59913f6`.
- The first stress invocation matched **0 tests** and was not counted; its [no-match log](TOPOLOGY-SCC-BACKBONE-10K-RELEASE-20261217-NO-MATCH.log) is retained, SHA-256 `e04350ccdc78e2121de86f45068a6d62f88bdf00c0fc5b089e3a40fa5c94b5a4`.
- Two initial full-suite attempts exposed and fixed the text overflow and an obsolete assertion for the previous long label. Their raw logs are retained as [first failure](TOPOLOGY-FULL-RELEASE-SUITE-20261217-FIRST-FAIL.log), SHA-256 `1c58f5e673292efeaaad0f0bfd17ed870d8ea198cdcbae9ff60f3a5f281a3a85`, and [second failure](TOPOLOGY-FULL-RELEASE-SUITE-20261217-SECOND-FAIL.log), SHA-256 `e695fada78b960a5973de1683c8669f320eee386d8c57c409034c41bb8cee818`. The focused component-fit test also passes; its output is [here](TOPOLOGY-COMPONENT-TILE-LABEL-FIX-RELEASE-20261217.log), SHA-256 `b4f4ccc0eadfd42449a69158d762bfa50a4be61f1b8718cf69543084c637fcf9`.

Raw logs and SHA-256:

- [100k release audit](TOPOLOGY-REACHABILITY-AUDIT-100K-4NODE-RELEASE-20261217.log) — `26c28c85c082bc65128315cee5eb8a6de5c41ca61985472afa7989022fa56105`
- [100k debug audit](TOPOLOGY-REACHABILITY-AUDIT-100K-4NODE-DEBUG-20261217.log) — `3c461c78f4e88161eb7c9c05be1e12bd5fde78f45df49fb88ebe0ed73e0739f6`
- [10k production canvas audit](TOPOLOGY-REACHABILITY-AUDIT-10K-CANVAS-RELEASE-20261217.log) — `5f908334002ce6aadde7330cdc8effa08bc8e3c613fcd7c39cf15addd4ceb9ed`
- [first assertion failure](TOPOLOGY-REACHABILITY-AUDIT-100K-4NODE-FIRST-ASSERTION-FAIL-20261217.log) — `7d8fa9f33a7f63af1513a2bbad46f160d7bb3dcd7524f00f4f64eea702b7aeb8`. The initial test oracle incorrectly required geodesic comparisons for all ordered pairs, including pairs not reachable in the one-way DAG. The test was corrected to bound comparable geodesics by ordered pairs; the production audit itself was unchanged.

## Acceptance and limits

- **PASS:** the highly compressed four-group synthetic case now gets an actual directed reachability and hop-distance audit.
- **PASS:** over-budget views remain explicitly uncomputed; no automatic pass is inferred from missing work.
- **NOT VERIFIED:** Clinton email corpus, native desktop graph readability, and centrality/rank retention on real data.
- The audit reports group-level existential reachability and shortest directed hops. It does not preserve paths within a compressed node, identify which source entities realize a quotient path, or guarantee betweenness/centrality preservation. Modularity and conductance criteria remain complementary diagnostics rather than substitutes for this audit.
