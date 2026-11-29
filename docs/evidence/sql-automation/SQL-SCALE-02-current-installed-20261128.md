# SQL-SCALE-02 — current installed release on a 7,121-row joined-header workload

## Handoff

- **Task / owner:** Verify SQL automation on a larger, composite-identity workload; implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Product binary:** `/home/sysadmin/.local/bin/arch-notebook`, SHA-256 `819dd79ea6cc1da1ed5b26066273e6d2a4ff77a007474e09a8b2510710f8add2`.
- **Workload:** Fictional joined email headers without message bodies.
- **Sanitized report:** [aggregate JSON](artifacts/SQL-SCALE-02-current-installed-20261128.json), SHA-256 `ad8974fac97c503aca1fa3f2f82cd29753889840cce370a91f6c9acca8137e8a`.
- **Data boundary:** Full case and SQLite fixture remain under `/tmp/arch-notebook-sql-scale-20261128`; only aggregate counts and hashes are recorded.

## Acceptance

| Gate | Result | Evidence |
| --- | --- | --- |
| Query-only preflight | PASS | The saved query validated without a capture. |
| Two 7,121-row captures | PASS | Both snapshots contain 7,121 relationship records; no rows were skipped. |
| Composite relationship identities | PASS | 7,121 distinct composite record IDs are preserved despite 4,121 repeated endpoint pairs. |
| Sparse joined attributes | PASS | Nullable attributes are retained; 1,200 endpoint entities have department values and 6,105 records have non-null thread values. |
| Snapshot comparison | PASS | Expected confidence decline is detected between captures. |
| Atomic case writes | PASS | The harness confirms case persistence is atomic. |
| Read-only SQL captures | PASS | The source hash is unchanged during each capture. The harness intentionally changes the fictional source between captures to construct the comparison. |
| Live scheduling and IBM validation | NOT TESTED | The harness runs no host scheduler and does not use IBM software. |

## Reproduction

```sh
python3 scripts/test-sql-scale-acceptance.py \
  --binary /home/sysadmin/.local/bin/arch-notebook \
  --work-dir /tmp/arch-notebook-sql-scale-20261128
```

Observed result: `PASS`, exit code 0. Durations were 89 ms and 129 ms on this run and are not a performance claim.
