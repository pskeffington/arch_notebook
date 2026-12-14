# File → Open to topology graph at million-link scale

- **Task / owner:** Large-scale graph Q/A and UI/UX acceptance / Codex orchestrator
- **Branch / source:** `codex/ui-00-chart-nested-conditions`, source `4a333a01b9d3addc36ef4aebb4b726df72bbb02c`
- **Acceptance path:** File menu → Open case → choose generated case → loading overlay → first dense chart → production community analysis → topology quotient
- **Fixture:** deterministic generated case; 100,000 entities / 1,000,000 relationships; serialized size 455,593,839 bytes; SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`
- **Retention:** the ignored test creates the large JSON file in a uniquely named temporary directory and its cleanup guard removes that directory; no generated case is committed.

## Verification

Command:

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::file_menu_opens_and_renders_100k_entity_1m_link_case -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, exit 0; 1 test passed, 0 failed; 20.04 seconds total.

| Stage | Observed result | Gate |
|---|---:|---:|
| First loading-overlay frame | 1 ms | < 1,000 ms |
| UI updates while the 455.6 MB case parsed | 662 frames; slowest update 1.053 ms | < 16.7 ms per update |
| Case load to `CASE LOADED` | 15.399 s | < 180 s |
| First chart canvas frame | 1.444 ms | measured |
| Wait for dense geometry worker | 29 ms | < 5 s |
| First complete condensed dense overview | 3.368 ms | < 16.7 ms |
| Production community analysis | 11.962 s; 50,000 base communities, 2 hierarchy levels | < 60 s |
| First topology quotient frame | 1.949 ms | < 16.7 ms |

The test confirmed all entities and relationships loaded, the File menu remained present, the dense overview was condensed, and topology mode emitted both `TOPOLOGY GRAPH` and `GRAPH LOD` summaries. Test cleanup left no `arch-notebook-file-open-million-*` directory in `/tmp`.

This is a generated-data headless acceptance run. It validates the File → Open loading and topology flow but does not replace the unavailable native quotient visual review or the missing real Clinton corpus. See the [native display limitation report](NATIVE-DENSE-CASE-OPEN-20261214.md).
