# End-to-end GraphML import UI stress — 2026-12-08

## Handoff

- **Task / owner:** Exercise GraphML import through UI polling and final case application at scale; Codex implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source baseline:** `22d5b4c1f8e6ccc100982d4db3360ccf2e570021`.
- **Changed paths:** `src/main.rs` adds an ignored opt-in end-to-end acceptance test; this evidence note, README summary, and raw run log.

## Finding and acceptance

The existing 100k-item GraphML acceptance validated worker parsing and projection only. It did not traverse the UI poll that writes the temporary CSV projection, starts the delimited materialization worker, and applies the result to a chart. This run covers that full path and records every headless app update while it is active.

| Gate | Result | Evidence |
| --- | --- | --- |
| Full UI-driven GraphML preparation and apply | **PASS** | 5,066,856-byte generated GraphML imports 10,000 entities and 90,000 links into a new chart; 2,605 UI frames; 6,472 ms total. |
| UI update CPU frame bound | **PASS** | Maximum measured update 10.699 ms, below the 16.7 ms test bound. No synchronous handoff frame breach reproduced on this local optimized environment. |
| Final import status and graph counts | **PASS** | Final status begins `GRAPHML IMPORT ·`; final counts are exactly 10,000 entities and 90,000 links; new chart is active. |
| Full optimized Rust suite | **PASS** | `cargo test --release --locked --offline -- --test-threads=1`: 202 passed, 0 failed, 11 ignored; exit 0. |
| Formatting and whitespace | **PASS** | `cargo fmt --all -- --check` and `git diff --check`: exit 0. |

## Reproduction

```sh
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target \
  cargo test --release --locked --offline \
  graphml_import_applies_100k_items_without_blocking_the_ui \
  -- --ignored --nocapture --test-threads=1
```

Raw output: [GRAPHML-UI-100K-CURRENT-HEAD-20261208.log](artifacts/GRAPHML-UI-100K-CURRENT-HEAD-20261208.log), SHA-256 `5ba5c693c6600623a87099b79d6a742a7a1c65af7662ac1aa75969309957286d`.

Full suite output: [GRAPHML-UI-100K-FULL-RELEASE-20261208.log](artifacts/GRAPHML-UI-100K-FULL-RELEASE-20261208.log), SHA-256 `1838e5e9b259eeca980c63c1b741d42cbf5c91a253eb806df320f0bc55f05baf`.

## Limits

The test is optimized and headless. It validates full workflow state and CPU update timing in this environment; it does not establish native filesystem latency, display/GPU/compositor presentation, or physical input response. The temporary projection write remains part of the measured UI-poll path, but this run observed no frame overrun.
