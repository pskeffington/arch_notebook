# Release process

The build workflow creates Linux x86_64 and ARM64 archives, an Arch Linux x86_64 package, and macOS Apple Silicon and Intel packages. It does not create a public release from a branch push.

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

1. Set the new semantic version in `Cargo.toml` and update user-facing release notes.
2. Run the formatting, locked offline check/build, release build, Arch metadata, and macOS packaging-script syntax checks from `AGENTS.md`.
3. Commit and push the version change to `main`. Confirm the branch workflow passes and local `main` matches `origin/main`.
4. Create and push an annotated version tag, for example:

   ```sh
   git tag -a v0.1.1 -m "Arch Notebook v0.1.1"
   git push origin v0.1.1
   ```

5. Wait for the tag build to pass. Create a draft GitHub Release for that tag and review the generated notes. Publishing the draft triggers a fresh build that attaches both Linux archives, the Arch package, macOS zips, and `SHA256SUMS` to the release.
6. Check the release page and verify its asset names, checksums, and workflow run before sharing it.

The macOS bundles produced by CI are explicitly labeled `unsigned`. For direct distribution, sign and notarize a bundle on a Mac with the required Apple credentials, as described in [Build and deploy](docs/build-and-deploy.md), then attach the additional archive and its checksum to the release:

```sh
gh release upload v0.1.1 \
  "dist/Arch-Notebook-macos-$(uname -m)-notarized.zip" \
  --clobber
(
  cd dist
  shasum -a 256 "Arch-Notebook-macos-$(uname -m)-notarized.zip" \
    > SHA256SUMS-macos-notarized
)
gh release upload v0.1.1 dist/SHA256SUMS-macos-notarized --clobber
```

Keep the unsigned artifact available when adding the signed archive so users can distinguish the two builds. Do not commit certificates, API keys, or notarization credentials.
