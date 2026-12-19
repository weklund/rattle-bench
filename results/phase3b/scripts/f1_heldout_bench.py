#!/usr/bin/env python3
"""Experiment F1: held-out warm encode and common-stream decode."""

from __future__ import annotations

import csv
import hashlib
import json
import subprocess
import time
from pathlib import Path

from stats import geomean, summarize

ROOT = Path("/workspace/results/phase3b")
CORPUS = Path("/tmp/phase3b-heldout")
WORK = Path("/tmp/phase3b-zlib")
BIN = Path("/tmp/phase3b-bin")
WARMUP = 2
SAMPLES = 10
LEVEL = 6
PIN = ["taskset", "-c", "0"]

CODECS = {
    "rattle-assembly-proved": Path("/tmp/phase3a-bin/rattle-assembly-proved"),
    "rattle-faster": Path("/tmp/phase3a-bin/rattle-faster"),
    "libdeflate-gcc": Path("/tmp/phase3a-bin/libdeflate-gcc"),
    "libdeflate-clang": Path("/tmp/phase3a-bin/libdeflate-clang"),
    "libdeflate-gcc-pgo": BIN / "libdeflate-gcc-pgo",
    "libdeflate-clang-pgo": BIN / "libdeflate-clang-pgo",
    "zlib-rs": Path("/tmp/phase3a-bin/zlib-rs"),
    "zlib-rs-pgo": BIN / "zlib-rs-pgo",
}


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def run_driver(codec: str, task: str, paths: list[Path], stdout_dir: Path) -> list[dict]:
    stdout_dir.mkdir(parents=True, exist_ok=True)
    args = PIN + [str(CODECS[codec]), task, str(LEVEL)]
    for path in paths:
        args.extend([str(path.stat().st_size), str(path)])
    proc = subprocess.run(args, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if proc.returncode != 0:
        raise RuntimeError(f"{codec} {task} failed: {proc.stderr.decode(errors='replace')}")
    lines = [ln for ln in proc.stderr.decode().splitlines() if ln.strip()]
    if len(lines) != len(paths):
        raise RuntimeError(f"{codec} {task}: expected {len(paths)} lines, got {lines!r}")
    blob = proc.stdout
    offset = 0
    rows = []
    for path, line in zip(paths, lines):
        nanos_s, length_s = line.split()
        length = int(length_s)
        chunk = blob[offset : offset + length]
        if len(chunk) != length:
            raise RuntimeError(f"{codec} truncated output for {path.name}")
        offset += length
        out = stdout_dir / path.name
        out.write_bytes(chunk)
        rows.append(
            {
                "file": path.name,
                "ns": int(nanos_s),
                "input_bytes": path.stat().st_size,
                "output_bytes": length,
                "output_path": str(out),
            }
        )
    if offset != len(blob):
        raise RuntimeError(f"{codec} leftover stdout")
    return rows


def main() -> None:
    WORK.mkdir(parents=True, exist_ok=True)
    inputs = sorted(p for p in CORPUS.iterdir() if p.is_file())
    manifest = json.loads((ROOT / "raw/heldout-manifest.json").read_text())
    hash_failures = 0
    for entry in manifest["entries"]:
        if sha256(CORPUS / entry["name"]) != entry["sha256"]:
            hash_failures += 1
    if hash_failures:
        raise RuntimeError(f"corpus hash failures: {hash_failures}")

    # Freeze one compressed stream per file from non-PGO libdeflate-gcc, and round-trip every codec.
    common_dir = WORK / "common"
    common_rows = run_driver("libdeflate-gcc", "compress-zlib", inputs, common_dir)
    common = {row["file"]: Path(row["output_path"]) for row in common_rows}
    mismatches = 0
    compressed_bytes = {}
    for codec in CODECS:
        zdir = WORK / "own" / codec
        rows = run_driver(codec, "compress-zlib", inputs, zdir)
        compressed_bytes[codec] = sum(row["output_bytes"] for row in rows)
        for src, row in zip(inputs, rows):
            decoded = run_driver(codec, "decompress-zlib", [Path(row["output_path"])], WORK / "roundtrip" / codec / src.name)
            if sha256(Path(decoded[0]["output_path"])) != sha256(src):
                mismatches += 1
        for src in inputs:
            decoded = run_driver(codec, "decompress-zlib", [common[src.name]], WORK / "common-roundtrip" / codec / src.name)
            if sha256(Path(decoded[0]["output_path"])) != sha256(src):
                mismatches += 1
    if mismatches:
        raise RuntimeError(f"roundtrip mismatches: {mismatches}")

    all_rows = []
    summary = {}
    for codec in CODECS:
        summary[codec] = {}
        for task, paths, originals in (
            ("compress-zlib", inputs, {p.name: p for p in inputs}),
            ("decompress-zlib", [common[p.name] for p in inputs], {p.name: p for p in inputs}),
        ):
            for i in range(WARMUP):
                run_driver(codec, task, paths, WORK / "scratch" / codec / f"{task}-w{i}")
            kept = {p.name: [] for p in inputs}
            for i in range(SAMPLES):
                measured = run_driver(codec, task, paths, WORK / "scratch" / codec / f"{task}-s{i}")
                for item, src in zip(measured, inputs):
                    if task.startswith("decompress"):
                        if sha256(Path(item["output_path"])) != sha256(src):
                            raise RuntimeError(f"{codec} decode mismatch {src.name}")
                        uncompressed = src.stat().st_size
                        file_name = src.name
                    else:
                        uncompressed = item["input_bytes"]
                        file_name = item["file"]
                    mib_s = (uncompressed / (1024 * 1024)) / (item["ns"] / 1e9)
                    kept[file_name].append(mib_s)
                    all_rows.append(
                        {
                            "codec": codec,
                            "task": task,
                            "file": file_name,
                            "repeat": i,
                            "ns": item["ns"],
                            "mib_s": mib_s,
                            "output_bytes": item["output_bytes"],
                        }
                    )
            file_medians = []
            files = {}
            for name, vals in kept.items():
                files[name] = summarize(vals)
                file_medians.append(files[name]["median"])
            summary[codec][task] = {
                "geomean_of_file_medians_mib_s": geomean(file_medians),
                "files": files,
            }
        print(codec, {k: round(v["geomean_of_file_medians_mib_s"], 2) for k, v in summary[codec].items()}, flush=True)

    payload = {
        "meta": {
            "utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
            "level": LEVEL,
            "warmup": WARMUP,
            "samples": SAMPLES,
            "repeats": SAMPLES,
            "mismatches": mismatches,
            "hash_failures": hash_failures,
            "pin": "taskset -c 0",
            "mode": "warm whole-file encode and common-stream decode",
            "common_stream": "libdeflate-gcc",
            "corpus_bytes": manifest["bytes"],
            "corpus_files": manifest["files"],
            "codecs": {k: {"path": str(v), "sha256": sha256(v)} for k, v in CODECS.items()},
            "compressed_bytes": compressed_bytes,
            "loadavg_end": Path("/proc/loadavg").read_text().strip(),
        },
        "summary": summary,
    }
    with (ROOT / "raw/experiment-f1.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(all_rows[0].keys()))
        writer.writeheader()
        writer.writerows(all_rows)
    (ROOT / "raw/experiment-f1.json").write_text(json.dumps(payload, indent=2) + "\n")
    print("wrote f1")


if __name__ == "__main__":
    main()
