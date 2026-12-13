# Streaming saved-case fingerprint reduces large-case memory

**Task / owner:** large-case graph QA and memory repair / Codex orchestrator  
**Branch:** `codex/ui-00-chart-nested-conditions`  
**Baseline commit:** `34b33ad0e15ab5322453b140310a4ad6f1bf981b`
**Source SHA-256 (`src/main.rs`):** `8d54036a2f2b18d0db71af4dd4c98775f47121e690c3ce0ff26305edbdc39480`

## Change

The app retained a complete compact JSON string as its saved-state dirty-check baseline. On 100k-entity / 1m-link input, app setup increased resident memory by about 446,000 KiB before graph analysis began. Case loading also created a second full serialization while retaining the original file text.

Saved-state comparison now streams compact JSON bytes through two independent in-process hash lanes and retains the fixed-size fingerprint. Dirty checks synchronize the two chart viewport scalars and hash the existing case directly, without cloning the full case. The case-loading worker computes the fingerprint without constructing another JSON string. Existing raw on-disk JSON remains available for external-change and save-conflict checks. The fingerprint is only a local dirty-state comparison, not a security or file-integrity digest.

The quotient rendering interaction regression also waits for the child community mark before clicking it. This removes a single-frame timing assumption that failed during parallel full-suite execution.

## Verification

| Command / fixture | Result |
|---|---|
| `case_fingerprint_matches_compact_json_without_buffering_the_document` | **PASS** — streaming fingerprint matches a compact JSON round trip and changes after an edit |
| `dense_chart_paints_community_quotient_edges_instead_of_sampled_routes` | **PASS** — parent and child topology interaction passes with the mark-ready wait |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline` | **PASS**, exit 0; six existing dead-code warnings |
| `cargo fmt --all -- --check && CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo check --locked --offline && CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --locked --offline && CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --release --locked --offline && git diff --check` | **PASS**, exit 0; debug and optimized builds completed; six existing dead-code warnings |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline` | **PASS** — 257 passed, 0 failed, 21 ignored; 18.02 s |
| `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --nocapture` | **PASS** — 100k entities / 1m links; elapsed 9.742 s; cold/warm quotient frames 15.140 / 5.119 ms; peak RSS 1,232,808 KiB |

## Memory comparison

Same synthetic stress fixture and worker test, before and after the saved-baseline change:

| Measurement | Before | After |
|---|---:|---:|
| RSS after app setup / before worker | 1,105,480 / 1,106,184 KiB | 659,492 / 660,328 KiB |
| Maximum RSS during analysis | 1,676,756 KiB | 1,231,224 KiB |
| Peak RSS | 1,678,312 KiB | 1,232,808 KiB |
| RSS after analysis | 1,504,200 KiB | 1,058,796 KiB |
| RSS after focused parent drilldown | 1,515,416 KiB | 1,069,884 KiB |

The latest peak is **445,504 KiB (about 435 MiB) lower**, a 26.5% reduction from the measured baseline. App setup no longer adds a second full serialized case to the resident set, and dirty checks no longer clone the case. The full suite's parallel run initially exposed a child-mark timing assumption; the updated interaction test waits for the rendered mark, and the final full suite passes. These are process RSS measurements in the synthetic Linux test harness, not a native desktop or Clinton-corpus measurement.

## Limits and next action

The saved-state fingerprint is a two-lane `DefaultHasher` comparison and is not cryptographic. `disk_case_json` remains stored for optimistic external-change and save-conflict detection, so loaded cases can still retain one full source JSON copy. Continue investigating that separate copy only if native memory profiling shows it is necessary; do not weaken external-write protection. Native GPU presentation and exact Clinton-corpus rendering remain unverified.

**Changed paths:** `src/main.rs`, `README.md`, `RELEASING.md`, this evidence note.  
**Next action:** commit and push the verified memory and topology-test fixes; continue native/corpus acceptance when those inputs are available.
