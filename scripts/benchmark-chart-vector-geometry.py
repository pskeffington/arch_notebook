#!/usr/bin/env python3
"""Run reproducible CPU-only chart geometry measurements on synthetic cases."""

from __future__ import annotations

import argparse
import hashlib
import json
import platform
import subprocess
import tempfile
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]


def run_checked_step(label: str, command: list[str]) -> subprocess.CompletedProcess[str]:
    completed = subprocess.run(command, check=False, capture_output=True, text=True)
    if completed.returncode != 0:
        detail = (completed.stderr or completed.stdout or "").strip()
        if not detail:
            detail = "no stdout or stderr was produced"
        raise RuntimeError(f"{label} failed with exit {completed.returncode}: {detail}")
    return completed


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True, help="built arch-notebook executable")
    parser.add_argument("--output", type=Path, required=True, help="JSON report path")
    parser.add_argument("--iterations", type=int, default=7)
    parser.add_argument("--sizes", type=int, nargs="+", default=[100, 1_000, 10_000])
    parser.add_argument(
        "--temp-dir",
        type=Path,
        default=None,
        help="parent directory for temporary fixtures (defaults to the system temporary directory)",
    )
    parser.add_argument("--pan", type=float, nargs=2, default=(0.0, 0.0), metavar=("X", "Y"))
    parser.add_argument("--zoom", type=float, default=None)
    parser.add_argument(
        "--families",
        nargs="+",
        choices=("sparse", "hub", "disconnected", "dense"),
        default=["sparse", "hub", "disconnected", "dense"],
    )
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    if not binary.is_file():
        parser.error(f"not a file: {binary}")
    binary_sha256 = hashlib.sha256(binary.read_bytes()).hexdigest()
    if args.iterations < 5:
        parser.error("--iterations must be at least 5")
    if any(size < 10 or size > 10_000 for size in args.sizes):
        parser.error("sizes must be between 10 and 10,000")

    if args.temp_dir is not None:
        args.temp_dir.mkdir(parents=True, exist_ok=True)

    results = []
    with tempfile.TemporaryDirectory(
        prefix="arch-notebook-vector-bench-",
        dir=args.temp_dir,
    ) as temporary:
        temp = Path(temporary)
        for family in args.families:
            for size in args.sizes:
                fixture = temp / f"{family}-{size}.json"
                try:
                    run_checked_step(
                        f"generate {family} {size}-entity fixture",
                        [
                            "python3",
                            str(ROOT / "scripts/generate-chart-fixtures.py"),
                            "--family",
                            family,
                            "--nodes",
                            str(size),
                            "--output",
                            str(fixture),
                        ],
                    )
                    if args.zoom is not None or args.pan != (0.0, 0.0):
                        case = json.loads(fixture.read_text(encoding="utf-8"))
                        if args.zoom is not None:
                            case["active_chart_zoom"] = args.zoom
                        case["active_chart_pan"] = list(args.pan)
                        fixture.write_text(
                            json.dumps(case, ensure_ascii=False, indent=2) + "\n",
                            encoding="utf-8",
                        )
                    completed = run_checked_step(
                        f"benchmark {family} {size}-entity fixture",
                        [
                            str(binary),
                            "--benchmark-chart-vectors",
                            str(fixture),
                            "--iterations",
                            str(args.iterations),
                        ],
                    )
                    report = json.loads(completed.stdout)
                    report["fixture_family"] = family
                    results.append(report)
                finally:
                    fixture.unlink(missing_ok=True)

    output = {
        "schema_version": 1,
        "benchmark_suite": "arch_notebook_chart_vector_cpu_geometry",
        "host": {"platform": platform.platform(), "machine": platform.machine()},
        "binary": str(binary),
        "binary_sha256": binary_sha256,
        "results": results,
        "view_transform": {"zoom": args.zoom, "pan": list(args.pan)},
        "limitations": [
            "Synthetic fictional graph fixtures only.",
            "Measures CPU geometry preparation and nearest-link hit testing; viewport cull counts estimate records omitted from link paint submission.",
            "Does not measure painting, text shaping, GPU work, compositor or presentation latency, or FPS.",
            "Timing values are host-specific and are not universal performance targets.",
        ],
    }
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(output, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"output": str(args.output.resolve()), "cases": len(results)}))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
