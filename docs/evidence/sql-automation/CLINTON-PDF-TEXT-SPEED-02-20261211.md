# Clinton DOJ OIG PDF text-extraction speed repeat — 2026-12-11

## Result

**PASS — available Clinton-related PDF text extraction. BLOCKED — Clinton mailbox processing speed.** The available source, `clinton-email-server-doj-oig-2018.pdf`, completed five `pdftotext` runs with exit code 0 and no stderr. End-to-end times were **1,216.032–1,391.688 ms**, with a **1,346.007 ms median**. A complete output extraction also returned exit code 0 and reproduced 1,772,280 UTF-8 text bytes and 568 page boundaries.

This is the 2018 DOJ Office of the Inspector General investigative report, not the 7,000-email mailbox export. Its SHA-256 is `b8a52e6077e1a31b28890b3e73a575c7c28e4eba1276c657c13d324bfa414501`. The earlier 34.116 ms measurement was a synthetic 100k-entity/1m-link graph frame; it is not a Clinton-file speed result.

## Reproduction

```sh
pdftotext -layout -enc UTF-8 clinton-email-server-doj-oig-2018.pdf /dev/null
```

Five subprocess timings, measured with Python `time.perf_counter_ns()`:

```text
1391.688 ms (exit 0)
1390.545 ms (exit 0)
1216.032 ms (exit 0)
1245.991 ms (exit 0)
1346.007 ms (exit 0)
```

The complete extraction took 1,361.931 ms in the same run and matched the existing full-output digest `e36d7b98015f4be5ec7ba923e376f2a4cc77a91451974de1b5c47145ada9a41d`. Temporary extracted text was removed. Machine-readable measurements are in [CLINTON-PDF-TEXT-SPEED-02-20261211.json](artifacts/CLINTON-PDF-TEXT-SPEED-02-20261211.json).

## Limits and next step

This measures Poppler PDF text extraction only. It does not measure Arch Notebook case loading or graphing, OCR, TRANS, Qwen, GPU acceleration, or human review. The actual mailbox export/case file was not found in the mounted inputs, so mailbox processing speed is **BLOCKED**. Rerun the intended case benchmark after that corpus is mounted; do not attribute the synthetic 34.116 ms frame result to Clinton data.
