# SQL-AUTO-12 — current-branch SQL automation and scale acceptance

## Handoff

- **Task / owner:** Revalidate SQL automation and joined-header ingestion against the synchronized feature branch / implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source commit:** `51573272e9ab4c03a288b15fe205b04960f51cfe`.
- **Build artifact:** debug CLI at `/tmp/arch-notebook-target/debug/arch-notebook`, SHA-256 `ac106a6e90a3668ae6a5be3e490dcdb3e5c8e8987e3cb03696ef4bef86a3f7c5`.
- **Fixtures:** fictional sample connections and joined email headers without message bodies; all generated cases and SQLite databases stayed under `/tmp`.

## Acceptance

| Gate | Result | Evidence |
| --- | --- | --- |
| Locked offline debug build | PASS | `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo build --locked --offline`; exit 0. |
| SQL automation, recovery, schema adaptation, and CSV/TSV harness | PASS | `python3 scripts/test-sql-automation-acceptance.py --binary /tmp/arch-notebook-target/debug/arch-notebook --source-sql archive/research.databases/sample_connections.sql --work-dir /tmp/arch-notebook-sql-auto-5157327`; exit 0. Aggregate: [SQL-AUTO-12.json](artifacts/SQL-AUTO-12-20261128.json). |
| Joined-header scale capture and comparison | PASS | `python3 scripts/test-sql-scale-acceptance.py --binary /tmp/arch-notebook-target/debug/arch-notebook --work-dir /tmp/arch-notebook-sql-scale-5157327`; exit 0. Aggregate: [SQL-AUTO-12-scale.json](artifacts/SQL-AUTO-12-scale-20261128.json). |
| IBM Series Import application/schema acceptance | NOT TESTED | The SQL harness validates Arch Notebook's chart CSV/TSV round trips, not IBM import mapping or an IBM-generated import report. |
| Live systemd timer / LaunchAgent dispatch | NOT TESTED | This run exercised direct CLI automation only. Existing scheduler harnesses use host-command stubs and are not live dispatch evidence. |

## Observed results

The automation harness passed query-only preflight, two comparison captures, expected added/removed/confidence/source-note deltas, schema-drift rejection without case mutation, failed-run history retention, structured missing-column diagnosis, reviewed query repair, batch resume with a successful checkpoint skipped, changed-configuration resume rejection without case mutation, and matching CSV/TSV import round trips. The source database hashes were unchanged during each capture, preflight, and chart exchange.

The scale harness captured two snapshots of 7,121 fictional joined-header rows, with 7,121 distinct composite IDs, 1,500 endpoint entities, 4,121 repeated endpoint pairs, nullable joined attributes, a confidence-decline comparison, and zero skipped rows. The harness mutates the disposable source between baseline and current snapshots to produce comparison deltas; each individual query capture leaves the source unchanged.

All evidence is aggregate-only. It does not establish email extraction completeness, Qwen inference, human content review, IBM compatibility, or live scheduler behavior.
