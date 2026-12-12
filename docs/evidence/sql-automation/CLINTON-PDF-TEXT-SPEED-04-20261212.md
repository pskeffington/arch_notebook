# Clinton DOJ OIG PDF text-extraction speed, run 04 — 2026-12-12

## Result

**PASS — PDF text extraction. BLOCKED — Qwen/GPU analysis and mailbox processing.** The available Clinton-related PDF, `clinton-email-server-doj-oig-2018.pdf`, completed five `pdftotext` runs with exit code 0 and no stderr. End-to-end times were **1,323.372–1,642.095 ms**, with a **1,460.166 ms median**.

The source is an 8,681,862-byte, 568-page 2018 DOJ Office of the Inspector General report (SHA-256 `b8a52e6077e1a31b28890b3e73a575c7c28e4eba1276c657c13d324bfa414501`). It is not the 7,000-email Clinton mailbox export.

## Reproduction

```sh
pdftotext -layout -enc UTF-8 clinton-email-server-doj-oig-2018.pdf /dev/null
```

Five subprocess times, measured with Python `time.perf_counter_ns()`:

```text
1642.095 ms (exit 0, stderr 0 bytes)
1460.166 ms (exit 0, stderr 0 bytes)
1346.689 ms (exit 0, stderr 0 bytes)
1323.372 ms (exit 0, stderr 0 bytes)
1463.503 ms (exit 0, stderr 0 bytes)
```

The aggregate measurements and source identity are in [the JSON artifact](artifacts/CLINTON-PDF-TEXT-SPEED-04-20261212.json). Output was discarded to `/dev/null`; extracted document text was not saved.

## Qwen/GPU status

Qwen inference was **not run**. The configured demo runner requires a private prompt directory at `/tmp/clinton-qwen-demo-20261128`, which is absent. The local Ollama endpoint is inaccessible in this environment (`socket: operation not permitted`), and `nvidia-smi` is not installed. No GPU inference or GPU speed claim is made. A fresh search found no Clinton mailbox case/database in the searched home, `/tmp`, `/mnt`, or `/media` paths, and no CIFS/NFS mount was listed. The mailbox processing measurement therefore remains blocked.

This measures Poppler text extraction only, including process startup and local filesystem effects. It does not measure OCR, TRANS, notebook ingestion/graphing, Qwen inference, GPU throughput, or review time.
