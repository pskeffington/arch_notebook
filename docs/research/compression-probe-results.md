# Mathematical compression probe — COARSE-R003

2026-11-29 | Source baseline b2fe15121be80c654aa2ac84fe2f3f57f593f2eb | Research implementation only.
Executed script: [scripts/research/compression_probe.py](../../scripts/research/compression_probe.py), Git commit f632a2d8857b0f9b6bb13e7d1bb3053ce49778c3, blob a99dcf68774f35da57b853182a99d7890c3be817. The remote blob was verified against the locally executed source. Script SHA-256 5edc4b06cee9f5b9306aebdc175e57560e9c2c3530e491f369d70b8ef141a2d6.

## Hypothesis and scope

A sparse, bounded hierarchy can retain all original synthetic entities and typed multigraph edge rows while limiting the initial view to 100 nodes and 250 relationship geometries. Compare raw heavy-edge matching (HEM), degree-normalized HEM, and a proposed vector-penalized HEM. This is an algorithm probe, not native Rust integration, measured frame timing, a test of the user's operational sample, or proof that a resulting chart is visually readable. The fixture schema is research-only, not a CaseFile import format. No operational data were used.

## Mathematical model

Use the exact hard membership and typed quotient-count contract in [the equation crosswalk](graph-optimization-equation-crosswalk.md). For a group C, store n_C, vector sum t_C=sum(x_i), and squared norm sum q_C=sum(norm(x_i)^2). With mu_C=t_C/n_C:

    SSE(C) = q_C - dot(t_C,t_C)/n_C
    SSE(C union D) - SSE(C) - SSE(D)
        = n_C*n_D/(n_C+n_D) * norm(mu_C-mu_D)^2 = Delta(C,D).

Proof by expanding the squared distances and substituting t_C=n_C*mu_C, t_D=n_D*mu_D. This applies to disjoint nonempty sets and complete finite vectors. Additive sufficient statistics make each merge O(F) in F feature dimensions. Raw and normalized HEM rank existing adjacent block pairs by w_CD and w_CD/sqrt(d_C*d_D), respectively, where weighted degree is on the current symmetric loop-free projection. The new heuristic ranks by

    score(C,D) = [w_CD/sqrt(d_C*d_D)] / [1 + Delta(C,D)/(n_C+n_D)].

No theorem guarantees an optimal partition under this heuristic. Nine feature coordinates count outgoing, incoming and undirected records for three relationship types; normalize each nonzero leaf vector to unit L2 norm, retain zero for isolates. This simplified research vector does not include the full proposed production feature set or missingness. The penalty is dimensionless and nonnegative. Degree and score are only evaluated for existing positive adjacency. Compare average SSE/n, not absolute cosine similarity or inferred actor identity.

A connected-group-only cap is impossible in general: in a star with N-1 leaves, if the hub must remain a singleton, no pair of leaves induces a connected group. For N=10,000, the smallest such partition has 10,000 blocks. A disconnected graph also requires at least its component count if every block must induce a connected subgraph. The prototype therefore uses deterministic balanced ID bins of existing blocks, explicitly labeled navigation containers rather than communities, when adjacent contraction stalls. This fallback is intentionally not a claim of relatedness; replace with component/role-aware navigation in production. The prototype rejects a protected-node count >= cap instead of implementing protected-node paging.

## Exact display geometry bundling

Keep every typed directed/undirected bucket, including internal records, with distinct original row indices. At the drawing layer group external buckets by unordered endpoint block pair; one pair glyph can have separate directional/style channels and a typed breakdown in the inspector. Do not infer that a pair bundle is bidirectional without checking its actual sub-buckets. Internal records appear in group details, not external edge lines. This lowers visual complexity without weakening the typed record resolver.

The maximum possible simple pair geometries for K=100 is 4,950, so a separate edge budget is necessary even after 99% node reduction. Probe compares top 250 typed geometries versus top 250 pair geometries by record multiplicity. All omitted external records remain retrievable; the UI must show explicit omitted counts. Top-weight selection alone can hide structurally critical edges. The next pass will test a deterministic maximum spanning forest plus priority/bundle budget: for K groups and c connected components the forest uses K-c edges, leaving 250-(K-c) slots when no other priority constraints conflict. This preserves connectivity of the displayed quotient only, not proof of original directed/temporal paths; if priority conflicts exceed budget, disclose and page.

## Execution and evidence

Executed in a Linux x86_64 analysis container, kernel 6.18.57, Python 3.13.5; standard library only. Single wall-time sample per candidate, not a distribution. Timings include feature generation and contraction, exclude independent verification/replay, file output and rendering. CPU/GPU/host desktop details and memory high-water were not measured.

    python scripts/research/compression_probe.py --nodes 10000 --target 100 --seed 713

All fifteen configurations completed with assertions enabled. Each candidate was replayed and compared for exact deterministic hierarchy equality. Verification checked every leaf exactly once, child cardinality sum, protected hub identity, original edge row uniqueness, endpoint/direction/relation bucket membership, internal+external accounting, and pair-budget count conservation. The original row list was not modified by the algorithm. Native UI, filter invalidation, path queries, actual focus/expansion paging, screenshot and collision checks are unrun. Assertions verify hierarchy membership but do not independently prove all induced groups are connected; adjacency-restricted merge rule gives that property by induction for structural blocks.

| Synthetic fixture | N | M rows | SHA-256 of compact JSON edge rows |
|---|---:|---:|---|
| planted: 95% within 125-node planted groups | 10000 | 30000 | da44a89c6b2f69aacdd36e241853c0b22fc539d847251429a9bad63c55e4ef41 |
| dense: same planted structure | 10000 | 100000 | 44f33be67d3cdbc0ce8e4e6f0f0b2e692ebd44ec2b5d28590120aecd70edf7e9 |
| random endpoint pairs | 10000 | 30000 | 00a09b2a13638972f8231c67e1291d3e870d98bc4e05ad1581241b0fd2f51ae6 |
| star, hub ID 0 protected | 10000 | 30000 | 5f1f1477466b0f106a3d20dc3f58cda8e877b128a5693fd58311d172970f3b45 |
| disconnected: twenty-vertex blocks, 10% explicit isolates | 10000 | 20000 | 233bf3a48fcf0c23b0d3529176128204633547c009b7428ed7e81e12a866bef4 |

All rows include original loops/parallel records when generated; direction and relation type assigned by row index. Dense means more edges per vertex in the synthetic workload, not a fully dense all-pairs graph.

### Measured results

All candidates have exactly 100 final roots and resolve every original record. S = root count before fallback, Nav = navigation containers, Internal = internal relationship records, Typed/Pairs = records covered by <=250 typed/pair glyphs, Omitted = external records not covered by pair glyphs. SSE = mean within-group vector SSE. Time = one contraction sample, seconds.

| Fixture | Method | S | Nav | Internal | Typed | Pairs | Omitted | SSE | Time |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| planted | raw_HEM | 100 | 0 | 22987 | 2563 | 5604 | 1409 | 0.54176221 | 0.197098 |
| planted | normalized_HEM | 100 | 0 | 23052 | 2189 | 5173 | 1775 | 0.54154813 | 0.172624 |
| planted | vector_HEM | 100 | 0 | 23014 | 2127 | 5104 | 1882 | 0.54096929 | 0.262698 |
| dense | raw_HEM | 100 | 0 | 75969 | 10026 | 18920 | 5111 | 0.25435966 | 0.413016 |
| dense | normalized_HEM | 100 | 0 | 70842 | 9206 | 20150 | 9008 | 0.25450048 | 0.485208 |
| dense | vector_HEM | 100 | 0 | 70300 | 9135 | 20250 | 9450 | 0.25431331 | 0.704624 |
| random | raw_HEM | 100 | 0 | 10920 | 1202 | 4068 | 15012 | 0.54235169 | 0.276661 |
| random | normalized_HEM | 100 | 0 | 10949 | 1205 | 3917 | 15134 | 0.54227850 | 0.212914 |
| random | vector_HEM | 100 | 0 | 10973 | 1180 | 3932 | 15095 | 0.53871024 | 0.344981 |
| star | raw_HEM | 10000 | 99 | 0 | 12752 | 30000 | 0 | 0.69985154 | 0.038347 |
| star | normalized_HEM | 10000 | 99 | 0 | 12752 | 30000 | 0 | 0.69985154 | 0.035179 |
| star | vector_HEM | 10000 | 99 | 0 | 12752 | 30000 | 0 | 0.69985154 | 0.033326 |
| disconnected | raw_HEM | 1589 | 100 | 20000 | 0 | 0 | 0 | 0.55526634 | 0.152385 |
| disconnected | normalized_HEM | 1589 | 100 | 20000 | 0 | 0 | 0 | 0.55525532 | 0.105770 |
| disconnected | vector_HEM | 1589 | 100 | 20000 | 0 | 0 | 0 | 0.55574420 | 0.144253 |

## Decisions

- Raw HEM is the first native baseline, not a universal winner. The vector variant gives only small improvements in mean feature SSE for three fixtures and worsens disconnected SSE relative to raw HEM. Raw HEM has fewer omitted external records than the vector variant on the planted, dense and random fixtures. Do not adopt vector penalty by default solely on this evidence.
- Pair-level geometry is the preferred initial bundling design, retaining directional/type sub-buckets. For the protected star it uses 99 geometries for all 30,000 records. For random raw HEM it still omits 15,012 of 19,080 external records from the drawing: explicit omission UI, focus and matrix views are essential.
- The 100-node cap is proven for the prototype domain by balanced fallback partitioning with at least one nonprotected slot, not by HEM alone. The proof is combinatorial; the particular partition's suitability for analysis is not proven.
- At most N-K non-leaf parent creation events are possible when each parent replaces >=2 disjoint active blocks. Total tree nodes <=2N-K. Per round the sparse projection scans M rows, remaps N owners, orders active nodes, and evaluates adjacent candidates; with F fixed dimensions, bounded R=16 rounds avoid dense N-by-N allocation. A conservative work bound is O(R*(M*F+N*log(N)+N*F)), plus verification and final bucket ordering. Memory is O(N*F+M) with adjacency/buckets released or reused; no measured RSS claim.
- Keep this as reference research code. Native Rust should extract pure modules, use stable revision-scoped records and fixture-driven tests, preserve CaseFile, and implement focus/selection and visible record counts. Do not substitute prototype time for native latency.

## Next pass

1. Maximum-spanning-forest plus selected/path bundle prioritization; compare record coverage and quotient reachability against top-weight selection.
2. Component/role-aware navigation containers and bounded page/focus expansion; replace arbitrary ID bins. Recheck disconnected and protected hub counterexamples.
3. Evaluate vector feature scaling and planted-label agreement, multi-seed runs and 100k sparse capacity, including actual memory measurement.
4. Render and measure native Linux/macOS at 10k; require readable nonoverlapping chart with original search/inspector/evidence parity.

Research gate: synthetic node/record conservation and deterministic replay PASS. Native COARSE-00–04 remain unaccepted.
