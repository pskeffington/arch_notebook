# Modularity-guided screen compression

**Task / owner:** large-scale topology graphing / Codex orchestrator  
**Branch:** `codex/ui-00-chart-nested-conditions`  
**Source commit before this QA extension:** `d4852dc074edfe962d1af78771aa971d5c2b51b8`
**Source SHA-256 (`src/main.rs`):** `1ba0bbf2b98256ca8f85a897b51405f56b8dd5370d77c37d2ecf794ecf3c6a62`

## Change

Screen-cell overlap still limits which quotient vertices may contract. Among those candidates, the renderer now computes the gamma=1 local modularity change numerator

`ΔQ × common positive factor = wᵢⱼ − kᵢkⱼ/(2m)`

using distinct endpoint-pair weight `wᵢⱼ`, complete quotient degree volumes, and internal pair volume. Each unique undirected pair internal to a quotient node contributes two to its degree, matching the modularity self-loop convention. Focused views use the induced focus graph's volume. Positive-gain candidates are processed strongest first; nonpositive candidates remain separate.

Quotient bridges and the existing low-relative-strength signal become hard incompatibilities during contraction, so a path through other vertices cannot make their endpoints collapse into one mark. Proxy, articulation, and maximum-core protection remain in effect. This is a one-pass local modularity screen, not a globally optimal partition, exact modularity agglomeration, conductance guarantee, or cut-preserving sparsifier. The low-relative-strength flag remains a heuristic.

The un-focused topology overview is now cached across frames. Its key covers the analysis allocation, viewport rectangle, zoom, pan, edge page, and hierarchy level; focused views keep their existing path. A cache regression confirms reuse for matching inputs and recomputation for changed analysis, page, or zoom.

## Verification

| Command / fixture | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` | **PASS**, exit 0; four existing dead-code warnings |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_screen_compression -- --nocapture` | **PASS**, 8 passed; includes negative modularity dense-cluster preservation, cut incompatibility, disconnected components, and page-stable topology |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline topology_graph_overview_cache_reuses_only_matching_view_inputs -- --nocapture` | **PASS**, 1 passed; cache reuses matching view inputs and invalidates on analysis, page, and zoom changes |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline focused_parent_recomputes_relative_strength_in_its_induced_graph -- --nocapture` | **PASS**, 1 passed |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline` | **PASS ON REPEAT**, 261 passed, 0 failed, 21 ignored; 18.39 s. The first full-suite attempt had one unrelated Connections progress-frame sample at 16.917 ms; its ready frame and warmed median passed, and the full-suite repeat passed. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --nocapture --test-threads=1` | **COLD FRAME NEAR LIMIT**. Synthetic 100k entities / 1m links / 10k quotient nodes; 56 visible nodes, 240 edges. After adding the overview cache, one run measured 16.760 ms cold and failed the 16.7 ms gate; a direct repeat passed at 16.134 ms. The passing run measured 3.960 ms cold / 2.584 ms warmed overview preparation and 6.060 ms maximum warmed frame. Cold performance remains close to and intermittently over budget. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline file_menu_opens_and_renders_100k_entity_1m_link_case -- --ignored --nocapture --test-threads=1` | **PASS**, generated File → Open fixture: 100k entities / 1m links, 455,593,839 bytes, SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`; 50k base communities, 2 hierarchy levels, worker analysis 10.461 s, first topology frame 3.468 ms. The reported 13.847 s elapsed through analysis includes worker time; it is not file-read latency. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --nocapture` | **PASS**, generated 100k entities / 1m links; hierarchy analysis 9.863 s, 13.884 / 4.935 ms cold / warm quotient frames, 1,215,420 KiB peak RSS |

An attempted dynamic quotient-edge priority queue was removed after it raised the synthetic overview frame to 30–37 ms. Reducing the visible edge budget to 160 also failed to improve the cold frame and was reverted, preserving the 240-edge overview. The un-focused overview cache improves repeated preparation from 3.960 ms cold to 2.584 ms warm in the measured sample; cold frames remain near the budget. The File → Open flow now has an opt-in end-to-end stress check through production community analysis and topology rendering. Native GPU/compositor timing and named Clinton mailbox rendering are not verified.

**Changed paths:** `src/main.rs`, `README.md`, `RELEASING.md`, this evidence note.  
**Next action:** reduce the 10k-node cold-frame cost and repeat the scale gate; continue native/GPU and corpus acceptance. Do not treat this graph heuristic as a formal cut guarantee.
