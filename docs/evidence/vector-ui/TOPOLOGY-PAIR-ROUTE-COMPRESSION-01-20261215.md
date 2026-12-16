# Distinct-pair route compression in dense chart views

- **Task / owner:** Continue large-scale graph QA and align dense chart drawing with graph topology / Codex
- **Branch:** `codex/ui-00-chart-nested-conditions`
- **Baseline:** `599540fb0a4a069810f69060af698b13c5472ac7`
- **Follow-up validation source:** `68bb5e10c22c468afee8bdfd46f821cda4698861`; a test-only GraphML frame-phase diagnostic was added during this continuation.
- **Scope:** Collapse repeated sampled relationship records to one visible route per directed topological tie in dense source-chart and navigator views, while preserving concrete source-record selection and Connections access.
- **Changed paths:** `src/main.rs`, this evidence report, `README.md`, and the run logs under `docs/evidence/vector-ui/artifacts/`.

## Finding

The topology quotient already weights inter-community ties by distinct entity pairs and keeps relationship-record volume separately. The dense source-chart overview did not follow that rule: its bounded sample could contain hundreds of records for one endpoint pair, and both the chart canvas and navigator painted those records as parallel routes.

An opt-in one-million-record / one-neighbor test exposed the cost. Before pair aggregation, an optimized release run failed its 16.7 ms frame gate at 20.652 ms; relationship painting consumed 8.770 ms. Additional runs showed that removing route painting exposed navigator and chart-panel costs, so both source-chart and navigator sampling now apply the same endpoint-pair rule.

## Change

Dense overview samples now collapse records using `(canonical endpoints, directedness)`. Undirected endpoint order is canonicalized; opposite directed arcs remain separate ties. If the selected source record belongs to a sampled tie, it replaces the other representative so clicking and selection retain exact record identity. The navigator uses the same aggregation. The UI disclosure says repeated endpoint pairs collapse to one tie and that all records remain in Connections.

The same large-record pass also replaces the growing per-neighbor record vector with fixed-size chunks that flatten on the worker, and lowers UI-thread scan slices from 2 ms to 1 ms. Relationship-label collision filtering now checks nearby screen cells instead of comparing each candidate against every accepted label. The million-record stress records the slowest progress-frame phases so future misses can be attributed.

The 100k-item GraphML UI stress initially recorded a 21.760 ms frame. Its harness now retains the highest frame number and app-update phases before applying the 16.7 ms gate. The diagnostic rerun and two additional runs measured 7.557, 12.831, and 6.114 ms; the worst sampled central-panel update was 5.478 ms. The initial miss is retained as a timing failure, while repeated evidence does not show a reproducible payload-application bottleneck.

This changes only the sampled dense overview. The underlying records, direction, labels, IDs, and one-million-record Connections expansion remain intact. It does not claim that the bounded overview is a complete graph sparsifier or that native GPU rendering has been validated.

## Verification

| Check | Result |
|---|---|
| Directed/undirected pair aggregation and selected-record representative regression | **PASS**, 1 passed |
| Dense chart labels and route picking regression | **PASS**, 1 passed |
| One-million parallel-record expansion and frame gate after chart + navigator aggregation | **PASS**, 3 consecutive optimized runs; 10.521, 12.499, and 11.590 ms maximum full progress frames; 0.019–0.028 ms relationship-paint phase |
| Current-head quotient paint stress, 100k entities / 1m links / 10k communities | **PASS**, 113 visible nodes / 240 edges; 7.882 ms maximum preparation frame and 2.279 ms maximum warmed frame |
| Current-head production hierarchy stress, 100k entities / 1m links | **PASS**, 50,000 base groups → 8 parents; all 100k entities represented; 7.851 ms cold and 2.840 ms warm quotient frames; 1.30 GiB peak RSS |
| Current-head production topology analysis, 100k entities / 1m links | **PASS**, 100k reachable, 88,959 groups and 866,169 interactions; all 1m records accounted for; 48-group/48-interaction map sample; 8.577 ms maximum complete frame |
| File → Open, generated 100k-entity / 1m-link case (455,593,839 bytes) | **PASS**, visible loading overlay for 612 UI frames; maximum loading frame 0.717 ms; load 17.569 s; first dense overview 3.238 ms; community detection 14.385 s; first topology view 1.830 ms |
| Cancel File → Open during 100k/1m worker load | **PASS**, cancellation at worker stage 3 and replacement 8-entity / 8-link case loaded |
| End-to-end GraphML UI import, 10k nodes / 90k links, 5,066,856-byte file | **PASS** in three instrumented runs at 7.557, 12.831, and 6.114 ms maximum UI frame; imported all entities and links in 5.7–6.2 s |
| Initial GraphML UI stress run | **FAIL**, one frame reached 21.760 ms; retained as a timing miss. The next three runs passed below the 16.7 ms frame gate with phase diagnostics. |
| Full optimized release suite, final instrumented-source run | **PASS**, 283 passed, 0 failed, 22 ignored, 18.01 s |
| Initial full-suite run | **FAIL**, one Connections overview progress frame reached 20.799 ms; 282 passed, 1 failed, 22 ignored. The exact Connections stress rerun passed at 11.215 ms first frame, 5.961 ms first-ready frame, and 3.777 ms warm median; the subsequent full suite passed. |
| Formatting and whitespace | **PASS**, `cargo fmt --all` and `git diff --check`, exit 0 |

Commands used:

The test binary was built at `/home/sysadmin/.cache/arch-notebook-validation-target`; the repo's prescribed `/tmp/arch-notebook-target` already occupied 4.5 GB while `/tmp` had 651 MB free. The build used the following commands:

```text
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-validation-target cargo test --release --locked --offline --no-run
/home/sysadmin/.cache/arch-notebook-validation-target/release/build/arch-notebook/61d7f5861b49ab99/out/arch_notebook-61d7f5861b49ab99 --exact --nocapture tests::dense_topology_route_sample_collapses_parallel_records_by_direction
/home/sysadmin/.cache/arch-notebook-validation-target/release/build/arch-notebook/61d7f5861b49ab99/out/arch_notebook-61d7f5861b49ab99 --exact --nocapture tests::dense_chart_auto_relationship_labels_preserve_routes_and_picking
/home/sysadmin/.cache/arch-notebook-validation-target/release/build/arch-notebook/61d7f5861b49ab99/out/arch_notebook-61d7f5861b49ab99 --ignored --exact --nocapture tests::one_million_parallel_records_expand_without_blocking_ui
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-validation-target cargo test --release --locked --offline
TMPDIR=/home/sysadmin/.cache/arch-notebook-case-stress /home/sysadmin/.cache/arch-notebook-validation-target/release/build/arch-notebook/61d7f5861b49ab99/out/arch_notebook-61d7f5861b49ab99 --ignored --exact --nocapture tests::file_menu_opens_and_renders_100k_entity_1m_link_case
TMPDIR=/home/sysadmin/.cache/arch-notebook-case-stress /home/sysadmin/.cache/arch-notebook-validation-target/release/build/arch-notebook/61d7f5861b49ab99/out/arch_notebook-61d7f5861b49ab99 --ignored --exact --nocapture tests::file_menu_cancels_100k_entity_1m_link_case_load
TMPDIR=/home/sysadmin/.cache/arch-notebook-case-stress /home/sysadmin/.cache/arch-notebook-validation-target/release/build/arch-notebook/61d7f5861b49ab99/out/arch_notebook-61d7f5861b49ab99 --ignored --exact --nocapture tests::graphml_import_applies_100k_items_without_blocking_the_ui
```

The complete test output is preserved in [the initial full-suite log](artifacts/PAIR-ROUTE-FULL-SUITE-INITIAL-20261215.log), [the passing full-suite rerun](artifacts/PAIR-ROUTE-FULL-SUITE-RERUN-20261215.log), [the final full-suite log](artifacts/PAIR-ROUTE-FULL-SUITE-FINAL-20261215.log), [the three-run one-million stress log](artifacts/TOPOLOGY-PAIR-ROUTES-1M-20261215.log), [the current-head 100k/1m quotient, hierarchy, and topology logs](artifacts/CURRENT-HEAD-TOPOLOGY-SCALE-20261215.log), [the File → Open 100k/1m log](artifacts/FILE-OPEN-100K-1M-CURRENT-HEAD-20261215.log), [the large-load cancellation log](artifacts/FILE-OPEN-CANCEL-100K-1M-CURRENT-HEAD-20261215.log), [the initial GraphML timing miss](artifacts/GRAPHML-UI-100K-CURRENT-HEAD-20261215.log), [the diagnostic GraphML rerun](artifacts/GRAPHML-UI-100K-CURRENT-HEAD-DIAGNOSTIC-20261215.log), and [two repeated GraphML runs](artifacts/GRAPHML-UI-100K-REPEATS-CURRENT-HEAD-20261215.log).

SHA-256: initial full suite `677d8aed0ad8e02a708450de2db79e27a8a26c29dca2396bcc4aee9179003284`; passing rerun `8a67de4d266d842c997752eb579e6380c7fb7d05daaabb32b668c5c3dfcea5a2`; final instrumented-source suite `bcd61b91f1f868bfddea0490299258eb6cf37bbe18306c5caed67c41b92e3f45`; three-run parallel-record stress `4ee2bee8da257796019aa7b565aa62f109b30cc0fc36679b0f4aba397da3e972`; current-head 100k/1m topology stress `1ebc53dd5fb55ea512805c54fb699de9f04152b921f0e6474932a73b1b3ae5a7`; File → Open stress `520f4e9f9dd55bad269838048b4b09f9605104d787f77ac94f9fb04257e465aa`; load cancellation `8ac03d1d9d487f338c1e4dcc8a3b244f62e51babcafd85f037ab92e2ceab14d2`; initial GraphML failure `78428d3e86c47de5b18994d884653a7cc9e56379f1876403b5a4f2aadc49677d`; GraphML diagnostic rerun `a6fe7887ea2ce0decd30fcc64b82bb065aaa4b06a9b89f20637f397e1288faf9`; GraphML repeats `6662c29d5e470d19e6ddd1f481fbfcbb081897f3b64643a41ab0fdf3caf88df8`.

## Acceptance and remaining checks

- One sampled route per distinct endpoint tie, preserving direction and selected record identity: **PASS**.
- Million-record Connections data and record identity remain inspectable: **PASS** in the headless production UI stress.
- Release suite: **PASS** on the complete rerun; one transient timing miss is retained above and in the log.
- Synthetic production graph stress at 100k entities / 1m links: **PASS** for quotient paint, hierarchy construction/focus, and sampled topology analysis.
- Clinton corpus previously passed installed-release checks for 2,813 entities and 6,173 relationships in the dated QA reports. A fresh current-head run is **BLOCKED** because the original PDF, case JSON, and SQLite database are absent from `/home/sysadmin/Research.Databases/TRANSCRIBE/`; `/home/sysadmin/Research.Databases` is empty and no NFS/CIFS research share is mounted. The available `TRANSCRIBE-QA` directory has public reference PDFs and text for recent cases, not the 7,000-email release corpus.
- Native visual review and GPU/compositor timing: **UNVERIFIED**.

This is evidence for a targeted dense-view correction, not completion of the broader large-scale UI/UX QA goal or release readiness.
