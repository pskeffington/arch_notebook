# First release walkthrough — Arch Notebook 0.1.0

This runbook defines the review and validation path for the first public release. It is preparation guidance; it does not authorize creating a tag, publishing a release, or deploying an artifact.

## Current checkpoint

As of 2026-11-29, the candidate branch is `codex/ui-00-chart-nested-conditions`, based on source commit `4774d2f31367c3e432fc19fb4c4f97e47443bbc9`, with the dense all-label and group-focus performance repairs in the current worktree. `Cargo.toml` and `Cargo.lock` identify version `0.1.0`. The candidate worktree passes the 122-test Rust suite (3 ignored), the 10k/100k dense all-label and whole-chart group-focus stress cases, the 2,813-entity/6,173-record Clinton all-label probe, and both retained Clinton topology regressions. The latest measurements are in [all-label and focus stress evidence](evidence/vector-ui/LARGE-IMPORT-SHOW-ALL-LABEL-CAP-01-20261129.md). Earlier large-import evidence records optimized 10k chart timings and a release binary digest for the previous source revision; rebuild the optimized binary and re-run candidate checks before using them for release admission. GPU/compositor/input latency is excluded from headless timings. See [large-scale QA evidence](evidence/vector-ui/LARGE-IMPORT-TOPOLOGY-QA-01-20261129.md). Re-run candidate checks whenever source changes; these results are not evidence for a later commit.

**Release disposition: BLOCKED.** This candidate is not on `main`; exact-candidate hosted CI, independent release reviews, trusted signed dossier approval, native interaction review, and IBM schema/application validation are not recorded. The last recorded GitHub remote tag/release lookup failed due DNS, so existence of `v0.1.0` has not been established. Recheck every status against the exact release candidate before proceeding; local tests and benchmarks are not release admission.

## Agent handoffs

Follow the portable [`release-orchestration` skill](https://github.com/pskeffington/agent_skills/blob/codex/release-orchestration-skill/.agents/skills/release-orchestration/SKILL.md) together with the [`release-readiness` skill](https://github.com/pskeffington/agent_skills/blob/main/.agents/skills/release-readiness/SKILL.md), when these are available from the operator's configured skill checkout. Use the skill's assignment and return templates for every agent handoff. Distinct reviewer identities must be actual launched agents or separate attributable invocations; staged self-review is not independent evidence. If the trusted executor, required skill, or evaluator is unavailable, continue safe preparation and report the dependent gate as `BLOCKED` with an unblock owner/action; do not claim delegated execution.

| Role | Owns | Evidence handed forward |
| --- | --- | --- |
| Orchestrator / researcher | Repository rules, branch/tag/release inventory, version and candidate identity | Intake record with exact source SHA, owner, target, worktree and access status |
| Planner / architect | Bounded release scope, platform matrix, acceptance and rollback plan | Release task contract and risk/dependency map |
| Implementer / documenter | Scoped changes and reviewed release notes/operator docs | Candidate diff, changed paths, notes, migration or data-impact statement |
| Integrator | Locked builds, package metadata and merge compatibility | Build/package commands, exit codes, artifact names and SHA-256 values |
| Verifier | Independent test reproduction on the exact candidate | Separate invocation identity, commands/results, fixture coverage and limitations |
| Code reviewer / security reviewer | Independent correctness and security/supply-chain review | Separate review identities, findings and dispositions |
| Release coordinator | Assemble candidate evidence and prepare the dossier | Immutable candidate/artifact index and release plan |
| Release controller | Evaluate G0–G6 and return `PASS`, `FAIL`, or `BLOCKED` | Release decision, unresolved risk and next action |
| Human release owner / allowlisted approver | Sign the complete dossier and separately authorize publication | Detached approval bound to dossier, target, exact commit and artifact digest |

Actual independence requires distinct runtime identities and observed work. If the runtime cannot provide them, do not relabel a self-review as independent; record the review gate `BLOCKED` and arrange a separate reviewer.

For each assignment, include the task and accountable owner, target/version, source and candidate SHA, owned paths, acceptance criteria/dependencies, allowed effects, risks/rollback, stop conditions, and evidence destination. Each return must identify the actual agent/invocation, inspected SHA, changed paths, exact commands and exit codes, evidence and digests, per-item disposition, unresolved risks, and next owner/action. Keep write scopes separate. Start verifier, code review, and security review only against an immutable candidate; route findings to the owning implementer and rerun affected checks after each repair. Limit repairs to three attempts per distinct blocker. The orchestrator records missing runtime capability as `BLOCKED` and continues only independent safe preparation.

## Validation gates

| Gate | First-release acceptance |
| --- | --- |
| G0 intake | Owner, target, supported platforms, exact `main` SHA, clean worktree, remote version tags/releases and scope recorded. |
| G1 plan/design | Version, release notes, supported behavior, known limits, acceptance commands, rollback reference and dependency plan agreed. |
| G2 implementation | Only reviewed changes are included; manifest/lock/package/bundle version values agree; no unresolved product defects. |
| G3 integration | PR checks and `main` workflow pass for the exact merge SHA; locked build and every required platform package complete. |
| G4 independent quality | Full tests and regression/scale/import harnesses pass on the exact candidate; independent code review has no blocking findings. |
| G5 security/docs | Security review, dependency/license and package checks pass; install/upgrade, privacy/data behavior, known limitations and recovery docs are complete. |
| G6 release readiness | The all-platform artifact manifest and each asset hash match the immutable dossier evidence; required staging/rollback evidence exists; dossier evaluator passes with detached signature verified against the operator-managed approver trust store. |

Use `PASS`, `FAIL`, `BLOCKED`, or justified `NOT_APPLICABLE` with evidence reference and reason. An unavailable remote, platform, reviewer, display, IBM app/schema, or trusted signature check is not a pass. Any source, artifact, version, or dossier edit invalidates affected downstream evidence and requires rerun/re-signing.

## Walkthrough

### 1. Confirm the release target and version

On a network-enabled operator workstation, fetch the repository and verify the target before considering a tag:

```sh
git fetch --prune origin
git status --short --branch
git rev-parse origin/main
git tag --list 'v*'
git ls-remote --tags origin 'refs/tags/v*'
gh release list --repo pskeffington/arch_notebook
```

Treat failed commands, authentication errors and DNS/network failures as `BLOCKED`. Confirm the intended version is unused locally and remotely and no release already claims it. Do not infer first-release status from an empty local tag list.

For the first release, `Cargo.toml` already specifies `0.1.0`. If remote inspection confirms that `v0.1.0` is unused and the owner selects it, retain `0.1.0` in the manifest and use the matching `v0.1.0` tag. `Cargo.lock` must record the same package version; the macOS bundle reads its version from `Cargo.toml`, and the Arch VCS package derives `pkgver()` from the checked-out commit. If the tag/version is already claimed, stop and select a new version under the project's semver policy; do not move, replace, or reuse a tag.

### 2. Select and integrate one candidate

Create a feature branch from the intended `main` baseline. Keep the product diff bounded and update release notes, README status, and operator documentation. Open a PR and review its exact diff. After merge, fetch and record the exact `main` commit SHA; do not tag a feature branch or a stale local `main`.

Record known limits in the release notes. In particular, do not claim IBM i2 Analyst's Notebook field/schema/application compatibility or native interaction acceptance without corresponding evidence. Decide whether those open items block the stated release scope or can be explicitly excluded; document the rationale and get owner approval in the dossier. CI macOS bundles are unsigned unless a separately authorized signing/notarization path is completed.

### 3. Run local validation on the merged candidate

From a clean checkout of the exact `main` SHA, run:

```sh
cargo fmt --all -- --check
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --locked --offline
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline
for script in scripts/install-linux-user.sh scripts/install-linux-automation.sh scripts/install-macos-automation.sh scripts/run-macos-automation.sh scripts/package-macos.sh; do bash -n "$script"; done
(cd packaging/arch && makepkg --printsrcinfo)
git diff --check
```

Run the product acceptance checks that the workflow uses, retaining each report and digest:

```sh
python3 scripts/test-linux-user-install-acceptance.py --binary /tmp/arch-notebook-target/debug/arch-notebook --report /tmp/arch-notebook-install-acceptance.json
python3 scripts/test-qwen-gpu-demo-launcher.py
python3 scripts/test-sql-automation-acceptance.py --binary /tmp/arch-notebook-target/debug/arch-notebook --source-sql archive/research.databases/sample_connections.sql
python3 scripts/test-sql-scale-acceptance.py --binary /tmp/arch-notebook-target/debug/arch-notebook
python3 scripts/test-scheduled-sql-batch-resume.py --binary /tmp/arch-notebook-target/debug/arch-notebook
python3 scripts/test-linux-sql-scheduler-acceptance.py --binary /tmp/arch-notebook-target/debug/arch-notebook --installer scripts/install-linux-automation.sh --source-sql archive/research.databases/sample_connections.sql --sql-acceptance scripts/test-sql-automation-acceptance.py
python3 scripts/test-macos-sql-scheduler-acceptance.py --binary /tmp/arch-notebook-target/debug/arch-notebook --installer scripts/install-macos-automation.sh --runner scripts/run-macos-automation.sh --source-sql archive/research.databases/sample_connections.sql --sql-acceptance scripts/test-sql-automation-acceptance.py
python3 scripts/test-anx-roundtrip-acceptance.py --binary /tmp/arch-notebook-target/debug/arch-notebook --fixture fixtures/chart/correctness.case.json
```

The workflow's Linux test job also validates the GPU-only launcher, SQL capture/recovery and scale, scheduler harnesses, ANX round-trip, fixture determinism, and workload caps. Local checks supplement; they do not replace hosted results.

### 4. Verify pull request and `main` CI

Require all workflow jobs for the PR candidate, then the `main` push run for the exact merged commit. `.github/workflows/build.yml` currently defines six jobs: Linux tests/fixture determinism, Linux x86_64, Linux ARM64, macOS Apple Silicon, macOS Intel, and Arch Linux package. Record the workflow URL/run ID, event, commit SHA, every job disposition, and artifact inventory. A prior commit's green run or an offline local build cannot satisfy this gate.

### 5. Complete reviews and build the signed dossier

Have a distinct code reviewer and security reviewer inspect the exact merged source. Have a verifier independently reproduce the required checks. The release coordinator assembles evidence with command/exit code, invocation ID, source commit, artifact SHA-256, output digest, evidence reference and result. Confirm rollback/recovery instructions and known data or upgrade effects.

Prepare the version 3.0.0 G0–G6 release dossier using the configured agent toolset schema and evaluator. Verify that external CI/review/staging references are genuine in their source systems. Have the allowlisted human approver sign the canonical complete dossier using the approved offline procedure; keep the private key outside Git. Run the read-only release evaluator against the exact candidate artifact and trust store. A missing trust store, invalid signature, stale digest, missing gate, unavailable evidence, or failed evaluation blocks release. Edits to the dossier require a new signature and evaluation.

### 6. Tag the approved `main` commit and verify tag CI

Only after G0–G6 admission and explicit owner authorization for tag creation, verify:

```sh
git status --porcelain
git rev-parse HEAD
git rev-parse origin/main
git tag --list v0.1.0
git ls-remote --tags origin refs/tags/v0.1.0
```

Confirm HEAD equals the approved `origin/main` SHA and the tag is unused. Then create and push the annotated tag:

```sh
git tag -a v0.1.0 -m "Arch Notebook v0.1.0"
git push origin v0.1.0
```

Tagging is an external repository change. The tag workflow must pass its Linux tests, four desktop targets and Arch package job for that tag. Record tag object SHA, peeled commit SHA, run ID and all job results. Stop on any failure or unavailable job.

### 7. Review draft notes, then publish with explicit approval

After the tag workflow passes, prepare a draft with `--verify-tag` so the CLI cannot create a tag implicitly:

```sh
gh release create v0.1.0 --draft --verify-tag --title "Arch Notebook v0.1.0" --notes-file RELEASE_NOTES_0.1.0.md
gh release view v0.1.0 --repo pskeffington/arch_notebook --json tagName,targetCommitish,isDraft,name,body,assets,url
```

Review the notes, tag target, visibility, platform claims and limitations. Edit `RELEASE_NOTES_0.1.0.md` to remove its draft notice only after claims are confirmed against the candidate, then update the draft body and check it again. The current workflow attaches assets only on `release: published`; a draft has no CI-attached packages. Publishing makes the release public before that workflow finishes attaching artifacts. The release owner must explicitly accept this timing or stop and request an approved workflow change that makes assets available before publication.

Only with separate explicit human authorization naming repository, tag, visibility and approved artifact identity, publish the draft:

```sh
gh release edit v0.1.0 --draft=false --verify-tag
```

This is a public external action. The command starts the workflow that rebuilds the tag and attaches assets; do not announce downloads until the workflow completes and the assets below pass verification.

### 8. Verify release assets and close the record

Expected attached assets are:

- `arch-notebook-linux-x86_64.tar.gz`
- `arch-notebook-linux-aarch64.tar.gz`
- `Arch-Notebook-macos-arm64-unsigned.zip`
- `Arch-Notebook-macos-x86_64-unsigned.zip`
- the generated `arch-notebook-git` Arch Linux package
- `SHA256SUMS`

Inspect the published release and download its contents to a new, empty local directory. Verify every listed checksum before extracting or installing:

```sh
gh release view v0.1.0 --repo pskeffington/arch_notebook --json tagName,targetCommitish,isDraft,publishedAt,assets,url
release_dir="$(mktemp -d /tmp/arch-notebook-v0.1.0-release-check.XXXXXX)"
gh release download v0.1.0 --repo pskeffington/arch_notebook --dir "$release_dir"
(cd "$release_dir" && sha256sum --check SHA256SUMS)
```

Compare the downloaded artifact names and digests against the approved dossier and tag-run artifacts; retain the full per-asset digest list alongside the `SHA256SUMS` digest. Smoke-install only in the approved test environment and confirm `arch-notebook --version --json` reports `0.1.0` (use the bundle executable path on macOS). Record release URL, workflow run, asset hashes, installer/version output, any failed checks, and rollback/support instructions. The release is not verified if an asset is missing, the checksum fails, the tag points at another commit, or the publish workflow is incomplete.

## Current next action

Restore GitHub connectivity, verify whether `v0.1.0` is unused, then reconcile the current feature branch with `main` and run exact-commit PR CI. Do not create or publish a tag while the present release disposition remains `BLOCKED`.
