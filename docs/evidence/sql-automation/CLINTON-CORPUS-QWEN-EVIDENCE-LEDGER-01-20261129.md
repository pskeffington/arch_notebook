# Clinton corpus and Qwen evidence ledger reconciliation — 2026-11-29

## Handoff

- **Task / owner:** Validate the current Clinton corpus processing result and reconcile Qwen evidence without conflating separate datasets; implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Product source (current branch):** `232484aca497c80fc2c1dd09750aef3dccd1532a`.
- **Current release binary SHA-256:** `b183d83fba7aed86e1ec132518a09bc03b2b7cc859b2ae030f968cb5e6586376`.
- **Data boundary:** The current corpus acceptance reads the retained PDF, case, and SQLite source; it writes only an aggregate report and temporary default-redacted packet. No row-level values or model text are included here.

**Current-branch acceptance refresh (2026-11-29):** The read-only Clinton acceptance harness was rerun against release binary `b183d83f…` built from current branch commit `232484aca497c80fc2c1dd09750aef3dccd1532a`. SQL preflight/replay, aggregate topology, default-redacted packet bounds, and input immutability all **PASS**. The aggregate-only report is [`CLINTON-CORPUS-QA-232484A-20261129.json`](CLINTON-CORPUS-QA-232484A-20261129.json), SHA-256 `9176aba51fd55d87eb29bd526fbaa28b7e15d3e5e0ede0b6dff3098e5c9832db`. It records `qwen_analysis: NOT RUN` and `human_content_review: NOT RUN`; it is not a new Qwen content result.

## Clinton corpus processing

**Result: PASS, bounded SQL and redacted graph acceptance.** The current optimized binary replayed the saved SQL run read-only and generated the default-redacted analysis packet.

| Gate | Result | Evidence |
| --- | --- | --- |
| Query-only saved-job preflight | PASS | 1 passed, 0 failed; exit 0; `saved=false`. |
| Saved-run replay | PASS | 6,173 relationship rows; 0 skipped; 0 added, removed, or changed-record deltas; exit 0; `saved=false`. |
| Redacted graph packet | PASS | 2,813 entities, 6,173 records, 643 communities, 945 cross-community contact rows, 291 proxy candidates; all 2,813 entity centers rendered; no labels outside the SVG viewport. |
| Source immutability | PASS | PDF, case, and SQLite SHA-256 values match the retained corpus ledger and were unchanged after the run. |
| PDF extraction completeness | NOT ESTABLISHED | This run validates saved SQL snapshots and graph export. It does not re-extract or validate all 7,121 PDF pages. |
| Human content review | NOT RUN | No human review was part of this run. |

The refreshed combined machine-readable [Clinton/Qwen evidence ledger](artifacts/CLINTON-CORPUS-QWEN-EVIDENCE-LEDGER-01-20261129.json) has SHA-256 `09e882e0a4ce5f92e350c837daeda9aa915ad9f78578fce90e38900b3823b1b1` and points to product source `232484aca497c80fc2c1dd09750aef3dccd1532a` and release binary `b183d83f…`. The report and ledger contain aggregate counts, artifact digests, and gate outcomes only.

## Qwen evidence reconciliation

The repository contains three distinct Qwen evidence scopes. They must not be summarized as one successful Clinton email-content run.

1. **Clinton aggregate-only structural review — PASS, bounded.** The prior local Qwen 3.5 9B response reviewed aggregate extraction metrics only (606-byte response, 180-token cap). The prompt/output digests are recorded in [CLINTON-QWEN-STRUCTURAL-01](CLINTON-QWEN-STRUCTURAL-01-20261128.md). Numeric totals were repeated correctly; one causal explanation for human-review flags was unsupported and is explicitly excluded. This was not message-content analysis.
2. **Clinton PDF text-content demo — BLOCKED / no accepted result.** Ten stratified PDF pages were prepared (17,277 extracted characters), but the GPU device was unavailable to the inference context. The initial CPU attempt was interrupted and produced invalid JSON with no page records. The current acceptance report still says `qwen_analysis: NOT RUN`; no validated Qwen content result is established. See [GPU demo evidence](../deployment/CLINTON-QWEN-GPU-DEMO-LAUNCHER-01-linux.md) and [content-demo gate](CLINTON-QWEN-CONTENT-DEMO-GPU-01-20261128.md).
3. **Separate ten-document NARA Qwen batch — PARTIAL PASS, not Clinton.** The checked ledger has 10 completed, review-required outputs; 9 valid JSON responses; 5 quote-traceable candidates; 4 quote-mismatch failures; and 1 truncated JSON failure. The five eligible candidate source hashes and record counts reconcile to the validation ledger. These are ten public NARA case letters, not Clinton corpus messages. Semantic and human review remain unestablished; original Ollama invocation metadata is incomplete. See [Qwen/Ollama batch ledger](../OLLAMA-DOCS-01-political-records-20261128.md).

This reconciliation independently checked the committed ten-document ledger against its candidate JSONL: ten unique case IDs; all outputs marked complete and review-required; 9/10 valid JSON; five quote-check passes; all five candidate source hashes match; all five candidates remain review-required. Artifact hashes match the previously recorded values. This check validates ledger consistency and string traceability, not claim entailment or factual accuracy.

At this recheck, `/dev/dri` and `/dev/kfd` are absent. Ollama client `0.40.18` is installed, but its probe of `127.0.0.1:11434` is blocked by the session socket-permission boundary; no local inference server or supported GPU backend was available, and no new Qwen inference was attempted. Clinton content inference remains **BLOCKED**. Do not interpret host-wide GPU monitor activity as model-offload evidence.

## Commands and evidence

- `TMPDIR=/home/sysadmin/.cache/arch-notebook-build-tmp CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo build --release --locked --offline` — exit 0; current source `232484a`; binary SHA-256 `b183d83fba7aed86e1ec132518a09bc03b2b7cc859b2ae030f968cb5e6586376`.
- `/home/sysadmin/.cache/arch-notebook-qa-target/release/arch-notebook --version --json` — exit 0; version `0.1.0`.
- `python3 scripts/test-clinton-corpus-acceptance.py --binary /home/sysadmin/.cache/arch-notebook-qa-target/release/arch-notebook --pdf /home/sysadmin/Research.Databases/TRANSCRIBE/hillary-clinton-emails-august-31-release.pdf --case /home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json --database /home/sysadmin/Research.Databases/TRANSCRIBE/clinton-email-analysis.sqlite --report /home/sysadmin/.cache/CLINTON-CORPUS-QA-current-232484a.json` — exit 0; aggregate report committed as [`CLINTON-CORPUS-QA-232484A-20261129.json`](CLINTON-CORPUS-QA-232484A-20261129.json), SHA-256 `9176aba51fd55d87eb29bd526fbaa28b7e15d3e5e0ede0b6dff3098e5c9832db`.
- Read-only Python consistency check over `political-records-qa/artifacts/qwen-validation.json` and `qwen-reviewed-candidates.jsonl` — exit 0; result summarized above.
- `/dev/dri` and `/dev/kfd` visibility check — both absent. `/home/sysadmin/.local/bin/ollama ps` and `ollama list` — client reports no running instance; connection to local API is denied by the session socket-permission boundary. No inference attempted.

**Overall:** Clinton saved-SQL and redacted topology processing **PASS**. Qwen ledger consistency **PASS** for the separate ten-document NARA batch. Clinton Qwen PDF content inference **BLOCKED**; PDF completeness, semantic accuracy, and human approval remain open.
