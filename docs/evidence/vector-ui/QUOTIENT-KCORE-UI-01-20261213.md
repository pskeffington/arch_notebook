# Quotient k-core values in compressed-node inspection

**Task / owner:** Large-scale graph UI and topology QA / Codex orchestrator
**Branch:** `codex/ui-00-chart-nested-conditions`
**Source commit:** `10a4c75b743781c1df0e02bb6c3c54a377d1199b` plus the current uncommitted candidate
**Source SHA-256 (`src/main.rs`):** `d5a503af292e82929b405eb3f7e3637ce4cf909a4c4547e22390c312507021ca`

## Change

Compressed graph-node hover now reports the range of quotient k-core numbers represented by that screen mark. A singleton reports one value; a screen-compressed node reports its minimum and maximum. This makes the structural cohesion measure used to retain a maximum-core representative inspectable by the analyst.

## Verification

| Command / fixture | Result |
|---|---|
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline quotient_core_numbers_match_peeling_oracle_for_all_graphs_through_six_vertices` | **PASS** — all 33,868 simple undirected graphs through six vertices match repeated k-core peeling; 0.72 s |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_screen_compression_preserves_quotient_bridge_cuts` | **PASS** — verifies visible core range `2`, compressed peer range `2`, bridge-attached leaf range `1`, and hover text |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | **PASS** — 253 passed, 0 failed, 21 ignored; 79.53 s |
| `cargo fmt --all -- --check && CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline && CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --locked --offline && CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline && git diff --check` | **PASS**, exit 0; optimized release build completed in 2m32s. Six existing dead-code warnings were emitted. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline dense_community_quotient_overview_bounds_100k_nodes_and_million_links -- --ignored --nocapture` | **PASS on retry** — 100k entities / 1m links / 10k communities; 56 visible nodes, 240 edges; 13.451 ms max prepare frame, 3.275 ms overview preparation, 5.329 ms max warmed frame, 1.925 ms warmed overview; 1.71 s |
| Same optimized overview stress, three consecutive invocations | **PASS 3/3** — max prepare frames 14.419, 13.756, and 14.304 ms; max warmed frames 5.367, 5.315, and 6.765 ms |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --nocapture` | **PASS** — 100k/1m, 2 hierarchy levels `[50,000,8]`, 8 quotient nodes / 19 edges; 10.120 ms cold / 2.656 ms warm frame; 8.630 s analysis; peak RSS 1,650,412 KiB |

The first viewport stress attempt on this candidate failed its 16.7 ms preparation gate at 17.056 ms. The immediate rerun and three additional consecutive runs passed at 13.451–14.419 ms. The first miss is retained as evidence of timing variance; the accepted result is not represented as consistently below the gate under all conditions.

## Limitations

The shown range summarizes quotient vertices represented by one screen node; it is not an entity-level core number and does not imply affiliation. The viewport compression remains a visual summary, not a lossless graph reduction. Native GPU rendering remains unverified: PCI enumeration sees a Radeon RX 9060 XT with `amdgpu`, but `/dev/dri` is absent in this execution environment, and `vulkaninfo` produced XCB surface errors without usable renderer evidence. Rendering of the named Clinton corpus also remains unverified; the requested August 31 Clinton PDF was not found in the checked local workspace paths. Supplemental Clinton-related QA PDFs exist under `/home/sysadmin/TRANSCRIBE-QA`, but they are not the named corpus used by prior acceptance requests.

**Changed paths:** `src/main.rs`, `README.md`, `RELEASING.md`, this evidence note.
**Next action:** commit and push this branch QA update. Continue native GPU and named-corpus acceptance when those inputs are available.
