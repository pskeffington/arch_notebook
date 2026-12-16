# Clinton corpus source availability recheck

**Status: BLOCKED for fresh real-corpus validation.** The original August 31, 2015 Clinton email release is not present in the current execution environment, and the official catalog endpoint could not be reached from the shell because DNS resolution failed.

## Source identity and current filesystem

The previous aggregate-only extraction ledger records the user-provided PDF as 7,121 pages with SHA-256 `00a9b9e879ffb1835cb216b69f2488e776726f6c239acccae5025b860d4805e9`. That file and the associated case/database under `/home/sysadmin/Research.Databases/TRANSCRIBE/` are absent now. `/home/sysadmin/Research.Databases` is empty and is on the local Btrfs home filesystem; no NFS, NFS4, or CIFS mount is listed. A filesystem search did not find the original named PDF.

The available `TRANSCRIBE-QA/political-email-cases-2026-11-28` PDFs are related records and oversight reports, not the 7,121-page email batch. They were not used as a substitute.

## Official recovery lead

The State Department FOIA collection identifier is `Clinton_Email_August_Release`, exposed through its [Clinton Email search collection](https://foia.state.gov/Search/Results.aspx?collection=Clinton_Email_August_Release). The [August 31, 2015 release report](https://www.pressherald.com/2015/08/31/state-department-releases-7000-pages-of-clintons-emails/) describes the State Department release as 7,121 pages; that matches the page count in the historical local extraction ledger. This confirms the collection lead, not that a newly downloaded copy would byte-match the prior file or have equivalent extraction.

The catalog JSON endpoint was probed with a 10-result request using collection `Clinton_Email_August_Release`:

```text
curl -fsSL 'https://foia.state.gov/searchapp/Search/SubmitSimpleQuery?_dc=1443406695348&searchText=%2A&beginDate=false&endDate=false&collectionMatch=Clinton_Email_August_Release&postedBeginDate=false&postedEndDate=false&caseNumber=false&page=1&start=0&limit=10' -o /tmp/clinton-august-foia-page.json
```

**BLOCKED**, curl exit 6: `Could not resolve host: foia.state.gov`. No download or corpus ingestion occurred.

## Third-party mirror lead and pipeline recheck — 2026-12-16

The [Black Vault archive index](https://documents2.theblackvault.com/documents/hillary-clinton-emails/) lists a `2015-08-00/` folder and a separate 924 MB archive through November 2020. The [August folder index](https://documents2.theblackvault.com/documents/hillary-clinton-emails/2015-08-00/) was previously saved locally as HTML and contains 4,366 PDF links, from `C05765907.pdf` through `C05778470.pdf`. A searchable sample, [C05766618](https://documents2.theblackvault.com/documents/hillary-clinton-emails/2015-08-00/C05766618.pdf), identifies itself as a State Department document dated 08/31/2015. This is a third-party mirror; no page-count manifest, integrity comparison to the historical combined PDF, rights review, or full download was completed. The 4,366 links and one sample do not establish that the folder is byte-equivalent to the user-provided 7,121-page PDF.

Fresh shell GET attempts to both `foia.state.gov` and `documents2.theblackvault.com` failed with curl exit 6 (`Could not resolve host`). Web search could inspect the directory and sample, but did not transfer document bytes into the workspace. The 924 MB archive was not downloaded.

The accepted local repository refs were rechecked: Eagle-Eye `main` `c68e9e5de5f16e2b71cb71583a68f789c8dbe178`; trans `origin/main` `f59e9578e26540a87610e82009e5b877835b6632`. Eagle-Eye's worker accepts pointer-only approved page metadata and is not a raw-PDF page-ingestion runner. The accepted trans PDF OCR adapter is `ocr_stub`; it creates a placeholder when there is no text hint. The `trans` checkout's feature branch remains dirty and behind `main`; it was not used. `ollama list` remains blocked because `127.0.0.1:11434` is inaccessible (`operation not permitted`), and no Qwen run was performed.

## Gate ledger

| Gate | Status | Evidence |
|---|---|---|
| Original PDF is present and matches the recorded hash | **NOT RUN / BLOCKED** | Expected TRANSCRIBE path is absent; historical hash is known but cannot be checked against a current file. |
| State FOIA collection metadata is retrievable | **BLOCKED** | Exact August-release collection identified; catalog JSON request failed DNS. |
| Third-party August mirror downloaded and reconciled to the historical combined PDF | **NOT RUN / BLOCKED** | Directory index and sample are readable via web search, but shell GET fails DNS; no source bytes or complete page manifest are present. |
| Accepted Eagle-Eye → trans extraction pipeline available for this raw PDF | **BLOCKED** | Eagle-Eye worker requires an approved page manifest; trans main OCR backend is a placeholder adapter. |
| Fresh PDF → email extraction → case/database validation | **NOT RUN** | Input batch unavailable. Prior 2026-11-27 extraction counts are historical and do not establish current-branch behavior. |
| Current graph compression on original email batch | **NOT RUN** | Synthetic 100k/1m evidence remains supporting scale coverage only. |
| Qwen email-content analysis / human review | **BLOCKED / NOT RUN** | Local Ollama endpoint is inaccessible; no Qwen model could be inspected or run. |
| Native overview → topology quotient → parent drilldown visual acceptance | **NOT RUN** | Desktop rendering/input is outside this source-availability check. |

## Resume procedure

When the user-provided share is mounted, first verify that `/home/sysadmin/Research.Databases/TRANSCRIBE/hillary-clinton-emails-august-31-release.pdf` exists and compare its SHA-256 with the historical value above. If the source is newly retrieved from State FOIA instead, preserve the catalog response and per-document manifest, establish that it is the intended August 31 collection, and record the new source digest. Then rerun the extraction completeness and current-branch corpus acceptance steps. Keep message text, names, addresses, and record identifiers outside Git; commit only aggregate counts, hashes, and gate results.
