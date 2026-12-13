# Modularity-guided screen compression

**Task / owner:** large-scale topology graphing / Codex orchestrator  
**Branch:** `codex/ui-00-chart-nested-conditions`  
**Source commit before this QA extension:** `0e1c9d5553f1f2e79531c8819b0ad03fbea4bb31`
**Source SHA-256 (`src/main.rs`):** `d200fddd155e9447d19e8dd830e5ba892bd446f052f7f77705fd2c1a698857b4`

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
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline` | **PASS**, 260 passed, 0 failed, 21 ignored; 17.98 s |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --nocapture --test-threads=1` | **FLAKY / FRAME GATE FAILS INTERMITTENTLY**. Synthetic 100k entities / 1m links / 10k quotient nodes; 56 visible nodes, 240 edges. Repeated cold-frame samples ranged 15.218–20.165 ms against the 16.7 ms limit. Passing samples reported 4.099–4.603 ms overview preparation and 7.035–7.798 ms maximum warmed frame. A diagnostic over-budget sample showed 4.539 ms overview preparation, 7.679 ms canvas rendering, and 18.309 ms total app update. The variability means this opt-in cold-frame gate is not a stable PASS. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline file_menu_opens_and_renders_100k_entity_1m_link_case -- --ignored --nocapture --test-threads=1` | **PASS**, generated File → Open fixture: 100k entities / 1m links, 455,593,839 bytes, SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`; 50k base communities, 2 hierarchy levels, worker analysis 10.485 s, first topology frame 2.915 ms. The reported 14.215 s elapsed through analysis includes the worker time; it is not file-read latency. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --nocapture` | **PASS**, generated 100k entities / 1m links; hierarchy analysis 9.863 s, 13.884 / 4.935 ms cold / warm quotient frames, 1,215,420 KiB peak RSS |

An attempted dynamic quotient-edge priority queue was removed after it raised the synthetic overview frame to 30–37 ms. The committed one-pass local modularity screen is restored. The File → Open flow now has an opt-in end-to-end stress check through production community analysis and topology rendering. The 10k-node cold-frame budget remains intermittent on this headless host; passing isolated samples do not establish a stable frame-time PASS. Native GPU/compositor timing and named Clinton mailbox rendering are not verified.

**Changed paths:** `src/main.rs`, `README.md`, `RELEASING.md`, this evidence note.  
**Next action:** reduce or isolate the unstable 10k-node cold-frame cost, then repeat the scale gate; continue native/GPU and corpus acceptance. Do not treat this graph heuristic as a formal cut guarantee.
