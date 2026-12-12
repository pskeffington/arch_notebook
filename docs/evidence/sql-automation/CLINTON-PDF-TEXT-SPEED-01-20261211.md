# Clinton DOJ OIG PDF text-extraction speed — 2026-12-11

## Result

**PASS — PDF text extraction and repeated command timing.** The available Clinton-related source file, `clinton-email-server-doj-oig-2018.pdf`, completed five `pdftotext` runs with exit code 0. End-to-end subprocess times ranged from **1,248.725 ms to 1,522.204 ms**, with a median of **1,347.640 ms**.

The source is the 2018 DOJ Office of the Inspector General investigative report about the private email server investigation. The local QA manifest explicitly identifies it as an investigative report, not the Clinton mailbox export. It contains 568 pages and is 8,681,862 bytes. The source SHA-256 was `b8a52e6077e1a31b28890b3e73a575c7c28e4eba1276c657c13d324bfa414501`, matching the local QA manifest.

A full extraction to a temporary file produced 1,772,280 UTF-8 text bytes and 568 form-feed page boundaries. The temporary text output was removed. No extracted document text was added to Git.

## Reproduction

Timing used Python `time.perf_counter_ns()` around five subprocess invocations of:

```sh
pdftotext -layout -enc UTF-8 clinton-email-server-doj-oig-2018.pdf /dev/null
```

All five returned exit code 0 with no stderr. `pdftotext` was Poppler version 26.11.0. `pdfinfo` reported 568 pages and PDF 1.7.

Aggregate timings, in run order:

```text
1485.981 ms
1522.204 ms
1347.640 ms
1248.725 ms
1344.417 ms
```

The machine's page cache is warm after the first run; these timings include process startup and should be read as local repeated-command latency, not as a cold storage benchmark. Aggregate data is preserved in [CLINTON-PDF-TEXT-SPEED-01-20261211.json](artifacts/CLINTON-PDF-TEXT-SPEED-01-20261211.json).

## Scope and limits

This is a real-file PDF text-layer speed check. It does **not** measure Arch Notebook case loading, topology analysis, OCR, TRANS transcription, Qwen inference, extraction completeness, or human review. The historical local Clinton aggregate QA record reports 2,813 entities and 6,173 relationship records with SQL replay PASS, but that 2,058-byte JSON is metadata, not a loadable case or source mailbox file.

The 34.116 ms full-frame result cited in the large-topology report came from a synthetic 100k-entity/1m-link graph. It must not be attributed to Clinton. No 34.1 ms Clinton mailbox processing result is verified with the files currently available in this session. The real mailbox-case topology speed check remains **BLOCKED** until the mailbox case/database is mounted; Kube API access from this session remains denied by the local socket sandbox.
