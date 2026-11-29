# COARSE-R004 — exact edge-budget optimization and local frontier proofs

Date: 2026-11-29. Research baseline e107b90265dc9a69e5baa165f789807d270e021e.
Predecessor: [COARSE-R003](compression-probe-results.md). Scope: the derived display graph, not ingestion, evidence modification, inference of affiliation, or native layout acceptance.

## P01 — optimal connectivity-preserving edge budget

Let H=(V,E) be a finite simple undirected quotient pair graph (one geometry per unordered pair of distinct frontier blocks, no loops). Each edge e has nonnegative finite weight w(e), e.g. the total count of its typed directional and undirected records. Internal records are held separately. Let K=|V|, P=|E|, F subset E be mandatory geometries (selected records/paths mapped to their actual endpoint pair), B be a nonnegative integer budget, c be the number of weak components of H including isolated vertices, and c_F the number of components of (V,F), also including isolated vertices. Edges in F may form cycles.

Maximize sum of w(e) over selected S subset E, subject to F subset S, |S|<=B, and identical connected-component partition for (V,S) and H. Nonnegative weights imply an optimum of size b=min(B,P) whenever feasible. Equal-weight ties need not have a unique solution; sort by stable pair IDs.

**Feasibility lemma:** the minimum feasible size is m_min=|F|+c_F-c. Adding any edge can reduce component count by at most one, so at least c_F-c nonmandatory edges are necessary. Conversely, contract the components of (V,F); a spanning forest of the contracted graph exists with exactly c_F-c edges. Lift those chosen edges back to E and include F. If B<m_min, no selection can satisfy the constraints; report the conflict and focus/page or explicitly change budget, never silently drop a required edge or claim preserved connectivity. In the absence of mandatory edges, m_min=K-c.

**Theorem:** initialize selected set T=F and a disjoint-set union (DSU) with F united. In descending weight order, add each nonselected edge that joins two different DSU components. After this pass T has m_min edges. If feasible, fill the remaining b-m_min slots with the highest-weight unselected edges. This returns an optimum of the stated objective.

**Exchange proof:** Fix an optimal set O of size b containing F. Inductively suppose O contains F and all greedy joins before edge e=(u,v). If e is in O, the induction continues. Otherwise, u and v belong to the same full component of H, so there is a path from u to v in O. Since e joins distinct current DSU components, that path contains an edge f crossing two distinct current DSU components. No such f belongs to F or an earlier greedy join. Also f could not have been processed earlier and rejected: its endpoints would then be connected and would remain connected now. Hence w(f)<=w(e) by descending order. Replacing f by e preserves O's cardinality, mandatory edges and connected-component partition (the path plus e is a cycle), and cannot decrease weight. Thus another optimum contains T after all joins. Among supersets of T with b edges, selecting the b-m_min largest remaining weights maximizes the sum. This proves the result including ties, disconnected graphs and cyclic mandatory sets. It does not require solving an integer program.

Source ancestry: J. B. Kruskal (1956), *On the shortest spanning subtree of a graph and the traveling salesman problem*, Proc. AMS 7(1), 48–50, DOI https://doi.org/10.1090/S0002-9939-1956-0078686-7. Original publisher text inspected, printed p. 49 Construction A/A-prime and p. 50 exchange argument; PDF screenshots unavailable (403/cache miss). [Publisher paper](https://www.ams.org/proc/1956-007-01/S0002-9939-1956-0078686-7/S0002-9939-1956-0078686-7.pdf). Descending order, mandatory contraction and budget-constrained augmentation theorem above are independently derived Arch adaptations, not attributed to the original paper verbatim.

Complexity: sorting P pairs O(P log P); production DSU with rank/size plus path compression yields O((K+P) alpha(K)) union/find work, where alpha is the inverse Ackermann function; fill is a linear scan. Prototype uses deterministic smaller-ID linking plus path compression, not union-by-rank, so do not ascribe the production DSU bound to this exact code. Space O(K+P). At K<=120, P<=7140, independent of the number of original rows. Recompute pair weights incrementally rather than scan all typed rows after every expansion (not implemented in this probe). Connectivity is for the *quotient pair graph only*. Directed reachability, temporal consistency, edge-disjoint path count and original component identity are not certified by this theorem. A nonconnected navigation container can create an apparent quotient route between otherwise disconnected original components. Always resolve paths against original filtered records.

## P02 — exact local expand/collapse

At immutable case/topology/filter revision r let pi map every eligible leaf to one current frontier block. Define the bucket key for record e=(u,v,d,t) as the ordered pair (pi(u),pi(v)) plus direction flag d and relation type t for a directed record, and the canonical unordered pair plus d,t for an undirected record. All original rows have distinct revision-scoped handles. Loops and internal buckets remain included.

For expansion of C into disjoint children C_i with union C, let I(C) be the set of original record handles having at least one endpoint in C. The ownership map changes only on C. If e is outside I(C), both endpoint owners are unchanged, hence its typed bucket key is unchanged. For e in I(C), remove its handle exactly once using the old owner map, update pi for C's leaves, and insert it exactly once using the new key. Thus the resulting bucket map equals a complete recomputation, by disjoint cases. Collapse is the inverse if the direct children are still the active frontier and the same graph revision remains in force. No original record or graph topology changes.

Build an incident-row index once from original endpoints (one index entry for a loop, two for a nonloop). Deduplicate affected rows before mutation. Under expected constant-time hash-table operations and a proper tree with no unary parents, local work is O(n_C+m_C), where n_C=|C| and m_C=|I(C)|; traversal visits O(n_C) subtree nodes and incident index enumeration has at most 2m_C entries. Full rebuild costs O(N+M) including owner initialization, or O(M) for bucket rebuild alone. Worst case m_C=M; no universal sublinear bound. Extra index/storage O(N+M). Do not clone the whole frontier or re-run clustering to expand. Maintain revision checks, atomic publish/rollback and incrementally adjusted pair totals in native code; prototype is single-threaded and not a transactional implementation. A full recomputation is used only as the test oracle.

## P03 — bounded navigation fanout

An unbounded fanout can defeat the display cap. If K active nodes and a collapsed parent has a children, full expansion yields K+a-1 nodes; feasible iff a<=cap-K+1. In COARSE-R003's protected star, 99 navigation roots each have 101 leaves. Starting at K=100, expansion would show 200 nodes, exceeding cap=120.

Rebranch only wide navigation containers into a tree with at most b children per parent, without moving or dropping leaves; any inserted node is a navigation container, not a connected community. Group contiguous existing children into chunks of size b, carry any singleton chunk forward, and repeat until the upper level fits; the original root keeps its identity. With g original direct children, this inserts a navigation layer of depth at most ceil(log_b(g)) for g>=2. Each expansion along one root-to-original-child path increases the frontier by at most b-1. Therefore K+d(b-1)<=cap is a sufficient condition for this isolated path to fit, with d=ceil(log_b(g)). Existing nested structural subtrees may require more depth; the condition refers to the inserted navigation layer only. For g=101, b=7, d=3, K=100, upper bound=118<=120. Use focus or collapse siblings before deeper traversal if slack is exhausted. This is not a promise of arbitrary simultaneous expansion.

Proof: each chunk partitions the previous level, so every original child has exactly one ancestry path. Replacing a level of size g by ceil(g/b) entries repeatedly yields at most b entries within d-1 contractions; the root plus those layers has depth at most d. Frontier size telescopes by sum of (a_i-1) over expansions. If each a_i<=b the stated bound follows. New nodes are only introduced for chunks with at least two members, and any tree with N leaves, K roots and no unary internal nodes has at most N-K internal nodes (sum of outdegrees equals total nodes minus K, and every internal node has outdegree >=2). Rebranching preserves that bound. No all-pairs matrix is allocated.

## Execution and results

Script: [optimization_probe.py](../../scripts/research/optimization_probe.py), commit b7c84bb74a99b1e64a87738329014078412b9477. Git blob 5db20f26c2455d71cde83e049fbc3968e2d172ce matched the exact executed file; SHA-256 43de77e43541c909a0b7e2a1b91a121afbc5b9fee84cecc0cc207d75ebb2c561. Prior compression_probe.py locally reconstructed byte-for-byte from the inspected Git source; verified blob a99dcf68774f35da57b853182a99d7890c3be817 and SHA-256 5edc4b06cee9f5b9306aebdc175e57560e9c2c3530e491f369d70b8ef141a2d6. Final run imported that exact prior source. Its output was byte-identical to the preliminary run with an independently reconstructed raw-HEM subset. Python 3.13.5, Linux x86_64, assertions enabled, standard library only.

    python scripts/research/optimization_probe.py

Output JSONL SHA-256 c82c55102505c283e05c84a419b4c57da577fde8fb4b73ad602055b7ac0d6d5c; 16 lines. Small-graph oracle RNG seed 714; 600 generated cases, 1–6 vertices, weights 0–9, random mandatory subsets and budgets including infeasible cases. Exhaustive subset enumeration checked exact objective and component partition for each case. This is finite validation, not a substitute for the exchange proof.

Large fixture raw HEM hierarchy, N=10,000, K=100, cap=120, edge budget B=250; five families x three seeds. c_full and c_top count quotient components including isolated blocks. Forest augmentation always matched c_full. Weight is number of external records represented by selected pair geometries; internal and omitted records remain separately accessible. No mandatory geometries selected in these large-fixture comparisons (mandatory cases covered by small oracle).

| Seed | Fixture | M records | c_full | c_top | Top weight | Optimized weight | Minimum edges |
|---:|---|---:|---:|---:|---:|---:|---:|
| 713 | planted | 30000 | 28 | 28 | 5604 | 5604 | 72 |
| 713 | dense | 100000 | 1 | 1 | 18920 | 18920 | 99 |
| 713 | random | 30000 | 25 | 43 | 4068 | 4038 | 75 |
| 713 | star | 30000 | 1 | 1 | 30000 | 30000 | 99 |
| 713 | disconnected | 20000 | 100 | 100 | 0 | 0 | 0 |
| 714 | planted | 30000 | 24 | 24 | 5430 | 5430 | 76 |
| 714 | dense | 100000 | 1 | 1 | 20347 | 20347 | 99 |
| 714 | random | 30000 | 23 | 31 | 3854 | 3842 | 77 |
| 714 | star | 30000 | 1 | 1 | 30000 | 30000 | 99 |
| 714 | disconnected | 20000 | 100 | 100 | 0 | 0 | 0 |
| 715 | planted | 30000 | 25 | 25 | 5227 | 5227 | 75 |
| 715 | dense | 100000 | 1 | 1 | 20689 | 20689 | 99 |
| 715 | random | 30000 | 22 | 38 | 3699 | 3681 | 78 |
| 715 | star | 30000 | 1 | 1 | 30000 | 30000 | 99 |
| 715 | disconnected | 20000 | 100 | 100 | 0 | 0 | 0 |

Local expansion and collapse: 120 ordinary parent round trips (10 per non-star seed/family); exact bucket maps checked against full recomputation after each operation. Affected rows ranged 0–1027; dense mean per seed 907.1, 918.6, 927.6 of 100,000 original rows; random mean 475.9, 422.6, 385.2 of 30,000. These are work counts, not wall-clock measurements. Star initially rejected all 99 direct expansions. Rebranching with fanout 7 inserted 1683 new navigation nodes, preserved every root's leaf set, and enabled one deterministic leaf path per each of 99 roots with max 114 visible nodes. Exact buckets checked after each step and reverse collapse. Repeated over three seeds (star fixture is seed-independent, so 297 path checks are repeated trials of the same graph, not independent graphs). No claim every possible interaction sequence passed; focus/paging remains required.

## Decisions and next gate

- P01 derived under stated objective/constraints; exhaustive oracle PASS. Adopt forest plus remaining-weight allocation as baseline, with mandatory pair reservation and explicit infeasibility response.
- P02 derived under immutable revision and exact record membership; local bucket parity PASS. In Rust, add revision-aware incident indexes and update pair-count deltas before reranking; never rerun global HEM on camera/expansion.
- P03 derived for bounded navigation layers and available slack; protected-star path checks PASS. New hierarchy nodes must be visibly labeled navigation, not semantic communities.
- Native chart geometry, visual readability, actual incremental latency, memory high-water, revision races, selected paths, protected-node overflow and 100k-node capacity remain pending. The [reported 4.30 to 0.86 speedup](../evidence/vector-ui/2026-11-29-reported-speedup.md) is separate evidence; no performance extrapolation from row counts.
- Next mathematical work: preserve cuts via weighted sparsification or a separate matrix view; examine multilevel collision feasibility and screen-space packing constraints; evaluate component/role-aware fallback instead of arbitrary ID bins. Do not make new expensive analytics a prerequisite for the readable first view.

Research gate: PASS for the finite probes described; no native implementation acceptance. No claim of independent external proof review.
