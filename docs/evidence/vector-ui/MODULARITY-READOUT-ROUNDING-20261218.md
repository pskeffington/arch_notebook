# Modularity readout rounding correction — 2026-12-18

## Handoff

- **Task / owner:** correct misleading signed-zero Q values in the graph compression readout / Codex.
- **Baseline:** `7cc04aa929a11dc11ca206372ba92f71526c00cf` on `codex/screen-centrality-rank-retention-20261217`.
- **Scope:** format hierarchy and screen modularity values at three decimals without rendering rounded negative zero; rerun the production 10k-SCC / 100k-arc canvas interaction.
- **Changed paths:** `src/main.rs`, `README.md`, this report, and two raw logs.

## Finding and fix

The large production-overview fixture produced `SCREEN Q -0.000 · ΔQ +0.000` in strict SCC mode. This was a rounding artifact: the score was negative but its magnitude rounded to zero at the display precision. The readout now formats signed thousandths explicitly, mapping values that round to zero to `+0.000` while preserving nonzero signs. The same formatter serves hierarchy Q and screen Q / ΔQ. The [pre-fix interaction log](production-quotient-canvas-10k-scc-debug-20261217.log), SHA-256 `6b10c67e59fb3f1dca65221844088ef632f016a83feead99309f57f30784eabb`, captures the misleading output.

## Validation

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS** |
| `tests::modularity_readout_rounding_never_emits_negative_zero` | **PASS**, covers negative zero, the rounding boundary, and positive/negative values. |
| `tests::focused_hierarchy_modularity_uses_induced_arcs_and_labels_scope` | **PASS**, confirms signed hierarchy Q labels retain scope. |
| Opt-in `tests::production_quotient_overview_condenses_one_way_sccs_and_discloses_mixed_groups` | **PASS**, 10,000 nodes / 100,000 arcs. Bounded overview rendered 4 screen nodes with quotient reachability audit `+0/-0/12`, 3 shortened of 6 comparable paths, maximum hop delta 989. Strict view retained 10,000 SCC nodes and a 9,999-edge reachability backbone; detail paging and zoom passed. Strict readout now shows `SCREEN Q +0.000 · ΔQ +0.000`. |
| `git diff --check` | **PASS** |

Unit-test log SHA-256: `e54d4532c4076191a8099e8791eccc3523634fdea70457ecce53d75912ccb60c` ([log](modularity-readout-negative-zero-20261218.log)). Large interaction log SHA-256: `d95724b1705ef20a7650cdced4f43d1d0df5db8503137f58ed8763ec0abef5e7` ([log](production-quotient-canvas-10k-scc-debug-20261218.log)).

The canvas stress ran in the debug test profile; its timings are not release-performance claims. It is a generated graph, not the Clinton corpus. Native desktop review and real-corpus validation remain open.
