//! Release-profile full community detector benchmark.
//!
//! Run from the repository root with:
//! `CARGO_TARGET_DIR=/tmp/community-detection-bench-target cargo run --release --offline --manifest-path benchmarks/community-detection/Cargo.toml`
//!
//! For a baseline comparison, copy this benchmark directory into a clean
//! worktree at the baseline commit; the module path below resolves that
//! worktree's `src/community.rs`.

#[path = "../../../src/community.rs"]
mod community;

use std::hint::black_box;
use std::time::Instant;
use uuid::Uuid;

fn measure(label: &str, nodes: &[(Uuid, &str)], edges: &[(Uuid, Uuid)]) {
    let mut times = Vec::new();
    for _ in 0..7 {
        let start = Instant::now();
        let groups = community::detected_communities(nodes.iter().copied(), edges.iter().copied());
        black_box(groups.iter().map(Vec::len).sum::<usize>());
        times.push(start.elapsed().as_nanos());
    }
    times.sort_unstable();
    println!(
        "{label}: nodes={} records={} median_ms={:.3} samples=7",
        nodes.len(),
        edges.len(),
        times[3] as f64 / 1_000_000.0
    );
}

fn main() {
    let large_nodes: Vec<_> = (0..10_000)
        .map(|index| (Uuid::from_u128(index as u128 + 1), "entity"))
        .collect();
    let sparse: Vec<_> = (0..100_000)
        .map(|index| {
            let from = index % 10_000;
            let to = (from + 1 + (index / 10_000) % 97) % 10_000;
            (large_nodes[from].0, large_nodes[to].0)
        })
        .collect();
    let duplicate_reverse: Vec<_> = (0..100_000)
        .map(|index| {
            let base = index % 10_000;
            let from = base;
            let to = (base + 1 + (base % 97)) % 10_000;
            if (index / 10_000) % 2 == 0 {
                (large_nodes[from].0, large_nodes[to].0)
            } else {
                (large_nodes[to].0, large_nodes[from].0)
            }
        })
        .collect();
    let hub: Vec<_> = (0..100_000)
        .map(|index| (large_nodes[0].0, large_nodes[(index % 9_999) + 1].0))
        .collect();

    let corpus_nodes: Vec<_> = (0..2_813)
        .map(|index| (Uuid::from_u128(index as u128 + 1), "entity"))
        .collect();
    let corpus_shape: Vec<_> = (0..6_173)
        .map(|index| {
            let from = index % 2_813;
            let to = (from + 1 + (index / 2_813) % 37) % 2_813;
            (corpus_nodes[from].0, corpus_nodes[to].0)
        })
        .collect();

    measure("sparse_10k_100k", &large_nodes, &sparse);
    measure("duplicates_10k_100k", &large_nodes, &duplicate_reverse);
    measure("hub_10k_100k", &large_nodes, &hub);
    measure(
        "clinton_sized_synthetic_2813_6173",
        &corpus_nodes,
        &corpus_shape,
    );
}
