# Clinton corpus local evidence status — 2026-12-08

## Current result

A local aggregate-only acceptance summary exists at `/home/sysadmin/.cache/CLINTON-CORPUS-QA-current-232484a.json` (SHA-256 `9176aba51fd55d87eb29bd526fbaa28b7e15d3e5e0ede0b6dff3098e5c9832db`). It reports:

- Saved case: 2,813 entities, 6,173 relationship records, 2 snapshots, 2 SQL batches, and 2 SQL runs.
- Query-only saved-job validation: 1 passed, 0 failed.
- Latest run replay: `PASS`, 6,173 rows, 0 skipped rows.
- Default-redacted analysis packet: 643 detected communities, 945 cross-community contact rows, 291 proxy candidates, all 2,813 entity centers rendered, 0 labels outside the SVG viewport, and no optional names/relationship labels/IDs/evidence references included.
- Read-only source hashes were unchanged.

This is an existing local summary, not a fresh run from this checkout. Its declared result is `PASS`, but it explicitly records `human_content_review: NOT RUN`, `pdf_extraction_completeness: NOT ESTABLISHED`, and `qwen_analysis: NOT RUN`.

## Current data availability

The expected `/home/sysadmin/Research.Databases/TRANSCRIBE` directory is empty and `findmnt -t nfs,nfs4,cifs` reports no mounted network share. The 2,058-byte cache JSON is aggregate QA metadata; it does not contain the saved case, source database, or PDF. Political-email PDF files are present under `TRANSCRIBE-QA`, but no raw Clinton corpus case/database was found in the expected location for a current-head rerun.

## Disposition

- Current-head synthetic large imports and chart responsiveness: see [current-head large import QA log](artifacts/large-import-current-head-20261208.log).
- Existing Clinton technical summary: **PASS, historical/local evidence only**.
- Fresh Clinton SQL, topology, extraction-completeness, Qwen, and analyst content review: **OPEN** until the case, database, PDF, and required local model are available.

## Current-head topology UI stress

At source commit `98e1347`, the release test `tests::clinton_scale_silo_mesh_renders_in_production_analysis_pane` passed (1/1). It creates a synthetic 2,813-entity, 6,173-record silo mesh, invokes the production “Measure hop layers” action, and verifies 17 hop groups, 2,809 reachable entities, 4 isolates, and the broker's 9 expanded map contacts in the production chart pane. Raw test evidence: [synthetic topology log](artifacts/clinton-scale-silo-current-head-20261208.log). This validates the real UI path at corpus-sized counts but does not replace analysis of the retained source corpus.
