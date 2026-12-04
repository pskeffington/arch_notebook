# Community analysis worker scale QA

**Result: PASS** for the tested synthetic scale and headless UI flow. **BLOCKED** for native pointer acceptance and the retained Clinton corpus rerun.

## Handoff

- **Task / owner:** Large-scale chart UI responsiveness QA / Codex orchestrator.
- **Baseline:** `b0d36189de130372d3e9c6da34e3e027b9773b22` (`codex/ui-00-chart-nested-conditions`).
- **Candidate source commit:** `f9216776981f919adee9ebc49041bb379d23b78b`.
- **Candidate product tree:** `889a5fb00515620a13a5429b0f58684705f26ced`.
- **Synchronized full tree:** `65fe2adda32466e3c4ddf490c485f055dd5c15c0`.
- **Remote branch commit:** `87d093eff841c392d2f7c50c1c1c1e99b6928cbf` on `codex/ui-00-chart-nested-conditions`.
- **Scope:** Community detection and cross-community interaction/proxy aggregation in the active chart analysis panel.
- **Changed product path:** `src/main.rs`.

## Finding and correction

The “Detect communities” and “Refresh” controls previously ran modularity partitioning and interaction aggregation synchronously from the egui update handler. Large charts could therefore stall while the user waited.

Both actions now snapshot entity IDs/names and relationship endpoints/direction, run the analysis on a worker thread, and publish through a channel. The UI reports that community detection is running and continues to render. Results carry chart ID and graph revision; a result for a changed chart or graph is discarded. The existing record order and direction accounting are preserved for interaction summaries.

## Evidence

Commands were run in `/tmp/arch-notebook-remote-candidate` with the repository's locked dependencies offline and build output directed to `/tmp/arch-notebook-target`.

| Check | Result | Evidence |
| --- | --- | --- |
| `cargo fmt --all -- --check` | PASS · exit 0 | Formatting clean. |
| `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --locked --offline` | PASS · exit 0 | 149 passed, 0 failed, 3 ignored; 11.78 s. |
| 10k entity / 100k relationship worker regression | PASS · exit 0 | Worker ran in background, a production headless chart frame was emitted during analysis, all 10k entities remained represented, and relationship record-index totals matched interaction record totals. Focused run: 2.85 s. |
| Headless Detect communities UI flow | PASS · exit 0 | Button starts a worker; running state is observable; completed groups, interactions, proxies, and virtualized community browsing remain available. Focused run: 0.57 s. |
| `git diff --check` | PASS · exit 0 | No whitespace errors. |
| Native Linux release build | PASS · exit 0 | Built the synchronized candidate in the Linux desktop sandbox after installing the missing `libsqlite3-dev`; executable SHA-256 `34cdeddddddc8ae96ab4dec2295a254a5ee652fff01ff2361d611a37d2dd3bfa`. |
| Native app load and Detect communities / Refresh | PASS · observed | Opened the generated dense 10k/100k case, clicked Detect communities, observed 4,462 communities and 3,962 cross-community pairs, then refreshed successfully. The saved screenshot is [`community-detection-10k-native-20261204.png`](artifacts/community-detection-10k-native-20261204.png) (SHA-256 `e1927a738ce23fb9c2c283b7308f2a01a34605ac558c078da8b0211714820a20`). |

Three ignored tests include two retained-Clinton-corpus checks and one opt-in benchmark. They were not counted as passes.

## Limitations and next action

- The mounted `Research/temp` SMB share was not visible in this runtime: `/home/sysadmin/Research/temp` did not exist and no Research/SMB mount was listed. The retained Clinton corpus could not be opened here.
- Native display launch, pane scrolling, detection, refresh, and screenshot review passed in the desktop sandbox. GPU/compositor timing and native frame rate were not measured; the observed clicks do not establish responsiveness under every pointer/scroll path.
- The shell could not resolve `github.com` for `git fetch`; the connected GitHub API updated the requested feature branch, and its tree `65fe2adda32466e3c4ddf490c485f055dd5c15c0` was verified to match the local candidate tree. The checkout's `origin` tracking ref remains stale and its local commit graph differs from the API-created remote commit, so Git reports the branch as ahead despite content being synchronized.
- **Next owner/action:** reconnect or expose `Research/temp`, run the retained Clinton corpus regression, and repeat native chart interaction review on the candidate source. Keep these gates BLOCKED until evidence exists.
