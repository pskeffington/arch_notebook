# CLINTON-CORPUS-QA-08 — current installed Rust release

## Handoff

- **Task / owner:** Revalidate SQL automation and topology against the primary Clinton corpus on the current installed candidate; implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source revision:** Product binary was built and installed from source commit `5cbb1a9d65441feb9d3f5edc04e77fcf4060cff5` (the subsequent `692fccd` changes evidence documentation only).
- **Binary:** `/home/sysadmin/.local/bin/arch-notebook`, SHA-256 `819dd79ea6cc1da1ed5b26066273e6d2a4ff77a007474e09a8b2510710f8add2`.
- **Aggregate report:** [sanitized JSON](artifacts/CLINTON-CORPUS-QA-08-current-installed-20261128.json), SHA-256 `85ebad1bd5050a65f70fdc4f9fa2227567dcdac0bc4f4cf6e6f3099d5aa79ec1`.
- **Data boundary:** Source PDF, case, and SQLite database remain local and unchanged. Only file hashes and aggregate counts are recorded here.

## Acceptance

| Gate | Result | Evidence |
| --- | --- | --- |
| Query-only automation preflight | PASS | One enabled query-only job passed; zero failed. Exit code 0. |
| Saved-run replay against SQLite | PASS | 6,173 relationship rows, zero skipped rows, zero added/removed/changed records. Exit code 0. |
| Default-redacted analysis packet | PASS | 2,813 entities and 6,173 records; 643 detected communities, 945 cross-community contact rows, and 291 proxy candidates. No names, relationship labels, IDs, or evidence references included. |
| Packet topology geometry | PASS | All 2,813 entity centers render in bounds; no labels outside the SVG; 704 y-rows, maximum row size 4. Source has 2,793 saved out-of-range positions, which the packet renderer remaps. |
| Source immutability | PASS | PDF, case, and database hashes match before and after the acceptance harness. |
| PDF extraction completeness | NOT ESTABLISHED | This SQL replay and aggregate packet do not validate unique email extraction or corpus completeness. |
| Qwen GPU inference and human content review | NOT RUN | The acceptance harness performs no Qwen inference and no human review. Current GPU runtime access is separately blocked; see [GPU runtime probe](../deployment/CLINTON-QWEN-GPU-RUNTIME-PROBE-01-linux-20261128.md). |
| IBM compatibility and native interaction | NOT TESTED | No IBM application/schema validation or native interaction on the real case was part of this run. |

## Reproduction

```sh
python3 scripts/test-clinton-corpus-acceptance.py \
  --binary /home/sysadmin/.local/bin/arch-notebook \
  --pdf /home/sysadmin/Research.Databases/TRANSCRIBE/hillary-clinton-emails-august-31-release.pdf \
  --case /home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json \
  --database /home/sysadmin/Research.Databases/TRANSCRIBE/clinton-email-analysis.sqlite \
  --report /tmp/CLINTON-CORPUS-QA-692fccd.json
```

Observed result: `PASS`, exit code 0. The report is aggregate-only; no extracted email content is committed.
