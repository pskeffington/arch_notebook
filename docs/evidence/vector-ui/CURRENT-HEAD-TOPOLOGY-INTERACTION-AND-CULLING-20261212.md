# Current-head topology grouping, interaction, and dense-map culling QA

## Outcome

**PASS — grouped topology remains navigable and bounded in tested synthetic scenarios.** Three production UI tests passed on source commit `257ef1f4fe5e8383107540ff58dd96000a16ca3f`.

| Scenario | Result |
| --- | --- |
| Clinton-scale silo mesh | 2,813 entities and 6,173 records condensed into 17 hop groups; 2,809 reachable and 4 isolates; broker proxy appears in 9 contact groups. Production analysis pane renders the grouped topology and broker contact summary. |
| Dense map culling | 48 sampled groups / 576 contact pairs; retained 156 viewport candidates, culled 420 offscreen routes, painted all 1,872 expected route segments inside a 291×193 map clip. |
| Analyst actions and route feedback | Headless UI test passed geodesic and community actions, group selection, exact-contact selection, reciprocal direction accounting, and route hover preview/paint-order assertions. |

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline clinton_scale_silo_mesh_renders_in_production_analysis_pane -- --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline dense_proximity_map_culls_before_sampling_without_losing_visible_routes -- --nocapture
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline headless_ui_drives_geodesic_and_detected_community_actions -- --nocapture
```

All three commands exited `0`; each reported 1 passed, 0 failed, 0 ignored, 224 filtered. Test durations were 0.04 s, 0.02 s, and 0.21 s.

## Provenance and limits

- **Task:** Large-scale graph and UI/UX QA
- **Owner:** `/root` (single-session verification; no independent reviewer)
- **Inputs:** generated synthetic silo mesh and headless interaction fixtures; no external or production data.
- **Native visual QA:** not verified; this environment has no accessible X display or `/dev/dri` device.
- **Semantic validation:** the silo structure models proxy behavior but does not verify the real Clinton mailbox's relationships or proxy ranking.

These checks prove the stated synthetic structure, route culling, and headless interactions only. They do not prove native scroll/hover feel, GPU/compositor timing, or real-corpus findings.
