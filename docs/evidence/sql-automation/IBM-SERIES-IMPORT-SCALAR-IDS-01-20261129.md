# IBM Series Import scalar SQL identity handoff — 2026-11-29

## Handoff

- **Task / owner:** Verify and continuously check the scalar-ID SQL snapshot export as a mapping option for IBM Series Import / implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Product source:** `51573272e9ab4c03a288b15fe205b04960f51cfe`.
- **Validation baseline:** `63d7bca689cec3093751c745a42c8f12ae40dcde` plus the acceptance-script change recorded in this commit.
- **Build artifact:** `/tmp/arch-notebook-target/debug/arch-notebook`, SHA-256 `ac106a6e90a3668ae6a5be3e490dcdb3e5c8e8987e3cb03696ef4bef86a3f7c5`.
- **Acceptance harness:** `scripts/test-sql-automation-acceptance.py`, SHA-256 `a12979a91001f62e12cd009318fc04505679fcba4776878d6f2d5070b6c26259`.
- **Fixture:** the disposable four-connection SQL acceptance case generated from fictional `sample_connections.sql` under `/tmp`; no real email data.

## Results

The per-job scheduled chart CSV remains optimized for Arch Notebook round trips and preserves endpoint source identity in `source_external_ids_json` / `target_external_ids_json`. The separate `--export-sql-snapshot` command emits flat `source_entity_id` and `target_entity_id` columns, plus source/target names, type, representation, relationship, date, confidence, direction, provenance, and SQL capture metadata.

The acceptance harness now exports the current saved snapshot after its baseline/current SQL captures. It verifies four output rows, both scalar endpoint-ID columns, populated fictional IDs, equality with the snapshot connection count, and an unchanged case-file hash. CSV parsing uses Python's standard library. The exported CSV SHA-256 was `f4194edfe3c6d4ad8910cefec2fc250a5a543fd24e11b32fe18606958ea1525f`. This is a local export-contract check; IBM field mapping and application acceptance remain untested.

Sanitized summary: [IBM scalar-ID export aggregate](artifacts/IBM-SERIES-IMPORT-SCALAR-IDS-01-20261129.json).

## Acceptance

| Gate | Result | Evidence |
| --- | --- | --- |
| SQL automation harness snapshot CSV export | PASS | `python3 scripts/test-sql-automation-acceptance.py --binary /tmp/arch-notebook-target/debug/arch-notebook --source-sql archive/research.databases/sample_connections.sql --work-dir /tmp/arch-notebook-sql-auto-ibm-handoff-63d7bca`; exit 0. The harness ran `--export-sql-snapshot` on its saved current snapshot. |
| CSV parsing and scalar identity fields | PASS | Harness `csv.DictReader` read four rows and confirmed `source_entity_id` and `target_entity_id` are present and populated. |
| Case mutation | PASS | The harness compared the case-file hash before and after snapshot export; hashes matched. The export does not execute SQL. |
| IBM Series Import mapping and import report | NOT TESTED | No IBM application, vendor-generated mapping specification, target schema, or import report was available. |

## Operator guidance

Use `--export-chart-csv-dir` for scheduled refresh and Arch Notebook reimport, where namespaced JSON external IDs preserve multiple source namespaces. When an IBM mapping needs scalar source/target IDs, list the selected scheduled run with `--list-runs`, then export its saved `snapshot_id` using `--export-sql-snapshot`. The SQL automation acceptance harness continuously checks the scalar-ID snapshot export. Build the `.ximp` or `.oimp` mapping in the receiving IBM application and retain its import report. These exports are candidate inputs, not IBM compatibility evidence.
