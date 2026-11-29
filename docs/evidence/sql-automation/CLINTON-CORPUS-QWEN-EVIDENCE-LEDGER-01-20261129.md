# Clinton corpus and Qwen evidence ledger reconciliation — 2026-11-29

## Handoff

- **Task / owner:** Validate the current Clinton corpus processing result and reconcile Qwen evidence without conflating separate datasets; implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Product source:** `d4fcd553ac753b45df2bf34934328c2a6ea40b83`.
- **Current release binary SHA-256:** `bf3ecc1128778b98727cf6d7af32d2e3ee834bf661d40d89c0e0f38a87712efb`.
- **Data boundary:** The current corpus acceptance reads the retained PDF, case, and SQLite source; it writes only an aggregate report and temporary default-redacted packet. No row-level values or model text are included here.

**Current-source refresh (2026-11-29):** The same binary hash was rebuilt and revalidated from repository commit `b9146d77fb4baa5ca75d3608f2a40431049a44e3`. Read-only SQL replay, aggregate topology counts, redacted packet checks, and source immutability all remain **PASS** with the counts below. The refreshed aggregate report is [`CLINTON-CORPUS-QA-AEF-20261129.json`](CLINTON-CORPUS-QA-AEF-20261129.json), SHA-256 `97254460392c346e3c199dc67204e1ce153bdbeb48e5d5ae9af92053e57bc83d`. It explicitly reports `qwen_analysis: NOT RUN` and `human_content_review: NOT RUN`; it is not a new Qwen content result.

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

Aggregate JSON: [`CLINTON-CORPUS-QA-D4-20261129.json`](CLINTON-CORPUS-QA-D4-20261129.json), SHA-256 `97254460392c346e3c199dc67204e1ce153bdbeb48e5d5ae9af92053e57bc83d`. The refreshed combined machine-readable [Clinton/Qwen evidence ledger](artifacts/CLINTON-CORPUS-QWEN-EVIDENCE-LEDGER-01-20261129.json) has SHA-256 `62d69f4e3ed0227e463957ca24b88f821a2e17ff66e460e961a6f876d233d8d7` and now points to product source `b9146d77fb4baa5ca75d3608f2a40431049a44e3`. Both contain aggregate counts, artifact digests, and gate outcomes only.

## Qwen evidence reconciliation

The repository contains three distinct Qwen evidence scopes. They must not be summarized as one successful Clinton email-content run.

1. **Clinton aggregate-only structural review — PASS, bounded.** The prior local Qwen 3.5 9B response reviewed aggregate extraction metrics only (606-byte response, 180-token cap). The prompt/output digests are recorded in [CLINTON-QWEN-STRUCTURAL-01](CLINTON-QWEN-STRUCTURAL-01-20261128.md). Numeric totals were repeated correctly; one causal explanation for human-review flags was unsupported and is explicitly excluded. This was not message-content analysis.
2. **Clinton PDF text-content demo — BLOCKED / no accepted result.** Ten stratified PDF pages were prepared (17,277 extracted characters), but the GPU device was unavailable to the inference context. The initial CPU attempt was interrupted and produced invalid JSON with no page records. The current acceptance report still says `qwen_analysis: NOT RUN`; no validated Qwen content result is established. See [GPU demo evidence](../deployment/CLINTON-QWEN-GPU-DEMO-LAUNCHER-01-linux.md) and [content-demo gate](CLINTON-QWEN-CONTENT-DEMO-GPU-01-20261128.md).
3. **Separate ten-document NARA Qwen batch — PARTIAL PASS, not Clinton.** The checked ledger has 10 completed, review-required outputs; 9 valid JSON responses; 5 quote-traceable candidates; 4 quote-mismatch failures; and 1 truncated JSON failure. The five eligible candidate source hashes and record counts reconcile to the validation ledger. These are ten public NARA case letters, not Clinton corpus messages. Semantic and human review remain unestablished; original Ollama invocation metadata is incomplete. See [Qwen/Ollama batch ledger](../OLLAMA-DOCS-01-political-records-20261128.md).

This reconciliation independently checked the committed ten-document ledger against its candidate JSONL: ten unique case IDs; all outputs marked complete and review-required; 9/10 valid JSON; five quote-check passes; all five candidate source hashes match; all five candidates remain review-required. Artifact hashes match the previously recorded values. This check validates ledger consistency and string traceability, not claim entailment or factual accuracy.

At this execution, `/dev/dri` and `/dev/kfd` are absent and `llama-completion` is not on `PATH`; no new Qwen inference was attempted. A GPU-backed Clinton content run remains **BLOCKED** pending a host context that exposes a supported GPU backend. Do not interpret host-wide GPU monitor activity as model-offload evidence.

## Commands and evidence

- `TMPDIR=/home/sysadmin/.cache/arch-notebook-build-tmp CARGO_TARGET_DIR=/home/sysadmin/.cache/arch-notebook-qa-target cargo build --release --locked --offline` — exit 0; source `d4fcd55`.
- `/home/sysadmin/.cache/arch-notebook-qa-target/release/arch-notebook --version --json` — exit 0; version `0.1.0`.
- `python3 scripts/test-clinton-corpus-acceptance.py --binary /home/sysadmin/.cache/arch-notebook-qa-target/release/arch-notebook --pdf /home/sysadmin/Research.Databases/TRANSCRIBE/hillary-clinton-emails-august-31-release.pdf --case /home/sysadmin/Research.Databases/TRANSCRIBE/clinton-emails-arch-notebook.case.json --database /home/sysadmin/Research.Databases/TRANSCRIBE/clinton-email-analysis.sqlite --report /tmp/CLINTON-CORPUS-QA-D4-20261129.json` — exit 0.
- Read-only Python consistency check over `political-records-qa/artifacts/qwen-validation.json` and `qwen-reviewed-candidates.jsonl` — exit 0; result summarized above.
- `/dev/dri` and `/dev/kfd` visibility check — both absent; no new inference attempted.

**Overall:** Clinton saved-SQL and redacted topology processing **PASS**. Qwen ledger consistency **PASS** for the separate ten-document NARA batch. Clinton Qwen PDF content inference **BLOCKED**; PDF completeness, semantic accuracy, and human approval remain open.
