# GUI-QA-COMMUNITY-REVIEW-01 · community exploration and packet review bundle

- **Task / owner:** SNG-DELIVERY-002 community exploration QA handoff; orchestration session.
- **Baseline:** `393387521b831a40ee4d04a4d3fa1b0e6626272b` on `codex/ui-00-chart-nested-conditions`.
- **Candidate:** `b489ad0bb5dba341a9ac32158305191d4d0f2c33` (pushed to the same branch).
- **Scope:** deterministic fictional community fixture, GUI review runner, reviewer checklist, fixed-schema Qwen sanitizer, and malformed-input validation. This is a QA-tooling change; it does not change product graph algorithms or rendering.

## Source and checks

The new community-review fixture contains 12 entities and 22 relationship records: 18 internal records and four cross-group records (three directed, one undirected). The checklist asks the reviewer to confirm three exploratory communities, two community-pair rows, three endpoint pairs, exact record drilldown, and a default-redacted analyst packet with matching counts. Community membership and UI interaction remain manual assertions.

| Check | Result |
| --- | --- |
| `python3 -B tools/gui-qa/test_gui_qa.py` | **PASS**, 17 tests; exit 0 |
| `python3 -B tools/gui-qa/qwen_review.py --self-test` | **PASS**; exit 0; explicitly made no network request |
| `bash -n tools/gui-qa/package.sh tools/gui-qa/run.sh tools/gui-qa/ollama-cloud-mode.sh` | **PASS**; exit 0 |
| `git diff --check` | **PASS**; exit 0 |
| Independent read-only review of fixture wiring and follow-up ID/endpoint validation | **PASS**; reviewer did not run tests |
| GitHub PR-triggered workflow lookup and combined status for `b489ad0` | **No runs / no status contexts returned**; CI is not verified |

The runner now verifies each entity ID and each relationship endpoint is a string before set membership, then checks uniqueness and endpoint resolution. Regression tests cover unhashable list values for both fields and require controlled `ValueError` results.

## Open acceptance gates

| Gate | Result | Evidence / next action |
| --- | --- | --- |
| GUI-QA release bundle build | **BLOCKED** | `tools/gui-qa/package.sh` requires the prescribed `/tmp/arch-notebook-target`. At review time `/tmp` had 95 MiB free, while that target already occupied 2.9 GiB; the repo build instruction fixes build artifacts to that path. No data was deleted or redirected. Reclaim approved temporary space, then run the package script and verify the emitted archive and sidecar. |
| Current-source native community review | **NOT TESTED** | No app process was visible in this execution session; `xwininfo` could not open `:0` and `spectacle` aborted before capture. Run the bundled `community-review` fixture in an input-capable desktop session and complete the checklist. |
| Actual Qwen inference | **BLOCKED** | The Ollama CLI exists, but `ollama list` could not reach `127.0.0.1:11434` because the execution sandbox denied the socket. Only the local privacy self-test ran; no model judgment is claimed. |
| Analyst packet export through the review UI | **NOT TESTED** | The checklist specifies packet contents, redaction, and source-case hash checks. This requires the built candidate and a completed native review run. |

The retained [operator-screen capture](artifacts/REVIEW-SCREEN-OPERATOR-01-20261129.png) is render-only evidence from a binary with unknown source provenance and a five-entity sample. It does not satisfy these current-candidate gates.

## Handoff

- **Changed paths:** `fixtures/chart/README.md`, `fixtures/chart/manifest.json`, `fixtures/chart/community-review.case.json`, `scripts/generate-chart-fixtures.py`, `tools/gui-qa/*`, and this evidence report plus the roadmap reference.
- **Validated:** source-level QA wiring, fixture integrity, Qwen privacy policy self-tests, and independent review.
- **Not established:** current-source GUI package artifact, native interaction, analyst packet export in the review run, actual Qwen inference, exact-head CI, GPU or compositor performance, and release readiness.
- **Next owner:** operator with a writable prescribed build target and input-capable desktop session; then verifier to record the archive digest, manual review statuses, packet output digest, and any actual Qwen response provenance.
