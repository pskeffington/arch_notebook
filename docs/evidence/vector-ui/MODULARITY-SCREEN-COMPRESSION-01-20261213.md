# Modularity-guided screen compression

**Task / owner:** large-scale topology graphing / Codex orchestrator  
**Branch:** `codex/ui-00-chart-nested-conditions`  
**Source commit before change:** `3247d63dd0b7c4e8e57820f6505df519fb2c8889`  
**Source SHA-256 (`src/main.rs`):** `b980105129d691c02b52eb46abc8a4627a1b47bc98d7fca2aa02178a73ded49a`

## Change

Screen-cell overlap still limits which quotient vertices may contract. Among those candidates, the renderer now computes the gamma=1 local modularity change numerator

`ΔQ × common positive factor = wᵢⱼ − kᵢkⱼ/(2m)`

using distinct endpoint-pair weight `wᵢⱼ`, complete quotient degree volumes, and internal pair volume. Each unique undirected pair internal to a quotient node contributes two to its degree, matching the modularity self-loop convention. Focused views use the induced focus graph's volume. Positive-gain candidates are processed strongest first; nonpositive candidates remain separate.

Quotient bridges and the existing low-relative-strength signal become hard incompatibilities during contraction, so a path through other vertices cannot make their endpoints collapse into one mark. Proxy, articulation, and maximum-core protection remain in effect. This is a one-pass local modularity screen, not a globally optimal partition, exact modularity agglomeration, conductance guarantee, or cut-preserving sparsifier. The low-relative-strength flag remains a heuristic.

## Verification

| Command / fixture | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` | **PASS**, exit 0; six existing dead-code warnings |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_screen_compression -- --nocapture` | **PASS**, 8 passed; includes negative modularity dense-cluster preservation, cut incompatibility, disconnected components, and page-stable topology |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline focused_parent_recomputes_relative_strength_in_its_induced_graph -- --nocapture` | **PASS**, 1 passed |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline` | **PASS**, 259 passed, 0 failed, 21 ignored; 17.11 s |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --nocapture` | **PASS**, synthetic 100k entities / 1m links / 10k quotient nodes; 56 visible nodes, 240 edges, 15.898 ms max cold frame, 6.991 ms max warmed frame; quotient preparation 4.847 / 2.884 ms cold / warm |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --nocapture` | **PASS**, generated 100k entities / 1m links; hierarchy analysis 9.863 s, 13.884 / 4.935 ms cold / warm quotient frames, 1,215,420 KiB peak RSS |

An earlier dynamic component-recalculation prototype missed the 16.7 ms frame gate at 28–32 ms and was replaced before this evidence run. The final local-gain pass meets the measured cold-frame gate on the 10k-node rendering fixture, with limited headroom. Results are headless Linux CPU measurements; native GPU/compositor timing and the named Clinton mailbox rendering are not verified.

**Changed paths:** `src/main.rs`, `README.md`, `RELEASING.md`, this evidence note.  
**Next action:** continue large-scale analyst review and native/GPU acceptance; do not treat this graph heuristic as a formal cut guarantee.
