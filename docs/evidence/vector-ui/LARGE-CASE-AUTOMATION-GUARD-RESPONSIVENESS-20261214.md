# Large-case automation action responsiveness

- **Task / owner:** Large-scale graph and analyst-workflow Q/A / Codex implementation session
- **Baseline:** `ab1e648acc769cd2abc090098767458e6a5a457e` on `codex/ui-00-chart-nested-conditions`
- **Changed scope:** UI-side unsaved-state guards for schedule installation, automation preflight/run, and query-plan inspection; production 100k/1m hierarchy stress regression.
- **Fixture:** generated synthetic case with 100,000 entities and 1,000,000 relationships.

## Finding and fix

The production hierarchy stress measured exact case fingerprinting at 1.766 s. Four analyst action handlers called that serializer synchronously even though their UI buttons already gate on `has_unsaved_changes_hint()`. Those handlers now use the same cached dirty hint as the visible controls. The exact fingerprint method remains available for explicit exact checks and regression measurement.

The scale regression exercises all four clean-case guards when no saved case file exists, and then marks the in-memory case dirty and verifies each action refuses to proceed. It also verifies no automation worker starts. The measured clean guard sequence took 0.048 ms.

## Verification

| Check | Result |
|---|---|
| `cargo fmt --all` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline case_fingerprint_matches_compact_json_without_buffering_the_document -- --nocapture --test-threads=1` | **PASS**, exit 0; 1 passed, 0 failed |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, exit 0; 1 passed, 0 failed |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` | **PASS**, exit 0; 278 passed, 0 failed, 21 ignored, 31.55 s |

Release run details: 50,000 base communities → 8 parent communities; 4,938 focused communities / 9,876 entities; 11.503 ms cold and 2.853 ms warm quotient frames. Exact dirty fingerprint: 1,766.050 ms. Cached dirty hint: 0.232 μs. Four UI action guards together: 0.048 ms. Peak RSS: 1,237,592 KiB (~1.18 GiB). The cold/warm frames stayed under the 16.7 ms test gate.

This is optimized headless CPU evidence. It does not establish native GPU/compositor timing, Clinton-corpus behavior, or Qwen inference. The change intentionally follows the cached hint already used to enable these actions in the UI; any missed dirty-hint marking would also make the UI incorrectly enable the same actions and should be addressed at the mutation site. The full suite retains the existing quick-case confirmation coverage, including the exact fingerprint's fallback for deliberately unmarked small-case edits. `request_case_action` still performs an exact fingerprint for cases below its 10,000-entity / 100,000-link scale-confirmation threshold; cases near that threshold need a separate responsiveness check.
