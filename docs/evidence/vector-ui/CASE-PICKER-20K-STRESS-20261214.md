# Case picker 20k-entry responsiveness stress

- **Task / owner:** Large-scale graph Q/A and UI/UX acceptance / Codex orchestrator
- **Branch / source:** `codex/ui-00-chart-nested-conditions`, product code `e7c98311e934f6730e0a7ade579d2d530806800e`; current branch commits since then contain evidence updates only.
- **Fixture:** temporary directory containing 20,500 synthetic `.json` files created in reverse filename order; cleanup guard removes the directory.
- **Scope:** optimized headless File → Open picker responsiveness, bounded sorting, truncation disclosure, and virtualized access to the last retained result.

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::case_picker_scans_beyond_entry_cap_without_blocking_ui -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 test passed in 0.30 s.

| Measure | Result |
|---|---:|
| Open-picker dispatch | 0.078 ms |
| Background directory scan | 47.121 ms |
| UI frames during scan | 29 |
| Maximum measured UI frame | 4.952 ms (<16.7 ms gate) |
| Retained and sorted results | 2,000; truncation flag visible |
| Virtualized scroll selection | Reached and selected `case-01999.json` |

This validates directory discovery and result navigation, not parsing those 20,000 case files. The files are empty synthetic entries. Clinton corpus and native display checks remain separate.
