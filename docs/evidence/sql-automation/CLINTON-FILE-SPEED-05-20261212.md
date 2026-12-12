# Clinton file speed check, run 05 — 2026-12-12

## Result

**PASS — available Clinton-related PDF text extraction and notebook large-case UI baseline. BLOCKED — 7,000-email mailbox load and Qwen/GPU processing.** The available source PDF is the 2018 DOJ OIG investigative report, not the 7,000-email release. Its five fresh `pdftotext` runs completed with exit code 0 and empty stderr in **1,288.602–1,637.320 ms**, median **1,393.635 ms**. The full mailbox corpus and its previously prepared private Qwen prompt are not available in this session.

## Source and extraction command

- Path: `/home/sysadmin/TRANSCRIBE-QA/political-email-cases-2026-11-28/clinton-email-server-doj-oig-2018.pdf`
- Size: 8,681,862 bytes; 568 pages
- SHA-256: `b8a52e6077e1a31b28890b3e73a575c7c28e4eba1276c657c13d324bfa414501`
- Command: `pdftotext -layout -enc UTF-8 <source.pdf> /dev/null`
- Measurement: Python `time.perf_counter_ns()` around each subprocess, including startup. Extracted text was discarded.

```text
1288.602 ms (exit 0, stderr 0 bytes)
1637.320 ms (exit 0, stderr 0 bytes)
1463.006 ms (exit 0, stderr 0 bytes)
1321.320 ms (exit 0, stderr 0 bytes)
1393.635 ms (exit 0, stderr 0 bytes)
```

This is PDF text-extraction throughput only; it is not Arch Notebook ingestion, graph analysis, Qwen inference, or GPU throughput.

## Notebook large-case UI baseline

Command:

```sh
CARGO_TARGET_DIR=/tmp/arch-notebook-target cargo test --release --locked --offline \
  file_menu_opens_and_renders_100k_entity_1m_link_case -- --ignored --nocapture
```

**Exit code: 0.** This opt-in test uses a generated synthetic case, not Clinton data. It serialized 100,000 entities and 1,000,000 links to 455,593,839 bytes (SHA-256 `e5a0b8f51a96d3ba83f82a68373ef75991d6417c9d7d09d66e1e03a7bb63ba97`), opened through File → Open, and completed the first render. Results: load **2,185 ms**, 418 loading UI frames, maximum loading-frame duration **770,906 ns**, first canvas frame **3,024,873 ns**, and first complete frame **5,356,756 ns**. This validates loader/render responsiveness for the synthetic stress fixture only.

## Scope limits and follow-up

- The 7,121-page Clinton release PDF, its Arch Notebook case/database, and the private Qwen prompt directory are not present at the expected local/share paths in this session.
- The available CLI accepts saved JSON cases; it has no PDF text-ingestion command. TRANSCRIBE/Eagle-Eye PDF extraction and mailbox parsing are separate pipeline stages.
- Qwen inference was not attempted because the private prompt input is missing. No GPU inference or semantic-analysis claim is made.
- The historical 34.1 ms graph-frame result is from a synthetic topology test and is not a Clinton-file processing time.

The original source PDF was read only. The 455.6 MB synthetic case was created in the test's temporary directory and cleaned by its fixture guard. No document text or email content was added to Git.
