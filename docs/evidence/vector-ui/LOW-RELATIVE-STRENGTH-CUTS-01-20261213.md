# Low-relative-strength ties in compressed topology

**Task / owner:** Large-scale graph compression QA / Codex orchestrator
**Branch:** `codex/ui-00-chart-nested-conditions`
**Baseline:** `14ea3e90969d0f16814da89c490ce2588b9c3bee`
**Source SHA-256 (`src/main.rs`):** `130be31079e24f0c12b0b81c3c9571b278dbd4180809697c789d9a06590d60b6`

## Change

At each quotient hierarchy level, the analysis worker computes the incident distinct-endpoint-pair weight and tie count for every vertex. An edge is a **low-relative-strength tie** when its weight is strictly below the mean incident tie weight at both endpoints. This endpoint-local rule has no global weight cutoff and is independent of repeated-record volume and direction.

The screen coarsener will not merge vertices across these ties. They render pink and their hover reports how many represented source ties met the criterion. Parent focus recalculates the signal from only the induced focus edges, rather than reusing classifications from the whole graph. Formal quotient bridges still render amber and retain their stronger meaning: removing that one edge disconnects the hierarchy-level component. The UI calls low-relative-strength edges a screening signal, not a certified cut.

The regression fixture has two dense triangles with internal edge weight 10 and two cross ties of weight 1. Neither cross tie is a bridge, but both are low relative to the incident ties at each endpoint. Compression retains three visible marks (one protected dense-core representative, the other triangle's peer mark, and the second dense group) and keeps both cross ties visible. All 62 distinct endpoint-pair weights remain represented as external or internal ties.

## Verification

| Command / fixture | Result |
|---|---|
| `hierarchy_marks_edges_weaker_than_both_endpoint_mean_strengths` | **PASS** — cross ties are flagged; within-triangle ties are not; graph has no bridges |
| `focused_parent_recomputes_relative_strength_in_its_induced_graph` | **PASS** — an edge flagged globally is unflagged after focus removes its high-strength outside ties |
| `dense_screen_compression_preserves_low_strength_multi_edge_cut_signal` | **PASS** — 3 marks, 2 pink cross edges, explicit hover wording, all 62 pair weights conserved |
| `dense_screen_compression_preserves_quotient_bridge_cuts` | **PASS** — existing amber formal-bridge behavior remains intact |
| `dense_screen_compression_conserves_aggregate_counts_across_edge_pages` | **PASS** — dense same-cell graph still compresses and conserves counts |
| `dense_chart_paints_community_quotient_edges_instead_of_sampled_routes` | **PASS** — legend explains pink local-strength signal and existing cut symbols |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | **PASS** — 256 passed, 0 failed, 21 ignored; 80.45 s |
| `cargo fmt --all -- --check && CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline && CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --locked --offline && CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline && git diff --check` | **PASS**, exit 0; optimized app build completed in 2m34s. Six existing dead-code warnings were emitted. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --nocapture` | **PASS 4/4** — max preparation 15.531, 13.604, 13.176, 14.211 ms; max warmed frame 5.953, 5.270, 5.393, 5.040 ms; 100k entities / 1m links / 10k communities |
| Post-push repeat: same optimized overview stress command | **PASS 1/1** — 56 visible nodes, 240 edges; maximum preparation 13.414 ms and maximum warmed frame 4.367 ms |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --nocapture` | **PASS** — 100k/1m, hierarchy counts `[50,000,8]`, focused parent 4,938 communities / 9,876 entities, cold/warm quotient frame 14.761 / 6.032 ms, analysis 9.665 s, peak RSS 1,666,736 KiB (~1.67 GB) |
| Post-push repeat: same optimized hierarchy worker stress command | **PASS** — analysis 9.012 s, cold/warm quotient frame 13.447 / 3.447 ms, peak RSS 1,677,724 KiB (~1.68 GB); process high-water mark was already 1,105,632 KiB before worker start |

## Limits and interpretation

This local mean-strength rule is not formal conductance, edge connectivity, or a min-cut algorithm. It can miss a weak cut if the cross-edge weights are not locally weak at both endpoints, and it can preserve a low-weight tie that is redundant through stronger paths. Use amber bridge markings for certified single-edge cuts; use the pink signal to locate ties worth inspecting in Analysis/Connections. Edge aggregation above the 240-edge budget remains explicitly paginated.

Native GPU rendering and the named August 31 Clinton corpus remain unverified in this environment. PCI enumeration sees a Radeon RX 9060 XT using `amdgpu`, but `/dev/dri` is absent from the execution sandbox; the exact requested PDF was not found in the checked workspace paths. This is branch QA evidence, not release approval.

**Changed paths:** `src/main.rs`, `README.md`, `RELEASING.md`, this evidence note.
The four-run overview maximum preparation time (15.531 ms) is close to the 16.7 ms frame budget, although all four runs pass. A post-push repeat measured 13.414 ms preparation and 4.367 ms warmed frame. The hierarchy worker repeat passed the 180-second gate, though the 1.68 GB peak is material; because the process was already at 1.11 GB before the worker started, the full peak must not be attributed to analysis alone. Continue profiling memory phases and native rendering on representative input.

**Next action:** commit and push this feature-branch update. Continue with GPU and named-corpus acceptance when their runtime/input are available.
