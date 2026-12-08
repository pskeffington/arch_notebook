# Linked Entity Expansion at Scale QA

**Outcome: PASS for the measured headless CPU scope.** The linked-entity and selected-item history panels now share a batched scan, sort their snapshots on a cancellable worker, and keep large inspector lists bounded through pagination and row virtualization.

## Source and scope

- Source baseline: `b2da6969361a18c8bc8eb27056a1a32bb3de3758`
- Candidate: `codex/ui-00-chart-nested-conditions`
- UI is a Rust/egui desktop application. All performance measurements below are optimized release builds using headless egui frames; they do not measure the host GPU, compositor, presentation latency, or native pointer input.
- Stress data is synthetic. Clinton-corpus acceptance is not part of this evidence.

## Changes reviewed

- Expanded linked-entity panels scan relationship and entity snapshots in batches with a 2 ms work budget per frame, then build both panel models on one worker.
- Worker label preparation deduplicates repeated relationship labels before creating owned display strings and caches lowercase sort keys for record ordering.
- Stale snapshots are invalidated when the chart or selected entity changes, and workers can be cancelled.
- The selected-item inspector pages neighbors in groups of 25 and virtualizes its relationship rows.
- The test-only synchronous implementations remain as parity references; the 10k/100k regression compares their output against the asynchronous result.

## Acceptance results

All commands used `CARGO_TARGET_DIR=/tmp/arch-notebook-target`, `--release --locked --offline`:

| Workload | Result | Observation |
| --- | --- | --- |
| 10k entities / 100k records / 9,999 hub neighbors | PASS | Expansion 158.274 ms; 40 progress frames; max measured frame 5.079 ms; cached frame median 1.228 ms. |
| 100k entities / 1m records, pointer interaction then selected-node expansion | PASS | Expansion 132.333 ms; 7 progress frames; max frame 14.885 ms; 20 neighbors. Pan 19.742 ms, zoom 10.148 ms, selection settle 13.178 ms. |
| 1m parallel records between one hub and one neighbor | PASS | Expansion 843.185 ms; 374 progress frames; max measured frame 3.474 ms; all 1m record indexes retained, one neighbor and one unique label. |
| Full release suite | PASS | 201 passed, 0 failed, 9 ignored. |
| Formatting, whitespace, offline check | PASS | `cargo fmt --all -- --check`, `git diff --check`, and `cargo check --locked --offline` succeeded. |

Each optimized UI progress-frame acceptance test enforces a strict 16.7 ms maximum. The 100k/1m run has the least margin at 14.885 ms, so this check should remain in the stress gate.

## Repeatability follow-up

A repeat run against the committed `ecc9e05092c9f43c09f38112eae68f543d4fc297` source exceeded the enforced threshold: one measured 100k/1m neighbor-expansion frame took 18.304 ms. The exact failed output is retained as `artifacts/LINKED-ENTITY-EXPANSION-REPEATABILITY-FAIL-20261208.log` (SHA-256 `20389b62cf4bbe4a69e6d35dce6d2defa904338e384b60d714b3ef6aa9a38192`). Follow-up uncommitted experiments reducing the scan slice also exceeded the same limit, so they were discarded. The earlier PASS is a successful single run, not repeatable evidence that every frame remains under 16.7 ms. Stable large-chart frame latency remains an open optimization gate.

## Evidence artifacts

Raw command output and chart diagnostic trace are retained in `artifacts/`:

- `LINKED-ENTITY-EXPANSION-10K-100K-20261208.log` — SHA-256 `78edaaf7edcddefef6a3391865fd526673e542429cc483351004c8302cd087be`
- `LINKED-ENTITY-EXPANSION-100K-1M-20261208.log` — SHA-256 `c6d4f8e17c0942c4d79424d098149b78e1fd19baf406300bd69d194069152b6b`
- `LINKED-ENTITY-EXPANSION-100K-1M-CHART-PHASES-20261208.jsonl` — SHA-256 `6d52258ebcc5a65fdaea76ec5aba4d45ddb4088f0d7f274bde78ed80c6bc99cb`
- `LINKED-ENTITY-EXPANSION-1M-PARALLEL-20261208.log` — SHA-256 `d5e42c73262b39fec6277c72dcdab739cbc06081baa3c632d1ca1ceff67ad6f4`
- `LINKED-ENTITY-EXPANSION-FULL-RELEASE-20261208.log` — SHA-256 `670b0865cfa84f1e15752be87d8b151701bd8b4545d1f82f9935cc200b3d7e37`

## Remaining validation

This evidence does not establish native visual/input behavior, GPU/compositor performance, or latency on the real Clinton corpus. The 100k/1m CPU expansion has an observed 18.304 ms repeat-run overrun against the 16.7 ms per-frame target. Repeatable headless and native large-chart latency remain open gates for the broader large-scale Q/A objective.
