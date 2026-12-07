//! Standalone release microbenchmark for simple-edge deduplication.
//! Run with: rustc -C opt-level=3 -C lto -o /tmp/community-edge-dedup \
//!   scripts/benchmark-community-edge-dedup.rs && /tmp/community-edge-dedup
//! This isolates edge normalization; it does not measure full partition time.

use std::collections::{BTreeSet, HashSet};
use std::hint::black_box;
use std::time::Instant;

fn bench(name: &str, edges: &[(usize, usize)], samples: usize) {
    let mut tree = Vec::with_capacity(samples);
    let mut hash = Vec::with_capacity(samples);
    for _ in 0..samples {
        let start = Instant::now();
        let mut ordered = BTreeSet::new();
        for &(a, b) in edges {
            ordered.insert(if a < b { (a, b) } else { (b, a) });
        }
        black_box(ordered.len());
        tree.push(start.elapsed().as_nanos());

        let start = Instant::now();
        let mut hashed = HashSet::new();
        for &(a, b) in edges {
            hashed.insert(if a < b { (a, b) } else { (b, a) });
        }
        black_box(hashed.len());
        hash.push(start.elapsed().as_nanos());
    }
    tree.sort_unstable();
    hash.sort_unstable();
    let unique = edges
        .iter()
        .map(|&(a, b)| if a < b { (a, b) } else { (b, a) })
        .collect::<BTreeSet<_>>()
        .len();
    println!(
        "{name}: input_edges={} unique_edges={unique} samples={samples} tree_median_ns={} hash_median_ns={} speedup={:.3}x",
        edges.len(),
        tree[samples / 2],
        hash[samples / 2],
        tree[samples / 2] as f64 / hash[samples / 2] as f64
    );
}

fn main() {
    const ENTITY_COUNT: usize = 10_000;
    const EDGE_COUNT: usize = 100_000;
    let sparse: Vec<_> = (0..EDGE_COUNT)
        .map(|index| {
            let from = index % ENTITY_COUNT;
            (from, (from + 1 + (index / ENTITY_COUNT) % 97) % ENTITY_COUNT)
        })
        .collect();
    let duplicate_reverse: Vec<_> = (0..EDGE_COUNT)
        .map(|index| {
            let base = index % 10_000;
            let from = base;
            let to = (base + 1 + (base % 97)) % ENTITY_COUNT;
            if (index / 10_000) % 2 == 0 {
                (from, to)
            } else {
                (to, from)
            }
        })
        .collect();
    let hub: Vec<_> = (0..EDGE_COUNT)
        .map(|index| (0, (index % (ENTITY_COUNT - 1)) + 1))
        .collect();

    bench("sparse_10k_100k", &sparse, 15);
    bench("duplicate_reverse_10k_100k", &duplicate_reverse, 15);
    bench("hub_10k_100k", &hub, 15);
}
