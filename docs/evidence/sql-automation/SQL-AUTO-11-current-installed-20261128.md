# SQL-AUTO-11 — current installed release on a messy SQL fixture

## Handoff

- **Task / owner:** Exercise the SQL automation and schema-adaptation flow on a disposable, fictional multi-snapshot workload; implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Product source:** Product code from `5cbb1a9d65441feb9d3f5edc04e77fcf4060cff5`; later commits through `bca0b4f` are documentation-only.
- **Installed binary:** `/home/sysadmin/.local/bin/arch-notebook`, SHA-256 `819dd79ea6cc1da1ed5b26066273e6d2a4ff77a007474e09a8b2510710f8add2`.
- **Fixture SQL:** `archive/research.databases/sample_connections.sql`, SHA-256 `5bf58753d01310afa53366098c9ee6c5535f4ea74a5b4e5e84708275a133e9df`.
- **Aggregate report:** [sanitized acceptance summary](artifacts/SQL-AUTO-11-current-installed-20261128.json), SHA-256 `90e9e0c0c088b0a837da21cab48a9b8c4ccbf7180fc5d4be9c7989b86978dd5a`.
- **Data boundary:** Workload, captures, and cases were fictional and confined to `/tmp/arch-notebook-sql-automation-native-20261128`. Only aggregate counts and hashes are committed.

## Acceptance

| Gate | Result | Evidence |
| --- | --- | --- |
| Full disposable SQL automation flow | PASS | `scripts/test-sql-automation-acceptance.py` exited 0 and returned `result=PASS`. |
| Query-only preflight and source immutability | PASS | Preflight did not save the case. The synthetic SQLite source remained unchanged during captures, comparison, chart exchange, failure capture, and schema preflight. |
| Immutable snapshots and comparison | PASS | Two snapshots each contain 4 connections; comparison exports 3 expected changes (added, removed, confidence decline, and source-note change categories). |
| CSV/TSV interoperability within Arch Notebook | PASS | Both chart exports round-trip to matching rows and leave case/source unchanged. This is internal acceptance, not IBM validation. |
| Schema drift and adaptation | PASS | Unchanged-schema preflight fails closed after a synthetic schema edit without changing the case or the queried source. Diagnosis identifies a missing `event_date` column; a manually reviewed `observed_date` repair validates read-only and captures 4 connections. Failure history remains available after repair. |
| Failure retention and batch resume | PASS | Failed capture is recorded in run history; resumed batch skips the completed job. A configuration mismatch is rejected without overwriting the saved case. |
| Live systemd/LaunchAgent delivery, IBM compatibility | NOT TESTED | The harness does not install a host schedule or contact IBM software. |

## Reproduction

```sh
python3 scripts/test-sql-automation-acceptance.py \
  --binary /home/sysadmin/.local/bin/arch-notebook \
  --source-sql archive/research.databases/sample_connections.sql \
  --work-dir /tmp/arch-notebook-sql-automation-native-20261128
```

