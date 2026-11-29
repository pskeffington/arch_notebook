# Reported graph processing speedup

Date: 2026-11-29. Evidence class: user-reported observation; independent reproduction pending.

During the 10,000-entity graph compression engineering discussion, the user reported a major speed improvement from 4.30 to 0.86.

| Metric | Value |
|---|---:|
| Before | 4.30 |
| After | 0.86 |
| Absolute decrease | 3.44 |
| Speedup (before / after) | 5.0x |
| Relative time reduction | 80% |

The speedup and relative decrease are arithmetic comparisons, conditional on both values measuring the same operation in the same units under comparable conditions. Units, exact workload and fixture hash, timed operation, host, configuration, baseline/candidate build SHAs and repeated run results were not supplied. The documentation branch head at capture was aceee9c5a1573b2f25b0d1db099ea6a6ec7b9077; this is not the tested binary revision.

## Follow-through

- Record the exact timed operation and units, test fixture entity/relationship counts, host and baseline/candidate SHAs.
- Preserve baseline/candidate configurations and repeat equivalent release-mode runs; report latency distribution and memory.
- Confirm readable bounded graph overview, exact entity/relationship conservation, search, expansion, path and evidence retrieval.
- Keep this observation separate from [the synthetic compression probe](../../research/compression-probe-results.md). Do not infer native frame rate, full workload speedup or visual acceptance from these two values.

Status: reported improvement recorded; native acceptance remains pending.
