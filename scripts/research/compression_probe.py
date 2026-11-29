"""Synthetic, display-only graph compression probe. Python standard library only."""
import argparse
from collections import Counter, defaultdict
from hashlib import sha256
import json
import math
import random
import time


def fixture(kind, n, seed):
    rng = random.Random(seed)
    m = (10 if kind == 'dense' else 2 if kind == 'disconnected' else 3) * n
    edges = []
    for i in range(m):
        if kind == 'star':
            u, v = 0, 1 + i % (n - 1)
        elif kind == 'disconnected':
            # 20-vertex components; the final 10% of vertices are isolates.
            start = rng.randrange((n * 9 // 10) // 20) * 20
            u, v = start + rng.randrange(20), start + rng.randrange(20)
        elif kind in ('planted', 'dense') and rng.random() < 0.95:
            start = rng.randrange(n // 125) * 125
            u, v = start + rng.randrange(125), start + rng.randrange(125)
        else:
            u, v = rng.randrange(n), rng.randrange(n)
        # Every row has an implicit distinct index, even for parallel edges.
        edges.append((u, v, i % 2, i % 3))
    return edges


def bucketize(edges, owner):
    buckets = defaultdict(list)
    for rid, (u, v, directed, relation) in enumerate(edges):
        a, b = owner[u], owner[v]
        if not directed and a > b:
            a, b = b, a
        buckets[(a, b, directed, relation)].append(rid)
    return buckets


def features(n, edges):
    # Nine count coordinates: outgoing, incoming, undirected by relation type.
    # Unit vectors encode role composition; all-zero isolate remains zero.
    out = [[0.0]*9 for _ in range(n)]
    for u,v,d,r in edges:
        if d:
            out[u][r] += 1
            out[v][3+r] += 1
        else:
            out[u][6+r] += 1
            if v != u:
                out[v][6+r] += 1
    for x in out:
        norm = math.sqrt(sum(v*v for v in x))
        if norm:
            x[:] = [v/norm for v in x]
    return out


def compress(n, edges, target, method, protected=(), rounds=16):
    """Pure hierarchy; nonconnected navigation bins are explicitly nonsemantic."""
    protected = set(protected)
    if not 0 < target <= n or len(protected) >= target:
        raise ValueError('target must reserve at least one nonprotected slot')
    # Node IDs are leaf indices; every created parent has two or more children.
    children, size, kind = {}, [1] * n, ['entity'] * n
    owner = list(range(n))
    sums = features(n,edges)
    active = set(owner)
    def parent(members, label):
        p = len(size)
        children[p] = tuple(members)
        size.append(sum(size[x] for x in members))
        kind.append(label)
        sums.append([sum(sums[x][j] for x in members) for j in range(9)])
        return p
    rounds_used = 0
    for _ in range(rounds):
        if len(active) <= target:
            break
        adj = defaultdict(Counter)
        for u, v, _, _ in edges:
            a, b = owner[u], owner[v]
            if a != b:
                adj[a][b] += 1
                adj[b][a] += 1
        degree = {a: sum(adj[a].values()) for a in active}
        remap, matched = {}, set()
        limit = len(active) - target
        pairs = 0
        for a in sorted(active):
            if a in matched or a in protected or pairs >= limit:
                continue
            candidates = [b for b in adj[a] if b not in matched and b not in protected]
            if not candidates:
                continue
            def rank(b):
                w = adj[a][b]
                score = w if method == 'raw_HEM' else w / math.sqrt(degree[a]*degree[b])
                if method == 'vector_HEM':
                    dist2 = sum((sums[a][j]/size[a]-sums[b][j]/size[b])**2 for j in range(9))
                    ward_per_member = size[a]*size[b]/(size[a]+size[b])**2 * dist2
                    score /= 1 + ward_per_member
                return (-score, b)
            b = min(candidates, key=rank)
            p = parent((a, b), 'connected_contraction')
            remap[a] = remap[b] = p
            matched.update((a, b))
            pairs += 1
        if not remap:
            break
        owner = [remap.get(a, a) for a in owner]
        active = (active - matched) | set(remap.values())
        rounds_used += 1
    structural_count = len(active)
    if structural_count > target:
        # A navigation container is explicitly NOT a community. Deterministic
        # balanced contiguous ID bins provide a bounded fallback, including isolates.
        remaining = sorted(active - protected)
        slots = target - len(protected)
        remap = {}
        for i in range(slots):
            group = remaining[i*len(remaining)//slots:(i+1)*len(remaining)//slots]
            if len(group) > 1:
                p = parent(group, 'navigation_container')
                remap.update((a, p) for a in group)
        owner = [remap.get(a, a) for a in owner]
        active = set(owner)
    return owner, sorted(active), children, size, kind, structural_count, rounds_used


def verify(n, edges, result, target, protected):
    owner, roots, children, size, kind, _, _ = result
    assert len(roots) <= target
    assert sum(size[r] for r in roots) == n
    assert all(owner[p] == p for p in protected)
    visited = set()
    for root in roots:
        stack = [root]
        while stack:
            a = stack.pop()
            assert a not in visited
            visited.add(a)
            if a < n:
                assert owner[a] == root
            else:
                assert sum(size[b] for b in children[a]) == size[a]
                stack.extend(children[a])
    assert all(i in visited for i in range(n))
    buckets = bucketize(edges, owner)
    seen = set()
    for (a, b, directed, relation), ids in buckets.items():
        for rid in ids:
            assert rid not in seen
            seen.add(rid)
            u, v, d, r = edges[rid]
            x, y = owner[u], owner[v]
            if not d:
                x, y = min(x,y), max(x,y)
            assert (x, y, d, r) == (a, b, directed, relation)
    assert seen == set(range(len(edges)))
    internal = sum(len(ids) for (a,b,_,_), ids in buckets.items() if a == b)
    external = sorted((len(ids) for (a,b,_,_), ids in buckets.items() if a != b), reverse=True)
    shown = sum(external[:250])
    # Display one geometry per unordered block pair; direction/type stay in
    # nested typed buckets, not discarded. Internal records have no edge glyph.
    pair_counts = Counter()
    for (a,b,d,r), ids in buckets.items():
        if a != b:
            pair_counts[(min(a,b),max(a,b))] += len(ids)
    pair_shown = sum(sorted(pair_counts.values(),reverse=True)[:250])
    # Exact within-group squared deviation from additive sufficient statistics.
    vectors = features(n,edges)
    sums = defaultdict(lambda: [0.0]*9)
    sq = Counter()
    for v,x in enumerate(vectors):
        a = owner[v]
        for j,value in enumerate(x):
            sums[a][j] += value
        sq[a] += sum(value*value for value in x)
    distortion = sum(max(0,sq[a]-sum(v*v for v in sums[a])/size[a]) for a in roots)/n
    assert sum(pair_counts.values()) == sum(external)
    assert internal + pair_shown + (sum(external)-pair_shown) == len(edges)
    return dict(roots=len(roots), structural_roots=result[-2], rounds=result[-1],
                nav=sum(kind[r]=='navigation_container' for r in roots),
                max_group=max(size[r] for r in roots), internal=internal,
                external_bundles=len(external), shown_external=shown,
                hidden_external=sum(external)-shown,
                visible_bundles=min(250,len(external)), pair_bundles=len(pair_counts),
                pair_shown=pair_shown, pair_hidden=sum(external)-pair_shown,
                pair_visible=min(250,len(pair_counts)), mean_feature_sse=round(distortion,8),
                records_verified=len(seen))


def run(n, target, seed):
    assert n >= 1000 and n % 1000 == 0
    for family in ('planted', 'dense', 'random', 'star', 'disconnected'):
        edges = fixture(family,n,seed)
        digest = sha256(json.dumps(edges,separators=(',', ':')).encode()).hexdigest()
        protected = (0,) if family == 'star' else ()
        for method in ('raw_HEM','normalized_HEM','vector_HEM'):
            start = time.perf_counter()
            result = compress(n, edges, target, method, protected)
            elapsed = time.perf_counter()-start
            stats = verify(n,edges,result,target,protected)
            replay = compress(n, edges, target, method, protected)
            assert result == replay
            print(json.dumps(dict(family=family,n=n,m=len(edges),seed=seed,
                                  fixture_sha256=digest,method=method,
                                  compression_seconds=round(elapsed,6),**stats),sort_keys=True))


if __name__ == '__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--nodes',type=int,default=10000)
    parser.add_argument('--target',type=int,default=100)
    parser.add_argument('--seed',type=int,default=713)
    a=parser.parse_args()
    run(a.nodes,a.target,a.seed)
