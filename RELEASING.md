# Release process

The build workflow creates Linux x86_64 and ARM64 archives, an Arch Linux x86_64 package, and macOS Apple Silicon and Intel packages. It does not create a public release from a branch push.

For the first public release, use the step-by-step [0.1.0 first-release walkthrough](docs/first-release-walkthrough.md). It records current blockers, agent handoffs, exact candidate validation, signed dossier requirements, and the published-event asset timing in the repository's workflow.

## Current branch topology QA — 2026-12-13

The topology hierarchy and screen-cell contractions use deterministic directed, record-weighted modularity with separate in/out strengths. Directed links remain one-way, undirected links are reciprocal arcs, repeated records strengthen a tie, and quotient self-loops retain internal volume. Screen contractions require same-cell adjacency and positive gain; quotient bridges and low-strength ties remain protected, along with proxies, articulation points, and maximum-core anchors. For large charts, community details start collapsed, the independently scaled quotient navigator is built and cached after the main graph, and entity-only navigator marks are capped at 600 while selected entities remain prioritized. The full offline suite passes (268/0/21 ignored). A release stress with 100k entities, 1m links, and 10k injected communities paints 57 quotient nodes and 240 edges across four consecutive latest-source runs at 14.448–15.264 ms maximum preparation / 6.544–8.329 ms warmed. Earlier revisions exceeded the 16.7 ms cold gate; native display-load margin remains unverified. A production 100k/1m hierarchy and drilldown run produced 50,000 base groups → 8 parents, with a 12.888/3.039 ms cold/warm graph frame and all entities represented. The separate proximity worker completed with 88,959 groups / 866,169 interactions. Before reducing the navigator sample from 1,200 to 600 marks, two optimized complete-frame samples missed at 18.711/17.807 ms. Three post-cap runs passed at 6.049–8.419 ms, with measured navigator phases of 0.272–1.011 ms; native/competing-load stability remains open. Quotient edge width, proxy betweenness, articulation, bridge, and k-core measures still use distinct-pair / undirected structure. The method remains an exploratory local heuristic, not a ground-truth group detector or cut-preserving sparsifier. The named Clinton corpus and native GPU rendering remain unverified. This is branch QA, not release readiness. See [directed modularity and compression QA](docs/evidence/vector-ui/DIRECTED-MODULARITY-COMPRESSION-01-20261213.md), [prior screen-compression evidence](docs/evidence/vector-ui/MODULARITY-SCREEN-COMPRESSION-01-20261213.md), [large-case fingerprint and UI responsiveness QA](docs/evidence/vector-ui/CASE-FINGERPRINT-MEMORY-01-20261213.md), [relative-strength cut QA](docs/evidence/vector-ui/LOW-RELATIVE-STRENGTH-CUTS-01-20261213.md), [compressed node degree QA](docs/evidence/vector-ui/COMPRESSED-NODE-DEGREE-01-20261213.md), [compressed edge aggregation QA](docs/evidence/vector-ui/COMPRESSED-EDGE-AGGREGATION-01-20261213.md), and [quotient k-core display QA](docs/evidence/vector-ui/QUOTIENT-KCORE-UI-01-20261213.md).

## Direction-aware core anchors — 2026-12-14

Hierarchy quotient nodes now carry distinct-arc directed in-core and out-core scores in addition to the existing undirected k-core. The screen view keeps the top in-core and out-core representatives in crowded cells and reports score ranges on aggregate-node hover; focused views recompute those scores on the induced quotient. The full offline suite passes (280/0/22 ignored), and three optimized 100k-entity/1m-link quotient-render runs pass with 8.030–9.811 ms maximum preparation frames and 1.713–3.302 ms warmed frames. The production 100k/1m worker builds 50,000 base groups → 8 parents; focused parent render is 7.118/2.309 ms cold/warm. A native XWayland window was created, but the notebook remained behind another app; direct visual capture/input did not work and `/dev/dri` is absent from the sandbox. These generated-data results do not establish native GPU performance, Clinton mailbox topology, analyst visual acceptance, or cut-preserving sparsification. See [directed-core compression evidence](docs/evidence/vector-ui/DIRECTED-CORE-COMPRESSION-01-20261214.md).

## Directional proxy inventory — 2026-12-15

Cross-community proxy ranking now combines undirected normalized betweenness with distinct incoming/outgoing community reach, participation, neighboring communities/entities, and repeated-record count. The analyst panel and exported evidence report expose OUT and IN community/entity counts. This distinguishes broadcast, collection, and bidirectional broker shapes while retaining undirected betweenness and participation as complementary measures. Focused synthetic directed tests verify arrow reversal flips a proxy's OUT/IN role, and the exported report records the meaning of each column. Large-scale production worker timing and memory checks are recorded in [directional proxy inventory evidence](docs/evidence/vector-ui/DIRECTIONAL-PROXY-INVENTORY-01-20261215.md). This remains an exploratory topology summary, not causal influence or ground-truth proxy classification.

## Directed brokerage centrality — 2026-12-15

The proxy score now includes normalized directed Brandes betweenness on distinct directed arcs, with the existing undirected betweenness retained as a second score and tie-break. The panel labels them B→ and B↔ and explains their path semantics; the packet report includes both. A one-way chain broker outranks an outward hub by directed betweenness even though their undirected scores match. The full suite passes (282/0/22 ignored). The production 100k/1m hierarchy worker and focus pass in 14.663 s with a 9.524 ms cold / 3.371 ms warm quotient frame and peak RSS of about 1.30 GiB. A separate 100-hub / 900k-duplicate-record stress passes in 1.484 s with 8.389/2.619 ms cold/warm frames. See [directed brokerage centrality evidence](docs/evidence/vector-ui/DIRECTED-BROKERAGE-CENTRALITY-01-20261215.md). This is sampled deterministic Brandes above 64 entities, remains structural rather than causal, and does not establish Clinton-corpus or native GPU behavior.

## Centrality in compressed-node details — 2026-12-15

Compressed screen nodes now keep the directed/undirected betweenness values of their highlighted top-ranked proxy anchor and include them in hover details. The synthetic Clinton-scale production quotient check renders 33 nodes from 1,253 quotient vertices while retaining 2,813 entities, 2,092 proxy counts, four bridges, and the anchor scores. See [compressed proxy centrality evidence](docs/evidence/vector-ui/COMPRESSED-PROXY-CENTRALITY-01-20261215.md). This does not replace native visual/GPU or corpus acceptance.

## High-zoom entity overview refresh — 2026-12-15

The dense chart worker now builds its overview from the paint-visible index set already calculated for the current transform, avoiding a second full-case scan. A 100k/1m full-scan parity check passes; three optimized 3× zoom probes report 15.469–18.700 ms until the latest geometry cache is ready and maximum zoom frames of 2.838–3.369 ms. One baseline run took 34.990 ms, so the reduction is promising but not a repeated controlled A/B. See [high-zoom overview refresh evidence](docs/evidence/vector-ui/VISIBLE-ENTITY-OVERVIEW-CANDIDATES-01-20261215.md). This is synthetic headless CPU data; native compositor/GPU validation remains open.

## Release readiness — 2026-11-25

- Current Cargo version: 0.1.0.
- Implementation baseline [2dadb09](https://github.com/pskeffington/arch_notebook/commit/2dadb09570e2a871489b2146f9ad1e1410b70929) passed [CI run 45269810987](https://github.com/pskeffington/arch_notebook/actions/runs/45269810987) on all five platform jobs. Release attachment was skipped as expected on a branch build.
- The later feature-branch candidate `986f3e8` passed [CI run 45723413554](https://github.com/pskeffington/arch_notebook/actions/runs/45723413554), including SQL/ANX acceptance, isolated Linux and macOS scheduler installer checks, Linux x86_64/ARM64, Arch packaging, and macOS Intel/Apple Silicon. The LaunchAgent check stubs host commands and is not native macOS scheduler evidence.
- No published GitHub Release was listed at review time. Native installation, interactive acceptance, scheduler execution and external IBM i2 import still require recorded evidence; macOS notarization is not established.
- Keep the release unpublished until owner approval. Verify the actual release candidate's CI and checksums rather than relying on the historical baseline.

## Local user install evidence — 2026-11-28

The optimized Rust candidate from product source `1ca4203` is installed for the current Linux user; its binary and synchronized Desktop/menu/icon/MIME assets pass local install checks. The saved SQL search package CLI acceptance and current-source Clinton preflight/replay pass; the latter processed 6,173 rows with zero skipped rows or deltas. This is an installation acceptance result, not authorization to publish a GitHub Release. Native interactive review, live scheduler dispatch, exact-head CI for this candidate, human email-content review, and IBM application/schema validation remain open. See [SQL-SEARCH-PACKAGE-01](docs/evidence/sql-automation/SQL-SEARCH-PACKAGE-01-current-source-20261128.md).

The SQL Review package UI follow-up is installed from the optimized Rust candidate; the desktop saved-search panel import/export regression, package CLI checks, isolated install checks, and Clinton corpus replay pass. The installed binary SHA-256 is `0e3f23dcc30da9012c2d8a7cb7d2e5cc46e7539a9f7f60c05fefe0c7eebb54c0`. Native pointer/keyboard review and IBM application/schema validation remain open. See [SQL-SEARCH-PACKAGE-02](docs/evidence/sql-automation/SQL-SEARCH-PACKAGE-02-desktop-ui-20261128.md).

The seeded-search automation-draft follow-up is installed from optimized source; the current binary SHA-256 is `cda40195dd721a2a1013ece65ad10b674519c19acbb19892f47068fbee01fda4`. It removes a chart-bound parameter value only after the analyst explicitly chooses the draft-preparation action; SQL review/validation and disabled job creation remain explicit. Native interaction, live systemd dispatch, and IBM application/schema validation remain open. See [SQL-SEARCH-AUTOMATION-DRAFT-01](docs/evidence/sql-automation/SQL-SEARCH-AUTOMATION-DRAFT-01-20261128.md).

The current installed product binary (`819dd79e…`, product source `5cbb1a9`) passes the Clinton SQL replay, the fictional SQL automation mess-case, and retained Clinton-scale topology render checks. A new deterministic 2,813-entity/6,173-record synthetic topology regression runs in the normal Rust test suite and verifies bounded 48-group condensation with proxy multiplicity and full omitted-contact indexing. These are branch acceptance results; they do not replace native user interaction, live scheduler dispatch, Qwen GPU execution, IBM schema/application validation, or release-owner approval. See [SQL-AUTO-11](docs/evidence/sql-automation/SQL-AUTO-11-current-installed-20261128.md) and [PROXIMITY-MAP-CLINTON-SCALE-02](docs/evidence/vector-ui/PROXIMITY-MAP-CLINTON-SCALE-02-20261128.md).

A separate current-candidate scale run also passes two fictional joined-header snapshots of 7,121 rows each, preserving 7,121 composite record IDs across 4,121 repeated endpoint pairs, nullable attributes, a confidence-decline comparison, and read-only source access during each capture. This acceptance is recorded in [SQL-SCALE-02](docs/evidence/sql-automation/SQL-SCALE-02-current-installed-20261128.md); it does not establish IBM interoperability or live scheduler delivery.

The current source adds a fictional 2,813-entity starburst topology regression and shows representative entity names in map hovers and contact drilldown; its full suite, locked offline builds, and retained Clinton topology render checks pass. These headless checks do not complete native analyst review or establish IBM visual parity. See [starburst scale evidence](docs/evidence/vector-ui/PROXIMITY-MAP-CLINTON-STAR-01-20261128.md) and [named contact drilldown evidence](docs/evidence/vector-ui/PROXIMITY-MAP-ENTITY-LABELS-01-20261128.md).

The optimized candidate from source `b25f5ae` is now installed for the current Linux user, with binary, launcher, desktop shortcut, SVG/PNG icons, MIME definition, and automation helper synchronized. Isolated install acceptance passes. Native visual inspection remains open because X11 `:0` is inaccessible and the Wayland launch exits in Winit with `Connection(NoCompositor)`; this is not a release or IBM compatibility approval. See [LOCAL-INSTALL-18](docs/evidence/deployment/LOCAL-INSTALL-18-current-topology-labels-20261128.md).

## 0.1.0 launch-readiness checkpoint — 2026-11-29

The synchronized feature-branch candidate `e27133d0df34e426ebbc91d12052c3a8b5ab9386` is still version `0.1.0`; this checkpoint does not create a release tag or publish artifacts. Local formatting, locked offline check/debug/release builds, installer/package script syntax, and `git diff --check` pass. The optimized Linux binary SHA-256 is `8d5734c80ae8138c8f948952a48dca52efc70a128fdb0ad5650210d205addd1a`. The worktree has no tracked or untracked changes; the only ignored repository artifact is the 171 MB `target/` cache, retained for local builds. Existing PNGs are tracked visual acceptance evidence.

Launch readiness is **BLOCKED** pending exact-candidate cross-platform CI/package results, integration onto `main`, review of native interaction and open IBM interoperability gaps, and explicit release-owner approval. GitHub API and remote tag/head checks were unavailable during this checkpoint because `github.com` / `api.github.com` DNS could not resolve. No version bump, tag, archive-share move, deployment, or public release was performed. Resume with remote synchronization, verify exact-head CI across Linux x86_64/ARM64, Arch Linux, and macOS Intel/Apple Silicon, then complete the `Publish a version` steps above only after owner authorization.

## Publish a version

1. Verify the selected source commit, manifest/lockfile/package versions, local and remote tags, and existing release list. For the first release, `Cargo.toml` already specifies `0.1.0`; after confirming that version is unused and approved, retain it and use tag `v0.1.0`. Do not infer an unused version from local Git state alone.
2. Update release notes and operator docs, then run the validations in the [first-release walkthrough](docs/first-release-walkthrough.md) on the exact candidate.
3. Integrate through the repository's PR path. Require PR checks and the `main` workflow for the exact merged commit. Record independent verifier, code-review, security-review, and documentation evidence.
4. Prepare and evaluate the G0–G6 dossier against the exact artifact digest. Require the detached approval signature to verify against the operator-managed allowlist. Missing trust-store, signature, provenance or rollback evidence means BLOCKED.
5. After admission and explicit owner authorization, create and push the annotated first-release tag:

   ```sh
   git tag -a v0.1.0 -m "Arch Notebook v0.1.0"
   git push origin v0.1.0
   ```

6. Require the tag workflow to pass every Linux test/package, Linux x86_64/ARM64, macOS Intel/Apple Silicon, and Arch package job. Then create a draft with `--verify-tag` and review notes, visibility, target commit and known limits.
7. The current workflow attaches assets only after the release is published. Publishing makes the release public before the attachment workflow completes. Get explicit owner authorization for that publication and its timing; if unacceptable, stop and obtain an approved workflow change before release.
8. After publication, verify the attachment workflow, all expected assets and `SHA256SUMS`; download and validate checksums, then record release URL, run IDs, artifact hashes, smoke-install output and support/rollback actions. Do not direct users to downloads until that validation passes.

Later releases must follow the repository's semantic-versioning policy and update every version source consistently. Never replace or reuse a version tag.

The macOS bundles produced by CI are explicitly labeled `unsigned`. For direct distribution, sign and notarize a bundle on a Mac with the required Apple credentials, as described in [Build and deploy](docs/build-and-deploy.md), then attach the additional archive and its checksum to the release:

```sh
gh release upload v0.1.0 \
  "dist/Arch-Notebook-macos-$(uname -m)-notarized.zip" \
  --clobber
(
  cd dist
  shasum -a 256 "Arch-Notebook-macos-$(uname -m)-notarized.zip" \
    > SHA256SUMS-macos-notarized
)
gh release upload v0.1.0 dist/SHA256SUMS-macos-notarized --clobber
```

Keep the unsigned artifact available when adding the signed archive so users can distinguish the two builds. Do not commit certificates, API keys, or notarization credentials.
