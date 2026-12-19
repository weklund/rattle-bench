#!/usr/bin/env python3
"""Correctness and protocol gates. Must fail on a deliberately bad record."""

from __future__ import annotations

import json
import sys
from pathlib import Path


GATES = {
    "outputs_correct": {"direction": "equal", "threshold": 0},
    "repeats_headline": {"direction": "at_least", "threshold": 10},
    "corpus_hashes": {"direction": "equal", "threshold": 0},
}


def evaluate(record: dict) -> dict:
    failures = []
    mismatches = int(record.get("mismatches", 0))
    if mismatches != 0:
        failures.append({"gate": "outputs_correct", "value": mismatches, "threshold": 0})
    repeats = int(record.get("repeats", 0))
    if repeats < 10:
        failures.append({"gate": "repeats_headline", "value": repeats, "threshold": 10})
    hash_failures = int(record.get("hash_failures", 0))
    if hash_failures != 0:
        failures.append({"gate": "corpus_hashes", "value": hash_failures, "threshold": 0})
    ratio = record.get("zlib_ratio_vs_published")
    if ratio is not None and abs(float(ratio) - 1.0) * 100.0 > 10.0:
        failures.append(
            {
                "gate": "zlib_reproduction_tolerance",
                "value": abs(float(ratio) - 1.0) * 100.0,
                "threshold": 10,
            }
        )
    return {"ok": not failures, "failures": failures, "record": record}


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: check_gates.py RECORD.json")
    record = json.loads(Path(sys.argv[1]).read_text())
    result = evaluate(record)
    print(json.dumps(result, indent=2))
    raise SystemExit(0 if result["ok"] else 1)


if __name__ == "__main__":
    main()
