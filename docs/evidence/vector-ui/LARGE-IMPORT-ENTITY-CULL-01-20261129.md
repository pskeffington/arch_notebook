# Large-import offscreen entity paint culling — 2026-11-29

- **Task / owner:** Large-scale graph UI QA and repair; implementation session.
- **Candidate source:** `9eaa30c135f99a5173de0b740115f7d5b83f53e1` on `codex/ui-00-chart-nested-conditions`.
- **Baseline source:** `22fe198ec656a2b71122207c5f5375d08d08cf1c`.
- **Scope:** The dense 10k/100k benchmark showed that chart entities still emitted paint shapes after a large pan moved their cards outside the canvas. Skip offscreen entity drawing while retaining chart records and selection. The benchmark runner also now streams build/test progress instead of hiding it until completion.

## Finding and repair

Before the repair, the headless full-app benchmark emitted 20,250 shapes for the 10,000-entity / 100,000-record chart after a `(20,000, 20,000)` point pan. Route culling removed only a small number of relationship shapes; entity cards and their labels were still built for the offscreen canvas.

The chart painter now checks each entity card's conservative paint bounds before computing its style and building shapes. The bounds include a small stroke/glyph margin and room for optional attribute rows. Invalid geometry remains visible to the conservative path. This affects only drawing: the entities, links, indices, and selection state are retained. The headless pan regression checks that both entity names and relationship labels disappear from the panned frame while entity count and selected entity remain unchanged.

## Acceptance results

| Gate | Result | Evidence |
| --- | --- | --- |
| Production paint regression | **PASS** | `headless_chart_paint_culls_offscreen_relationships_and_entities`: actual chart pan event path; entity names and relationship labels absent after pan; two entities and selected ID remain in app state. |
| Full Rust suite | **PASS** | `cargo test --locked --offline`: 133 passed, 0 failed, 3 ignored. |
| Dense chart frame benchmark | **PASS** | 10,000 entities / 100,000 records, deterministic fixture SHA-256 `8f7127eee91ab5ea912e0865755202f3b05b35d0347012774c056ddd948318a8`, 1440×900, release test profile, five warmups and 15 samples. Raw comparison: [LARGE-IMPORT-ENTITY-CULL artifact](artifacts/LARGE-IMPORT-ENTITY-CULL-01-20261129.json), SHA-256 `1659f9f22696370a1a1569ca064dbd94c52c1907c675ecf95dac970a2225d5e1`. |
| Benchmark runner progress | **PASS** | A minimum-size smoke benchmark built the release test binary, streamed stage/test output, passed, and wrote valid JSON. |
| Native display/GPU | **NOT MEASURED** | This is headless CPU frame-build and egui tessellation evidence; no GPU, compositor, presentation, FPS, or input-to-display result is claimed. |

With route culling enabled in both source runs, neutral-pan output remains 20,350 shapes. At the extreme pan, shapes fall from 20,250 to 10,250, a deterministic reduction of 10,000 shapes (49.4% of the emitted shapes in that panned frame). Candidate frame-build median changes from 23.72 ms to 21.71 ms and CPU tessellation from 0.794 ms to 0.600 ms. Those timings are sequential pre/post measurements, not interleaved; treat them as host-specific observations, not universal targets or a fully controlled causal estimate.

The navigator intentionally continues to draw an overview point for every entity. It accounts for about 10,000 of the remaining shapes in the extreme-pan frame; this preserves the full-chart overview while the main canvas skips offscreen card detail.

## Commands and provenance

- `cargo fmt --all` — exit 0.
- `CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo test --locked --offline` — exit 0; 133 passed, 0 failed, 3 ignored.
- `python3 -B -c "import ast,pathlib; ast.parse(pathlib.Path('scripts/benchmark-chart-egui-tessellation.py').read_text())"` — exit 0.
- `python3 scripts/benchmark-chart-egui-tessellation.py --output /tmp/arch-notebook-dense-10k-100k-after-entity-cull.json --sizes 10000 --families dense --iterations 15 --compare-pan 20000 20000 --target-dir /home/sysadmin/.cache/arch-notebook-qa-target` — exit 0; two matched pan cases.
- Candidate release test-binary SHA-256: `447bee9c5d79dc4ecf08a9cc30d319e237cc724ebb4e869291f1f0eeac3d1a0d`.
- Candidate source inputs in the benchmark worktree match commit `9eaa30c`; no product changes followed the benchmark build.

**Handoff:** Offscreen entity shape generation is repaired and measured on the dense synthetic workload. Native pointer/visual review and GPU/compositor timing remain open. The navigator still renders all entity overview dots; revisit only if a separate navigator benchmark shows it needs a bounded sample.
