#!/usr/bin/env python3
"""Check consistency of the committed Clinton corpus/Qwen evidence ledger."""

from __future__ import annotations

import hashlib
import json
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
REPORT_PATH = ROOT / "docs/evidence/sql-automation/CLINTON-CORPUS-QA-232484A-20261129.json"
LEDGER_PATH = ROOT / "docs/evidence/sql-automation/artifacts/CLINTON-CORPUS-QWEN-EVIDENCE-LEDGER-01-20261129.json"


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def require(condition: bool, message: str) -> None:
    if not condition:
        raise SystemExit(f"FAIL: {message}")


def main() -> int:
    report = json.loads(REPORT_PATH.read_text(encoding="utf-8"))
    ledger = json.loads(LEDGER_PATH.read_text(encoding="utf-8"))
    processing = ledger["clinton_corpus_processing"]
    structural = ledger["clinton_qwen_structural_review"]
    content = ledger["clinton_qwen_pdf_content_demo"]
    nara = ledger["separate_nara_ten_document_qwen_batch"]
    current = ledger["current_source_refresh"]

    report_hash = sha256(REPORT_PATH)
    require(report["result"] == "PASS", "Clinton acceptance report is not PASS")
    require(
        processing["status"] == "PASS_BOUNDED",
        "ledger does not record bounded Clinton processing pass",
    )
    require(
        report_hash == processing["acceptance_report_sha256"] == current["acceptance_report_sha256"],
        "acceptance report digest does not match both ledger references",
    )
    require(
        report["binary_sha256"] == ledger["release_binary_sha256"] == current["binary_sha256"],
        "release binary digests disagree",
    )
    require(report["case_sha256"] == processing["case_sha256"], "case digests disagree")
    require(report["database_sha256"] == processing["sqlite_sha256"], "database digests disagree")
    require(report["pdf_sha256"] == processing["pdf_sha256"], "PDF digests disagree")
    require(report["qwen_analysis"].startswith("NOT RUN"), "acceptance report overstates Qwen work")
    require(report["human_content_review"].startswith("NOT RUN"), "acceptance report overstates human review")

    require(
        structural["status"] == "PASS_BOUNDED_AGGREGATES_ONLY"
        and structural["semantic_email_review"] == "NOT_ESTABLISHED",
        "aggregate-only Qwen scope is mislabeled",
    )
    require(
        content["status"] == "BLOCKED_GPU_UNAVAILABLE"
        and not content["accepted_qwen_content_result"]
        and not content["new_inference_attempted"],
        "Clinton PDF content inference status is inconsistent",
    )
    require(
        nara["status"] == "PARTIAL_PASS_REVIEW_REQUIRED"
        and nara["documents"] == 10,
        "separate NARA batch scope/status is inconsistent",
    )
    require(
        ledger["product_source_commit"] == current["source_commit"],
        "product source commit does not match the current-source refresh",
    )

    print("PASS: Clinton saved-SQL and redacted topology evidence is PASS_BOUNDED; report and ledger digests/inputs agree.")
    print("PASS: Clinton aggregate-only Qwen review is bounded; semantic email review is NOT ESTABLISHED.")
    print("BLOCKED: Clinton PDF content Qwen result is not accepted; GPU was unavailable and no new inference ran.")
    print("PASS: separate ten-document NARA batch is PARTIAL_PASS_REVIEW_REQUIRED and remains distinct from Clinton.")
    print(f"acceptance_report_sha256={report_hash}")
    print(f"evidence_ledger_sha256={sha256(LEDGER_PATH)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
