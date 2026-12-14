# File → Open 50k / 500k stress

- **Task / owner:** Large-scale graph Q/A and UI/UX acceptance / Codex verification session
- **Source:** `a975c6259a751be757e6e037af9d2d3b9be8182b` on `codex/ui-00-chart-nested-conditions`
- **Input:** generated synthetic case; temporary file and directory removed by the passing test
- **Scope:** File menu → case picker → asynchronous case load → first rendered app frame

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::open_case_loads_and_renders_50k_entity_500k_relationship_case -- --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 passed, 0 failed.

| Measure | Result |
|---|---:|
| Entities / relationships | 50,000 / 500,000 |
| Serialized case size | 226,850,841 bytes |
| SHA-256 | `611c4ef20df8ef177db745eae4735932e48c3c1a443284ffeaa0546edc15ad82` |
| File → Open elapsed time | 1,577 ms |
| Loading overlay frame | 0 ms at integer-ms reporting precision |
| First loaded app frame | 2 ms at integer-ms reporting precision |
| Case state after load | `CASE LOADED`; all entity/link counts and active chart title matched |

This covers the desktop load and first render only. It does not measure native GPU/compositor timing or graph-analysis interaction. The separate optimized 100k/1m evidence covers production hierarchy construction, quotient rendering, and parent focus. These fixtures are synthetic and do not establish Clinton-corpus/Qwen/GPU processing.
