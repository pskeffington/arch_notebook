# Clinton DOJ OIG PDF text-extraction speed, run 03 — 2026-12-11

## Result

**PASS — available Clinton-related PDF text extraction. BLOCKED — Clinton mailbox processing speed.** The available source, `clinton-email-server-doj-oig-2018.pdf`, completed five `pdftotext` runs with exit code 0 and no stderr. End-to-end times were **1,310.582–1,609.325 ms**, with a **1,476.990 ms median**.

This is the 2018 DOJ Office of the Inspector General investigative report, not the 7,000-email mailbox export. Its SHA-256 is `b8a52e6077e1a31b28890b3e73a575c7c28e4eba1276c657c13d324bfa414501`; size is 8,681,862 bytes and `pdfinfo` reports 568 pages. The historical 34.1 ms measurement was a synthetic graph-frame measurement, not Clinton-file processing.

## Reproduction

```sh
pdftotext -layout -enc UTF-8 clinton-email-server-doj-oig-2018.pdf /dev/null
```

Five subprocess timings, measured using Python `time.perf_counter_ns()`:

```text
1448.619 ms (exit 0)
1482.228 ms (exit 0)
1609.325 ms (exit 0)
1310.582 ms (exit 0)
1476.990 ms (exit 0)
```

Machine-readable aggregate measurements are in [CLINTON-PDF-TEXT-SPEED-03-20261211.json](artifacts/CLINTON-PDF-TEXT-SPEED-03-20261211.json). The command sends extracted text to `/dev/null`; no extracted document text was saved or added to Git.

## Limits and next step

This measures Poppler PDF text extraction only. It does not measure Arch Notebook case loading or graphing, OCR, TRANS, Qwen inference, GPU acceleration, or human review. Repeated runs include process startup and are affected by the local filesystem cache. The actual mailbox export/case file was not found in mounted inputs, so mailbox processing speed is **BLOCKED**. Run the mailbox case benchmark after that corpus is mounted.
