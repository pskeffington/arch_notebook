# Compressed node degree QA — 2026-12-13

## Result

**PASS** for the added compressed-node structural degree and its scale regression. Each on-screen compressed node now reports the number of distinct adjacent on-screen quotient nodes. The count comes from complete hierarchy adjacency, so it is unchanged by tie-page selection and parallel source records. Node radius uses this degree alongside the number of detected communities. Existing quotient bridge, articulation, proxy, and connected-component protections remain in effect.

The underlying graph hierarchy continues to use modularity communities and weighted quotient edges whose weights count distinct underlying entity pairs. Screen compression contracts only connected same-cell quotient vertices, keeps bridge and articulation cuts visible, and leaves proxies explicit. This change exposes another graph measure after contraction: the distinct degree of each displayed quotient node.

Independent code review: **PASS**, no correctness blocker. The reviewer confirmed that the count uses complete adjacency, ignores offscreen/focus-excluded nodes, skips invalid indices, and remains independent of pagination. Residual coverage: a high-degree dense-visibility stress case is not covered specifically for this added second adjacency scan; hand-built analyses without hierarchy adjacency leave the metric at zero, while production analysis always supplies that adjacency.

## Provenance

- Repository: `arch_notebook`
- Branch: `codex/ui-00-chart-nested-conditions`
- Baseline commit: `badbb58e77ecbd63338f05ca6b17ef598b70c969`
- Candidate source: `src/main.rs`
- Candidate source SHA-256: `8e8b8a63cf791a8cf13256bc6218f81242d2835e723f802416c92d5918c5211b`

## Verification

All commands ran offline and against the repository lockfile:

| Command | Result |
| --- | --- |
| `rustfmt --edition 2024 src/main.rs` | PASS, exit 0 |
| `git diff --check` | PASS, exit 0 |
| `cargo test compressed_node_neighbor_degree_uses_full_distinct_quotient_adjacency` | PASS, 1 test |
| `cargo test dense_screen_compression_` | PASS, 6 tests |
| `cargo test dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --nocapture` | PASS, debug stress; overview prepare 19.763 ms cold / 14.893 ms warm in one run, 21.115 ms / 16.011 ms in a repeat |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline compressed_node_neighbor_degree_uses_full_distinct_quotient_adjacency` | PASS, 1 test |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --nocapture` | PASS, 100k entities / 1m links / 10k communities; overview prepare 2.888 ms cold / 1.298 ms warm; warm full frame 3.562 ms |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | PASS, 249 passed / 0 failed / 21 ignored; 82.12 s |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` | PASS, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --locked --offline` | PASS, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline` | PASS, exit 0 |
| `git diff --check` | PASS, exit 0 |

The debug stress timings include instrumentation and exceed a 16.7 ms frame budget in some samples. The optimized release stress remains below the budget. The pass establishes headless CPU performance, not native display/GPU behavior.

`cargo check` and both product builds emitted five `dead_code` warnings in dense overview fields and test helper entrypoints; all commands exited successfully.

## Limits and next step

Tie geometry and edge hover summaries still show a page of up to 240 source interactions. The new node degree is complete and independent of that page, but per-edge aggregates across the full contracted display quotient are not yet precomputed. The retained Clinton corpus was unavailable for this run. Native interaction and GPU rendering remain unverified.
