# Clinton and Qwen evidence ledger recheck — 2026-11-30

## Handoff

- **Task / owner:** Reconcile repository Clinton processing and Qwen outcomes against the committed evidence ledger / implementation session.
- **Repository / branch:** `pskeffington/arch_notebook` / `codex/ui-00-chart-nested-conditions`.
- **Source commit:** `eb66f901d2316d90aa3f33263e61a3531d3c8702`.
- **Scope:** Integrity and status consistency of the existing aggregate Clinton acceptance report and Clinton/Qwen machine ledger.
- **Changed paths:** `scripts/verify-clinton-qwen-evidence-ledger.py`, the vector UI async-search evidence, this recheck.

## Results

| Scope | Result | Verified evidence |
| --- | --- | --- |
| Clinton saved-SQL replay and redacted topology | **PASS_BOUNDED** in the recorded run | 6,173 rows, zero skipped rows, zero saved-run deltas; 2,813 entities, 643 communities, 945 cross-community rows, 291 proxy candidates; all entity centers rendered. The report is tied to source `232484aca497c80fc2c1dd09750aef3dccd1532a` and binary SHA-256 `b183d83fba7aed86e1ec132518a09bc03b2b7cc859b2ae030f968cb5e6586376`. |
| Report/ledger integrity | **PASS** | `python3 -B scripts/verify-clinton-qwen-evidence-ledger.py` exited 0; acceptance report SHA-256 `9176aba51fd55d87eb29bd526fbaa28b7e15d3e5e0ede0b6dff3098e5c9832db`; machine ledger SHA-256 `09e882e0a4ce5f92e350c837daeda9aa915ad9f78578fce90e38900b3823b1b1`. Report input hashes and output digest agree with both ledger references. |
| Clinton aggregate-only Qwen structural review | **PASS_BOUNDED_AGGREGATES_ONLY** | Ledger records Qwen 3.5 9B, 606 response bytes, 180-token cap, and one unsupported causal claim that must not be reused. Semantic email review remains **NOT ESTABLISHED**. |
| Clinton PDF text-content Qwen inference | **BLOCKED_GPU_UNAVAILABLE / NOT RUN** | Ledger says no accepted content result, no new inference attempt, unavailable GPU device nodes, and a local-server probe blocked by the session socket boundary. The recorded interrupted CPU attempt produced invalid JSON and no page records. |
| Separate NARA ten-document Qwen batch | **PARTIAL_PASS_REVIEW_REQUIRED** | Ledger keeps it separate from Clinton: 10 completed, 9 valid JSON, 5 quote-trace passes, 4 quote mismatches, 1 truncated response. Semantic review remains unestablished. |

## Recheck boundary

This recheck validates the committed report/ledger digests, matching input hashes, source commit references, and scope labels. It does **not** rerun the source corpus, invoke Qwen, establish PDF extraction completeness, or establish semantic/human review. The corpus PDF, case file, and SQLite source under `~/Research.Databases/TRANSCRIBE` were not visible in this execution environment, so the latest saved-SQL/topology acceptance remains the recorded run from source `232484a`, not a new run from `eb66f90`.

Primary records: [human Clinton/Qwen ledger](CLINTON-CORPUS-QWEN-EVIDENCE-LEDGER-01-20261129.md), [machine ledger](artifacts/CLINTON-CORPUS-QWEN-EVIDENCE-LEDGER-01-20261129.json), [aggregate Clinton report](CLINTON-CORPUS-QA-232484A-20261129.json), and [aggregate-only structural Qwen review](CLINTON-QWEN-STRUCTURAL-01-20261128.md).
