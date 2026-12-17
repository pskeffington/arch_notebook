# Directed role-equivalence screen compression — 2026-12-16

**Task / owner:** Integrate structural-equivalence grouping into topology screen compression / Codex
**Source commit:** `4e29d6a5544ae3d6bc4d9ceed8312f3f084d23b7`
**Scope:** Add an exact directed-contact-profile quotient after ordinary screen merges; preserve edge counts, articulation structure, protected anchors, and the Preserve SCCs policy.

## Behavior

The screen quotient now has a second, distinct way to summarize nodes. After ordinary connected-node contractions, it groups unprotected quotient vertices in the same screen cell when their weighted incoming and outgoing neighbor profiles match exactly. The vertices do not need an edge between them. Their separate identities remain represented by the compressed node, and their external directed ties aggregate onto the role node. The role fold creates no internal tie.

The role pass skips empty profiles because large-view component tiles summarize small complete weak components separately. It also skips profiles that touch an articulation vertex or a flagged bridge, weak tie, or certified two-edge cut: otherwise equivalent nodes could erase a separator from the rendered quotient. Proxy, core, and other protected vertices remain separate. With **Preserve SCCs**, role members must also have the same directed SCC id.

This exact-profile pass is intentionally separate from positive-gain directed-modularity merges. It is a structural-equivalence quotient, not a claim that the grouped vertices are adjacent or interchangeable for paths and centrality. The node hover reports the number of represented quotient vertices grouped by exact directed role profile; the topology help describes the rule.

## Verification

Focused regressions cover:

- Nonadjacent nodes with identical directed contacts group, with no internal tie and exact aggregate volume conservation.
- Reversed direction profiles remain distinct.
- Protected anchors remain separate.
- The production compression path respects **Preserve SCCs**.
- A 1,300-vertex / 196-directed-tie synthetic quotient groups 49 exact twin pairs, retains all 196 aggregate ties, and invents no within-group tie.
- Existing articulation and focused-parent topology checks remain intact.

Commands and observed results:

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline directed_screen_role_fold -- --nocapture` | **PASS**, 4 passed, 0 failed |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline dense_screen_compression_preserves_quotient_articulation_vertices -- --nocapture` | **PASS**, 1 passed, 0 failed |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline focused_parent_recomputes_cut_metrics_on_its_induced_graph -- --nocapture` | **PASS**, 1 passed, 0 failed |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, 1 passed. Synthetic 100k entities / 1m links; 50,000 base groups → 8 parent groups / 19 quotient edges; 5.717 ms cold quotient frame, 3.088 ms warm; peak RSS is recorded in the full command output and is not used as a role-grouping claim. This coarse fixture exercises production rendering, but the 8-node parent quotient does not stress role-pair reduction. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | **PASS**, 316 passed, 0 failed, 26 ignored, 96.57 s. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` | **PASS**, exit 0; 16 existing dead-code warnings. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline` | **PASS**, exit 0; 16 existing dead-code warnings. |
| `cargo fmt --all -- --check` and `git diff --check` | **PASS**, exit 0. |

## Acceptance limits

- **PASS:** The exact role-equivalence rule is integrated into production screen compression and protected by focused and scale-shaped regressions.
- **PASS:** Full offline debug suite, offline check, optimized release build, and formatting/diff gates pass on the candidate.
- **PARTIAL:** The 1,300/196 test validates role folding mechanics and count conservation; it is headless and does not reproduce the earlier 821-node screenshot fixture.
- **NOT PROVEN:** Exact profile equality can group fewer nodes than approximate similarity; this change does not prove acceptable readability for the 821-node view or the Clinton corpus.
- **BLOCKED:** Native interaction/readability review and Clinton-corpus validation were not available in this run. The Clinton-dependent retained-case test remains ignored until that file is mounted.

**Next action:** Recreate the deterministic 10k / 1,300-community fixture and compare role grouping against the 821-node baseline, including branch/cut preservation and edge readability. Then run native visual QA and the Clinton corpus when available.
