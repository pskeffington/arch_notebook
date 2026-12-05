#!/usr/bin/env python3
"""Generate fictional 10k-entity/100k-record date timeline benchmark cases."""

from __future__ import annotations

import argparse
import hashlib
import json
import uuid
from datetime import date, timedelta
from pathlib import Path


def generate(mode: str, destination: Path, include_theme_line: bool) -> tuple[str, int]:
    fixture_path = Path(__file__).resolve().parents[1] / "fixtures/chart/correctness.case.json"
    source = json.loads(fixture_path.read_text(encoding="utf-8"))
    entity_template = source["entities"][0]
    link_template = source["links"][0]

    entities = []
    for index in range(10_000):
        entity = json.loads(json.dumps(entity_template))
        entity["id"] = str(
            uuid.uuid5(uuid.NAMESPACE_URL, f"arch-notebook-dated-scale-entity-{index}")
        )
        entity["name"] = f"Synthetic entity {index:05d}"
        entity["kind"] = "PERSON"
        entity["attributes"] = [["fixture_index", str(index)]]
        if include_theme_line and index == 0:
            entity["representation"] = "theme_line"
        entity["x"] = (index % 100) / 99
        entity["y"] = (index // 100) / 99
        entities.append(entity)

    links = []
    first_day = date(2020, 1, 1)
    for index in range(100_000):
        source_index = index % 10_000
        target_index = (source_index + 1 + (index // 10_000) % 97) % 10_000
        link = json.loads(json.dumps(link_template))
        link["from"] = entities[source_index]["id"]
        link["to"] = entities[target_index]["id"]
        link["connection_id"] = f"scale-record-{index:06d}"
        link["label"] = "CONTACTS"
        link["date"] = (first_day + timedelta(days=index % 2192)).isoformat()
        link["notes"] = "Generated fictional scale record."
        link["source_notes"] = "Synthetic benchmark fixture."
        link["source_reference"] = f"SYNTH-{index:06d}"
        link["ingest_source"] = "synthetic-source"
        link["attributes"] = [["fixture_record", str(index)]]
        if mode == "undated":
            link["date"] = ""
        links.append(link)

    case = dict(source)
    title_mode = f"{mode.upper()} WITH THEME LINE" if include_theme_line else mode.upper()
    case["title"] = f"SYNTHETIC 10K/100K {title_mode} CHART"
    case["description"] = "Fictional scale-only rendering benchmark; no operational or personal data."
    case["entities"] = entities
    case["links"] = links
    case["labels"] = []
    serialized = json.dumps(case, separators=(",", ":")) + "\n"
    destination.parent.mkdir(parents=True, exist_ok=True)
    destination.write_text(serialized, encoding="utf-8")
    return hashlib.sha256(serialized.encode("utf-8")).hexdigest(), len(serialized)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mode", choices=("dated", "undated"), required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--include-theme-line", action="store_true")
    args = parser.parse_args()
    digest, byte_count = generate(args.mode, args.output, args.include_theme_line)
    print(
        f"{args.mode}: {args.output} {byte_count} bytes "
        f"sha256={digest} entities=10000 links=100000"
    )


if __name__ == "__main__":
    main()
