# Large-import graph and interaction QA — 2026-12-17

## Handoff

- **Task / owner:** opt-in release validation of large graph compression, topology analysis, and analyst interactions / Codex.
- **Source baseline:** `df2ea16cb8fef47e9c9d341284ecd8ee29d366d4` on `codex/ui-00-chart-nested-conditions`.
- **Scope:** ten ignored production-path release stress tests. Inputs are generated fixtures; they do not replace the absent Clinton mailbox corpus.
- **Build:** `CARGO_TARGET_DIR=/tmp/arch-notebook-target`, release profile, locked dependencies, offline mode.

## Results

Each command used this form:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline TEST_NAME -- --ignored --nocapture --test-threads=1
```

All ten commands ran exactly one test and passed:

| Gate | Measured result | Evidence SHA-256 |
| --- | --- | --- |
| 100k-node / 1m-arc directed SCC compression | Bounded: 100,000 singleton SCCs → 4 screen groups, 1,053.571 ms. Strict mode retained 100,000 groups, 674.860 ms. Quotient audit: 12 ordered pairs, 0 overstated / 0 understated; 3 of 6 comparable geodesics shortened, maximum delta 9,989 hops. | `421d7aadeb76d0cc3f2d957247ef7732d1e308cd4de2275f6b27495864f54007` |
| 10k SCC production overview and canvas | Bounded view: 4 groups; strict view: 10,000 groups and 9,999 reachability-backbone edges. Bounded max canvas frame 6.545 ms; strict first complete frame 4.212 ms; zoomed first complete frame 0.837 ms. | `e2246ab2ff08c2e6dadb0c9d8d9455ad534b733fb44f4ac0454f30a40ccdeb0a` |
| 100k-entity / 1m-link quotient paint | 46 visible nodes, 47 selected edges, all 47 edge paths center-matched; max preparation 5.577 ms, max warmed frame 0.852 ms. | `4cec94239c77165f809687647de49df82d41a700d70f2dca2ccc5a7dde2ec276` |
| 10k-node DAG transitive reduction | 19,997 input arcs → 9,999 retained arcs with chain reachability preserved, 14.614 ms. | `9d2b7b2038b1102b209751a278cbcc58977edc983859672fda5648776ed3ccd8` |
| Million-link topology worker and map | 100k entities, 1m links; 88,959 groups, 866,169 interactions; 100k proxies. Worker 3,446.750 ms; maximum complete frame 6.690 ms. | `26510ca82ac151182d18659755758cfe7f9e869cdb58893f4d1b8a4e6cc6568f` |
| 100k-entity community hierarchy and drilldown | 1m links; 2 levels `[50,000, 8]`; all entities retained. Focus drilldown: 9,876 entities, 43,460 boundary pairs. Worker analysis 15.292 s; peak RSS 1,413,616 KiB. | `96b8dcdda0a00142285e0c3a77175ea0258169048339710117b0f95a6fdf193b` |
| Hub-skew / parallel-record graph | 100k entities, 1m records, 100k unique pairs, 900k duplicate records; 100 hubs and 100 articulation entities retained. Cold/warm graph frames 13.682 / 7.579 ms. | `aa23399de090579c687a014b1da52d62043e855e2b24f988e09ee980e0839da6` |
| Pointer pan, zoom, selection and hub rows | 100k chart drag update 2.690 ms; 100k-record linked-rows pane completed in 80.306 ms over 21 progress frames, maximum 4.095 ms. | `f513598ec30d209d1601292ed77e43fcf4e5485f7f4c6d4214e82268721c97c4` |
| Large-chart zoom refresh | 100k entities, 20 zoom steps; p95 frame 2.723 ms, geometry ready 13.213 ms, 34,998 visible entities. | `04d03de05d4edefe7bd968420cfadd2dba7cb936975d9f1849973b8a35798775` |
| File → Open 100k / 1m case | Generated 455,593,839-byte case opened through the actual file menu. Load 18.545 s, 638 loading frames (maximum 0.538 ms), first complete canvas frame 2.991 ms, community analysis 15.237 s, topology frame 1.676 ms. Fixture is guarded by a temporary-directory cleanup object. | `2148ee890c5733d29b4af1e268976bb2857b96dd95fef172395d1ea623132b61` |

Raw outputs are in this directory under the matching test-name `-RELEASE-20261217.log` filenames. Confirm test execution from each log’s `running 1 test` and `test result: ok; 1 passed` lines; a zero-test filter is not a pass.

## Acceptance ledger

- **PASS:** directed compression, SCC-preserving mode, quotient rendering, DAG reduction, million-link worker, hierarchy drilldown, hub skew, pointer navigation, zoom geometry, and real File-menu loading all passed on the current source baseline.
- **PASS:** screen-level quotient reachability is computed on the highly compressed 100k / 1m case and discloses shortened paths.
- **NOT RUN / BLOCKED:** the exact user-designated Clinton August 31 mailbox PDF, case JSON, and SQLite database are absent from `/home/sysadmin/Research.Databases/TRANSCRIBE/`; no NFS/CIFS share is mounted. Related public case letters are not treated as substitutes.
- **NOT RUN:** Qwen content analysis on the mailbox corpus and native desktop/GPU visual acceptance. These release stress logs are headless CPU test evidence.

## Next step

When the research share or corpus is available, verify the original source hash, replay the current-candidate Clinton acceptance harness, and run its real-corpus topology and interaction gates. Keep message-level content out of Git; upload only redacted aggregate reports and digests.
