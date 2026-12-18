# Directed contact overlap in screen compression — 2026-12-18

- **Task / owner:** Large-scale graph compression refinement / Codex implementation session
- **Baseline:** `06b4f21b8d0b6ff31611f15cb657ec0573c31588` on `codex/screen-centrality-rank-retention-20261217`
- **Scope:** Add a deterministic, bounded directed-neighborhood similarity tie-break to screen-level quotient contractions and document it for analysts. No new dependency or case-file change.
- **Data:** Synthetic graph fixtures only. This is not Clinton-corpus validation.

## Change

Screen merge candidates remain ordered first by SCC policy and directed-modularity gain. When those are equal, a four-seed MinHash sketch compares distinct incoming and outgoing quotient-neighbor sets and favors greater estimated overlap. This is a candidate scheduling tie-break only: it does not admit a zero/negative-gain merge, bypass conductance checks, or override bridge, articulation, weak-tie, two-edge-cut, proxy, or core protections. The exact weighted contact-profile role fold remains a separate operation.

The sketch is deliberately approximate and uses the pre-contraction candidate graph. It is not a graph metric, community label, or evidence of social similarity. It does not make quotient path lengths or centrality exact; use the path/portal audits and drilldown for those questions.

## Verification

- `cargo fmt --all -- --check` — **PASS**, exit 0.
- `git diff --check` — **PASS**, exit 0.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline directed_contact_minhash -- --test-threads=1` — **PASS**, exit 0; 1 passed.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline directed_screen_merge_ties_prefer_contact_overlap_after_modularity -- --test-threads=1` — **PASS**, exit 0; 1 passed. Confirms overlap breaks an equal-gain tie, while a strictly higher modularity gain retains priority.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline screen_compression -- --test-threads=1` — **PASS**, exit 0; 19 passed, 0 failed, 1 ignored.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` — **PASS**, exit 0; synthetic 100k-entity / 1m-link debug fixture.
- `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline screen_ -- --test-threads=1` — **PASS**, exit 0; release build 4m03s, then 44 passed, 0 failed, 1 ignored.
- `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --exact --nocapture --test-threads=1` — **PASS**, exit 0; 1 passed in 3.21s on the final release test binary.

## Optimized scale result

The fixture retained 100,000 entities and 1,000,000 links, analyzed 10,000 communities, and rendered 46 overview nodes / 47 selected quotient edges. A forced 10,000-group fold produced 2 screen nodes / 1 edge and conserved 99,980 folded plus 20 visible distinct pairs, and 49,999,996 folded plus 5,004 visible records. The portal-hop audit changed 0 of 2,162 compared distances (maximum delta 0). The ordinary quotient still shortened 2,115 of 2,162 comparable paths, with maximum delta 9,685; it remains an overview, not a path-length or centrality representation.

Measured optimized diagnostics: maximum preparation frame 6.252 ms; dense overview preparation 0.290 ms; maximum warmed frame 0.654 ms; warmed overview preparation 0.019 ms. These are headless egui test measurements, not native GPU/compositor timings.

## Result and open work

The graph-aware tie-break is integrated and verified at unit, regression, and synthetic 100k/1m scale. The current production topology UI still needs analyst-level route endpoint selection/highlighting, and the real Clinton mailbox plus native interaction acceptance remain separate open checks. Do not claim those as passed based on these fixtures.
