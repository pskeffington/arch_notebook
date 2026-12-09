# Clinton-scale synthetic topology UI acceptance — 2026-12-09

## Handoff

- **Task / owner:** Verify grouped topology behavior in the production Chart analysis pane at Clinton-corpus scale; Codex QA session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source commit:** `9961ea53449afe7e28065cc3374b8f63848c212f`.
- **Scope:** The checked-in fictional silo-mesh fixture exercises hop grouping, reachability counts, a cross-group broker, map rendering, and selected-group contacts.

## Result

**PASS.** `clinton_scale_silo_mesh_renders_in_production_analysis_pane` passed in optimized release mode (exit 0). Assertions confirmed 2,813 entities, 6,173 relationship records, 17 topology groups, 2,809 reachable entities, four entities outside the origin component, and nine distinct groups reached from the synthetic broker. The production action rendered the contact-group summary and sampled topology map, then rendered the broker's selected cross-group contacts.

Command:

```sh
CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline clinton_scale_silo_mesh_renders_in_production_analysis_pane -- --nocapture --test-threads=1
```

This is a synthetic, Clinton-sized topology fixture. It does not validate the unavailable Clinton email corpus, PDF ingestion, Qwen processing, or human review. Native GPU/compositor presentation also remains open. The raw test output is [here](artifacts/PROXIMITY-CLINTON-SILO-CURRENT-HEAD-20261209.log); its SHA-256 is `39b97e18e00d18f1a277e946f8d98e8f76258211602fe3d3e728c38434bf1822`.
