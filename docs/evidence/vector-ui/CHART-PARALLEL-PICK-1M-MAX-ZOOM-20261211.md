# One-million-record chart at maximum zoom

- **Task / owner:** Large-scale chart rendering, picking, and inspector QA / Codex
- **Branch:** `codex/ui-00-chart-nested-conditions`
- **Source baseline:** `828efd7e774fc7b9c6f8c5357eb1a11029c3d537`
- **Fixture:** Two synthetic entities with 1,000,000 uniquely identified undirected parallel relationship records.
- **Execution:** Optimized release profile, production headless app frame at 1440×900; chart opened at saved zoom 2 and then exercised at maximum zoom 5.

## Results

| Check | Result | Evidence |
| --- | --- | --- |
| Zoom 2 production route sample and exact pointer selection | PASS; 96 sampled routes, exact `PARALLEL-0500000` | Focused raw logs and assertions |
| Maximum zoom dense route sample | PASS; 600 sampled routes, exactly the production maximum | Focused raw logs and assertions |
| Maximum zoom cache | PASS; zoom 5, route sample matches production sampler, lane cache covers 1,000,000 record indexes | Test assertions |
| Maximum zoom disclosure | PASS; dense view tells analysts all records remain in Connections | Test assertion |
| Maximum zoom chart frames | PASS; first/settled 0.847/1.071 ms, repeat 0.781/0.926 ms | Focused raw logs |
| Show-all-labels override at maximum zoom | PASS; disclosure says the override applies to the visible route sample; first/settled frames 1.574/1.377 ms, 1.541/1.482 ms, and 1.558/1.427 ms | Focused raw logs and assertions |
| Connections expansion | PASS; 1,000,000 records retained for the single neighbor; progress-frame maximum 15.324 ms, repeat 13.047 ms | Focused raw logs and assertions |
| Full optimized suite | PASS; 205 passed, 0 failed, 12 ignored | `CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline`, exit 0 |
| Format and whitespace | PASS | `cargo fmt --all -- --check` and `git diff --check`, exit 0 |
| Native GPU/compositor presentation | BLOCKED | The sandbox has no accessible Wayland/X11 session; see [native launch check](NATIVE-CHART-LAUNCH-CHECK-20261211.md). These results are headless CPU UI evidence. |

The one-million-record case switches from its saved zoom 2 to zoom 5, confirms the production route sample reaches the 600-route ceiling, then enables the show-all-labels override. The production disclosure accurately states that the override applies to the visible route sample. Eight focused release runs passed. Maximum-zoom chart frames stayed below 1.7 ms, and all-labels frames stayed below 2.4 ms. Across all eight runs, expansion progress frames peaked at 16.110 ms, under the 16.7 ms target. Five stability repeats peaked at 13.040, 11.661, 11.846, 4.339, and 11.691 ms. These measurements are synthetic and host-specific.

## Reproduction

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline one_million_parallel_records_expand_without_blocking_ui -- --ignored --nocapture --test-threads=1
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline
cargo fmt --all -- --check
git diff --check
```

## Raw log SHA-256

- `artifacts/CHART-PARALLEL-PICK-1M-MAX-ZOOM-20261211.log`: `7fd3033b1313c9053ec2c30f96bbbedd274464aa2ab782f3ab755d18c60e068a`
- `artifacts/CHART-PARALLEL-PICK-1M-MAX-ZOOM-REPEAT-20261211.log`: `b06f2ed86dc23f4b4fc40cbd7a2d39d5a3eca465efc43322933d659662e6f034`
- `artifacts/CHART-PARALLEL-PICK-1M-MAX-ZOOM-ALL-LABELS-20261211.log`: `710e2654cb5ba0c4949c1cf9b5f8ce8e7585dd0df36ad7051e34ceffd64bb29a`
- `artifacts/CHART-PARALLEL-PICK-1M-MAX-ZOOM-ALL-LABELS-REPEAT-20261211.log`: `31910d52fcf6b03559f3f27e4258a8b4565fde4d4466ad011c752f59543d8c1e`
- Five repeat stability logs are stored as `artifacts/CHART-PARALLEL-PICK-1M-MAX-ZOOM-STABILITY-01-20261211.log` through `...-05-20261211.log`. Their SHA-256 values are `1248b7ddeef4dc6e18753eecf4844cc9b9ea20fd13c0ed5c9328cc6abb6a141f`, `2ac444adf7f57a98a6df3fbc832b2f92fbe50b463bba33ffdd8cb31ae2fc02cd`, `ccd8e92b7a5c1c52f76891e9b49a35ba17edbe44af0b2ab50ec42d5c103f689f`, `2b7dd9f6195e92558f63828355817e5d3f87050f329716ccf1592566d9b6ce92`, and `3c7c528ccc072d1213f28d6c45fd36f735ea2579d2d5e35582febe05252e2dda` in order.
