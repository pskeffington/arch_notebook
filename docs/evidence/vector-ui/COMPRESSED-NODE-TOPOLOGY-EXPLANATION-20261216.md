# Compressed-node topology explanation — 2026-12-16

**Task / owner:** Graph-theory integration in the analyst topology view / Codex  
**Baseline:** `f54ac53ab8260876fca837d403384c385cc93602`  
**Scope:** Make the graph-theory meaning of screen-compressed nodes explicit in their hover summary; no topology or merge behavior changed.

Compressed-node hover text now separates boundary activity from folded interaction summaries and explains the reduction directly. It reports how many connected quotient vertices are represented, distinct endpoint-pair and record totals internal to screen compression and hierarchy communities, and that screen merges require positive directed modularity gain with non-worsening conductance. Existing external in/out activity, proxy anchor, articulation, core, and conductance details remain available. These values summarize the displayed quotient; they do not make screen compression a lossless graph reduction.

## Verification

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS**, exit 0 |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline quotient_ -- --nocapture` | **PASS**, 24 passed, 0 failed, 1 ignored (opt-in 100k/1m paint stress), 282 filtered; exit 0 |

The quotient suite includes compressed-node interaction aggregation and hover content, graph-aware compression, proxy and articulation cues, cut preservation, direction-aware core checks, and the 2,813-entity synthetic Clinton-scale production quotient. That synthetic fixture rendered 30 nodes from 1,251 detected quotient vertices, retained 2,091 proxy counts, and showed four bridges. It is generated data, not the named Clinton mailbox corpus.

**Changed paths:** `src/main.rs`, this evidence note, and `README.md`.  
**Status:** PASS for headless quotient tests; native visual/GPU acceptance and fresh named-corpus analysis remain unverified.  
**Next action:** Review the hover presentation in the running notebook and validate the same summarized counts on the retained real corpus when available.
