# Large-case automation action responsiveness

- **Task / owner:** Large-scale graph and analyst-workflow Q/A / Codex implementation session
- **Baseline:** `32336594f8533a17301b9dfa1a67c79bbefc43bc` on `codex/ui-00-chart-nested-conditions`
- **Changed scope:** UI-side unsaved-state guards for schedule installation, automation preflight/run, query-plan inspection, and File/New actions; production hierarchy and near-threshold case-action regressions.
- **Fixture:** generated synthetic case with 100,000 entities and 1,000,000 relationships.

## Finding and fix

The production hierarchy stress measured exact case fingerprinting at 1.766 s. Four analyst action handlers called that serializer synchronously even though their UI buttons already gate on `has_unsaved_changes_hint()`. Those handlers now use the same cached dirty hint as the visible controls. The exact fingerprint method remains available for explicit exact checks and regression measurement.

The File/New path still needs exact fingerprinting to catch unmarked edits on small cases. Its scale-confirmation threshold was therefore lowered from 10,000 entities / 100,000 links to 5,000 entities / 50,000 links. Cases past either limit get an explicit replacement confirmation, which warns that unsaved changes will be lost. Below both limits, the exact dirty-state check remains in place.

The scale regression exercises all four clean-case guards when no saved case file exists, and then marks the in-memory case dirty and verifies each action refuses to proceed. It also verifies no automation worker starts. The measured clean guard sequence took 0.048 ms.

## Verification

| Check | Result |
|---|---|
| `cargo fmt --all` | **PASS**, exit 0 |
| `git diff --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline case_fingerprint_matches_compact_json_without_buffering_the_document -- --nocapture --test-threads=1` | **PASS**, exit 0; 1 passed, 0 failed |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1` | **PASS**, exit 0; 1 passed, 0 failed |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::near_threshold_case_action_confirms_without_serializing_dirty_snapshot -- --ignored --exact --nocapture --test-threads=1` | **PASS**, exit 0; 1 passed. 9,999 entities / 99,999 links; prompt displayed and cancel preserved the unmarked user edit; action returned in <0.001 ms. |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline -- --test-threads=1` | **PASS**, exit 0; 278 passed, 0 failed, 22 ignored, 32.43 s |

Release run details: 50,000 base communities → 8 parent communities; 4,938 focused communities / 9,876 entities; 11.503 ms cold and 2.853 ms warm quotient frames. Exact dirty fingerprint: 1,766.050 ms. Cached dirty hint: 0.232 μs. Four UI action guards together: 0.048 ms. Peak RSS: 1,237,592 KiB (~1.18 GiB). The cold/warm frames stayed under the 16.7 ms test gate.

This is optimized headless CPU evidence. It does not establish native GPU/compositor timing, Clinton-corpus behavior, or Qwen inference. The four automation guards intentionally follow the cached hint already used to enable these actions in the UI; any missed dirty-hint marking would also make the UI incorrectly enable the same actions and should be addressed at the mutation site. File/New still uses exact fingerprinting below its new 5,000-entity / 50,000-link confirmation threshold. The near-threshold regression confirms an explicit warning and cancel-preserves-data behavior at 9,999/99,999.
