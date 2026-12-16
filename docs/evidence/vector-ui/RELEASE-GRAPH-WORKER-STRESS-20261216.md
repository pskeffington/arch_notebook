# Release graph worker stress — 2026-12-16

**Task / owner:** Large-scale topology and graph-compression QA / Codex
**Branch / source commit:** `codex/ui-00-chart-nested-conditions` / `ebdffa71c91862fa37a4a621c5883cf559e53274`
**Scope:** Run the existing opt-in release tests for production community hierarchy, hub-skew compression, and the million-link topology worker.

## Results

All three tests passed. Each command used the release build settings below and exited 0.

### 100k entity / 1m link hierarchy and parent drill-down

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::community_hierarchy_worker_handles_100k_entities_and_1m_links -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, 1 passed. Production analysis produced 50,000 base communities → 8 parent groups, covering all 100,000 entities. Focusing one parent exposed 4,938 communities / 9,876 entities / 36,394 boundary ties / 43,460 distinct endpoint pairs. Cold/warm quotient frames were 10.299 / 3.716 ms. Worker peak RSS was 1,414,624 KiB; process peak after worker was approximately 1.35 GiB.

### Hub-skew and repeated-record compression

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::hub_skew_and_parallel_records_preserve_structural_topology_at_scale -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, 1 passed. Synthetic input had 100,000 entities / 1,000,000 records, with 100,000 unique endpoint pairs and 900,000 duplicate records. All 100 high-degree hubs remained explicit with 1,001 distinct neighbors each. The quotient retained 100 nodes / 100 edges and accounted for 99,900 hierarchy-internal pairs and 999,900 internal records. Cold/warm graph frames were 9.981 / 4.254 ms; peak RSS after analysis was 800,700 KiB.

### Million-link topology worker and bounded map

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline tests::million_link_topology_analysis_runs_in_worker_and_renders_bounded_map -- --ignored --exact --nocapture --test-threads=1
```

**PASS**, 1 passed. Production topology analysis reached 100,000 entities, formed 88,959 groups and 866,169 interactions, and retained 100,000 proxies. The map displayed a disclosed sample of 48 groups / 48 interactions. Worker elapsed time was 3.835 seconds, maximum topology polling 4.050 ms, and maximum complete UI frame 9.422 ms.

These are synthetic, headless CPU results. They are not fresh processing of the absent Clinton corpus and do not provide native desktop or GPU visual acceptance.

**Changed paths:** `README.md` and this evidence note.
**Status:** PASS for these three opt-in release stress tests.
**Next action:** Continue native/UI QA when a display session and the real corpus are available.
