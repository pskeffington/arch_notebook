# Community analysis worker and dense overview scale QA

**Result: PASS** for the exact-source automated scale checks and the recorded native sandbox flows. **BLOCKED** for a fresh Clinton corpus rerun because its mounted case file is not visible in this session. GPU/compositor timing is unmeasured.

## Handoff

- **Task / owner:** Large-scale chart UI responsiveness and density QA / Codex orchestrator.
- **Candidate source commit:** `daba95a2bf4bc2b7d3b3b77275fadd8f0d07fe75`.
- **Candidate product tree:** `d7e1022209e1561389f74337e966b8ccab505078`.
- **Scope:** Worker-backed community analysis and dense chart entity overview rendering.
- **Changed product path:** `src/main.rs`.

## Findings and corrections

Community detection and Refresh now snapshot chart data, run on a worker, and apply results only when the chart and graph revision still match. A headless production-frame regression verifies that a 10k-entity/100k-record graph continues rendering during analysis.

At overview zoom, visible entity marks now aggregate into 32-point screen-space cells. In the native 10k synthetic case this reduced 10,000 entities to 338 visible marks. Entities remain individually represented in the model; zoom, selection, focus, and timeline modes retain individual marks. This visual aggregation is separate from semantic community detection and contact-group topology.

## Evidence

Commands ran against the exact source commit above with locked dependencies offline and temporary build output outside the checkout.

| Check | Result | Evidence |
| --- | --- | --- |
| `cargo check --locked --offline` | PASS · exit 0 | Exact candidate workspace check. |
| `cargo test --locked --offline` | PASS · exit 0 | 150 passed, 0 failed, 3 ignored; 12.18 s. The ignored cases include two retained-Clinton tests and one opt-in benchmark; they are not passes. |
| 10k entity / 100k record worker regression | PASS · exit 0 | Worker test emitted a production headless frame and asserted the dense overview disclosure during analysis. |
| Dense entity marker regression | PASS · exit 0 | Confirms 1,000 visible entities condense to fewer than 25% marks, counts remain represented, selection stays individual, and offscreen entities are omitted. |
| `cargo fmt --all -- --check`; `git diff --check` | PASS · exit 0 | Formatting and whitespace clean. |
| Latest native release build | PASS · exit 0 | Built in Linux desktop sandbox at the exact candidate source. Executable SHA-256 `51e151508eba985f89ef0dc005602cb4ea6ae0cd38078a5db567be2a46b28a47`. |
| Dense overview visual observation | PASS · observed | The sandbox run reported 10,000 visible entities condensed to 338 marks. This is a visual observation; the desktop image was running the immediately prior source commit, so it is not presented as exact-head screenshot evidence. |
| Native topology and selection interaction | PASS · observed on prior source | Synthetic 10k/100k case: Map contacts produced 20 within-layer groups, 200 cross-group records, 20 reachable entities and 9,980 outside the origin component. Selecting G3 showed 1 entity, 0 internal records, 2 contact groups. Screenshot [`community-topology-10k-native-20261204.png`](artifacts/community-topology-10k-native-20261204.png), SHA-256 `48e1147d77fd76f3e440ad16f5329ba4c54673216870c7e39309a0170fa94aa5`. |

The earlier native Detect/Refresh screenshot is [`community-detection-10k-native-20261204.png`](artifacts/community-detection-10k-native-20261204.png), SHA-256 `e1927a738ce23fb9c2c283b7308f2a01a34605ac558c078da8b0211714820a20`. That run showed 4,462 communities and 3,962 cross-community pairs. The native visual interactions were on a prior source commit; exact-head test and build results are listed separately.

## Limitations and next action

- The user reports the share is mounted, but `/home/sysadmin/Research/temp` and `/home/sysadmin/Research.Databases/TRANSCRIBE` do not exist in this runtime; no Research/SMB mount appears in `mount`. A few Clinton-related source PDFs are visible in `TRANSCRIBE-QA`, but the retained case JSON required by the tests is absent. **Fresh Clinton corpus rerun: BLOCKED.** Previously recorded Clinton results in older evidence remain historical and are not claimed as this candidate's run.
- GPU/compositor timing, presented frame rate, and hardware GPU selection were not measured. Native sandbox screenshots show app state, not those performance properties.
- The shell Git remote could not resolve GitHub; the connected GitHub API is used to sync the candidate branch and its tree is verified against local content. Local tracking metadata may remain stale.
- **Next action:** expose the retained Clinton case in this session and rerun its ignored integration tests on this candidate; separately measure native GPU/compositor presentation if that is an acceptance requirement.
