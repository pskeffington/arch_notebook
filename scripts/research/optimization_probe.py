"""Graph display proof probes: exact edge selection and local frontier updates."""
from collections import Counter, defaultdict
from itertools import combinations
import json
import random
from compression_probe import fixture, compress, bucketize


class DSU:
    def __init__(self, vertices):
        self.p = {v: v for v in vertices}
        self.count = len(self.p)

    def find(self, x):
        while self.p[x] != x:
            self.p[x] = self.p[self.p[x]]
            x = self.p[x]
        return x

    def join(self, a, b):
        a, b = self.find(a), self.find(b)
        if a == b:
            return False
        self.p[max(a, b)] = min(a, b)
        self.count -= 1
        return True


def partition(vertices, pairs):
    d = DSU(vertices)
    for a, b in pairs:
        d.join(a, b)
    groups = defaultdict(list)
    for v in vertices:
        groups[d.find(v)].append(v)
    return sorted(tuple(sorted(g)) for g in groups.values())


def select(vertices, weights, budget, mandatory=()):
    """Exact maximum weight under weak connectivity, mandatory and cap constraints."""
    required = set(mandatory)
    if budget < 0 or not required <= weights.keys():
        raise ValueError('invalid budget or mandatory pair')
    if any(w < 0 for w in weights.values()):
        raise ValueError('nonnegative weights required')
    d = DSU(vertices)
    for a, b in sorted(required):
        d.join(a, b)
    ordered = sorted(weights, key=lambda e: (-weights[e], e))
    chosen = set(required)
    for e in ordered:
        if e not in chosen and d.join(*e):
            chosen.add(e)
    minimum = len(chosen)
    if minimum > budget:
        return None, minimum
    for e in ordered:
        if len(chosen) >= budget:
            break
        chosen.add(e)
    return chosen, minimum


def brute(vertices, weights, budget, mandatory):
    goal = partition(vertices, weights)
    best = None
    if len(mandatory) <= min(budget, len(weights)):
        for s in combinations(weights, min(budget, len(weights))):
            if mandatory <= set(s) and partition(vertices, s) == goal:
                val = sum(weights[e] for e in s)
                best = val if best is None else max(best, val)
    return best


def pair_weights(buckets):
    w = Counter()
    for (a, b, _, _), rows in buckets.items():
        if a != b:
            w[min(a,b), max(a,b)] += len(rows)
    return w


class Frontier:
    """Research-only mutable projection. Original edges and hierarchy are immutable."""
    def __init__(self, edges, owner, roots, children):
        self.edges = edges
        self.owner = owner[:]
        self.roots = set(roots)
        self.children = children
        self.buckets = {k: set(v) for k,v in bucketize(edges, owner).items()}
        self.inc = [[] for _ in owner]
        for i,(u,v,_,_) in enumerate(edges):
            self.inc[u].append(i)
            if v != u:
                self.inc[v].append(i)

    def leaves(self, a):
        stack = [a]
        while stack:
            u = stack.pop()
            if u in self.children:
                stack.extend(self.children[u])
            else:
                yield u

    def key(self, i):
        u,v,d,r = self.edges[i]
        a,b = self.owner[u],self.owner[v]
        if not d and a>b:
            a,b=b,a
        return a,b,d,r

    def update(self, remap):
        affected = {i for v in remap for i in self.inc[v]}
        for i in affected:
            key = self.key(i)
            self.buckets[key].remove(i)
            if not self.buckets[key]:
                del self.buckets[key]
        for v,a in remap.items():
            self.owner[v] = a
        for i in affected:
            self.buckets.setdefault(self.key(i),set()).add(i)
        return len(affected)

    def expand(self, p, cap):
        ch = self.children.get(p, ())
        if p not in self.roots or not ch or len(self.roots)-1+len(ch)>cap:
            return None
        moved = self.update({v:a for a in ch for v in self.leaves(a)})
        self.roots.remove(p)
        self.roots.update(ch)
        return moved

    def collapse(self, p):
        ch = self.children[p]
        assert set(ch) <= self.roots
        moved = self.update({v:p for v in self.leaves(p)})
        self.roots.difference_update(ch)
        self.roots.add(p)
        return moved

    def check(self):
        assert self.buckets == {k:set(v) for k,v in bucketize(self.edges,self.owner).items()}
        assert set(self.owner) == self.roots


def bounded_navigation(children, fanout=7):
    """Rebranch wide navigation nodes without changing their leaves or root IDs."""
    if fanout < 2:
        raise ValueError('fanout must be at least two')
    tree = dict(children)
    next_id = max(tree, default=-1)+1
    added = set()
    for root, original in children.items():
        level = list(original)
        while len(level)>fanout:
            upper = []
            for i in range(0,len(level),fanout):
                chunk = tuple(level[i:i+fanout])
                if len(chunk)==1:
                    upper.append(chunk[0])
                else:
                    tree[next_id] = chunk
                    upper.append(next_id)
                    added.add(next_id)
                    next_id += 1
            level = upper
        tree[root] = tuple(level)
    return tree,added


def check_navigation(edges, owner, roots, children):
    original = Frontier(edges,owner,roots,children)
    tree,added = bounded_navigation(children)
    f = Frontier(edges,owner,roots,tree)
    assert all(2<=len(ch)<=7 for ch in tree.values())
    for r in roots:
        assert sorted(original.leaves(r)) == sorted(f.leaves(r))
    max_visible = 0
    paths = 0
    # Follow one deterministic leaf path per navigation root; full rebuild oracle.
    for root in roots:
        if root not in children or len(children[root])<=7:
            continue
        stack = []
        a = root
        while a in tree:
            assert f.expand(a,120) is not None
            f.check()
            max_visible = max(max_visible,len(f.roots))
            stack.append(a)
            a = tree[a][0]
        for a in reversed(stack):
            f.collapse(a)
            f.check()
        assert f.owner==owner and f.roots==set(roots)
        paths += 1
    return dict(navigation_paths=paths,new_navigation_nodes=len(added),max_visible=max_visible)


def main():
    rng = random.Random(714)
    checked = 0
    for _ in range(600):
        vertices = list(range(rng.randrange(1,7)))
        weights = {e:rng.randrange(0,10) for e in combinations(vertices,2) if rng.random()<.55}
        mandatory = {e for e in weights if rng.random()<.3}
        budget = rng.randrange(len(weights)+2)
        s,minimum = select(vertices,weights,budget,mandatory)
        optimal = brute(vertices,weights,budget,mandatory)
        assert (s is None) == (optimal is None)
        if s is not None:
            assert mandatory <= s and len(s) <= budget
            assert partition(vertices,s) == partition(vertices,weights)
            assert sum(weights[e] for e in s) == optimal
        else:
            assert minimum > budget
        checked += 1
    print(json.dumps({'exhaustive_oracle_cases':checked}))
    for seed in (713,714,715):
        for family in ('planted','dense','random','star','disconnected'):
            n=10000
            edges=fixture(family,n,seed)
            owner,roots,children,*_ = compress(n,edges,100,'raw_HEM',(0,) if family=='star' else ())
            f=Frontier(edges,owner,roots,children)
            w=pair_weights(f.buckets)
            top=set(sorted(w,key=lambda e:(-w[e],e))[:250])
            selected,minimum=select(roots,w,250)
            assert selected is not None
            assert partition(roots,selected)==partition(roots,w)
            assert sum(w[e] for e in selected)<=sum(w[e] for e in top)
            moved=[]
            rejected=0
            for p in roots:
                if p not in children:
                    continue
                m=f.expand(p,120)
                if m is None:
                    rejected+=1
                    continue
                f.check()
                assert f.collapse(p)==m
                f.check()
                assert f.owner==owner and f.roots==set(roots)
                moved.append(m)
                if len(moved)==10:
                    break
            nav = check_navigation(edges,owner,roots,children) if family=='star' else {}
            print(json.dumps(dict(**nav,seed=seed,family=family,records=len(edges),bundles=len(w),components=len(partition(roots,w)),top_components=len(partition(roots,top)),forest_minimum=minimum,top_weight=sum(w[e] for e in top),selected_weight=sum(w[e] for e in selected),expanded=len(moved),rejected=rejected,min_rows=min(moved,default=None),max_rows=max(moved,default=None),mean_rows=round(sum(moved)/len(moved),1) if moved else None),sort_keys=True))


if __name__=='__main__':
    main()
