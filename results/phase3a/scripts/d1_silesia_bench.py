#!/usr/bin/env python3
"""Experiment D1: proved rattle-assembly vs Experiment A baselines on Silesia."""

from __future__ import annotations

import csv
import hashlib
import json
import subprocess
import time
from pathlib import Path

from stats import geomean, summarize

ROOT = Path("/workspace/results/phase3a")
CORPUS = Path("/tmp/bench-corpus/silesia")
WORK = Path("/tmp/phase3a-zlib")
BIN = Path("/tmp/phase3a-bin")
WARMUP = 2
SAMPLES = 10
LEVEL = 6
PIN = ["taskset", "-c", "0"]
HASHES = Path("/workspace/results/full-suite/raw/silesia-hashes.json")

CODECS = {
    "rattle-assembly-proved": BIN / "rattle-assembly-proved",
    "rattle-faster": BIN / "rattle-faster",
    "rattle-assembly": BIN / "rattle-assembly",
    "libdeflate-gcc": BIN / "libdeflate-gcc",
    "libdeflate-clang": BIN / "libdeflate-clang",
    "zlib-rs": BIN / "zlib-rs",
}


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def files_in(folder: Path) -> list[Path]:
    return sorted(p for p in folder.iterdir() if p.is_file())


def run_driver(codec: str, task: str, paths: list[Path], stdout_dir: Path) -> list[dict]:
    stdout_dir.mkdir(parents=True, exist_ok=True)
    args = PIN + [str(CODECS[codec]), task, str(LEVEL)]
    for path in paths:
        args.extend([str(path.stat().st_size), str(path)])
    proc = subprocess.run(args, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if proc.returncode != 0:
        raise RuntimeError(
            f"{codec} {task} failed ({proc.returncode}): {proc.stderr.decode(errors='replace')}"
        )
    lines = [ln for ln in proc.stderr.decode().splitlines() if ln.strip()]
    if len(lines) != len(paths):
        raise RuntimeError(f"{codec} {task}: expected {len(paths)} timing lines, got {lines!r}")
    blob = proc.stdout
    offset = 0
    rows = []
    for path, line in zip(paths, lines):
        nanos_s, length_s = line.split()
        nanos = int(nanos_s)
        length = int(length_s)
        chunk = blob[offset : offset + length]
        if len(chunk) != length:
            raise RuntimeError(f"{codec} {task}: truncated stdout for {path.name}")
        offset += length
        out = stdout_dir / path.name
        out.write_bytes(chunk)
        rows.append(
            {
                "file": path.name,
                "ns": nanos,
                "input_bytes": path.stat().st_size,
                "output_bytes": length,
                "output_path": str(out),
            }
        )
    if offset != len(blob):
        raise RuntimeError(f"{codec} {task}: leftover stdout bytes {len(blob) - offset}")
    return rows


def check_roundtrip(original: Path, decoded: Path) -> None:
    if sha256(original) != sha256(decoded):
        raise RuntimeError(f"SHA-256 mismatch: {original} vs {decoded}")


def prepare_streams(codec: str, inputs: list[Path]) -> dict[str, Path]:
    zdir = WORK / "streams" / codec
    ddir = WORK / "decoded" / codec
    rows = run_driver(codec, "compress-zlib", inputs, zdir)
    streams = {}
    for src, row in zip(inputs, rows):
        zpath = Path(row["output_path"])
        streams[src.name] = zpath
        decoded = run_driver(codec, "decompress-zlib", [zpath], ddir / src.name)
        check_roundtrip(src, Path(decoded[0]["output_path"]))
    return streams


def main() -> None:
    WORK.mkdir(parents=True, exist_ok=True)
    inputs = files_in(CORPUS)
    if len(inputs) != 12:
        raise RuntimeError(f"expected 12 Silesia files, got {len(inputs)}")
    expected = {row["name"]: row["sha256"] for row in json.loads(HASHES.read_text())}
    hash_failures = 0
    observed = {}
    for path in inputs:
        digest = sha256(path)
        observed[path.name] = digest
        want = expected.get(path.name)
        if want is None or digest != want:
            hash_failures += 1
    if hash_failures:
        raise RuntimeError(f"corpus hash failures: {hash_failures}")

    originals = {p.name: p for p in inputs}
    print("preparing streams", flush=True)
    streams = {codec: prepare_streams(codec, inputs) for codec in CODECS}
    common = streams["libdeflate-gcc"]

    rows: list[dict] = []

    def record(codec, task, phase, repeat, measured, decode_source):
        for item in measured:
            src_name = item["file"]
            if task.startswith("decompress"):
                check_roundtrip(originals[src_name], Path(item["output_path"]))
                uncompressed = originals[src_name].stat().st_size
            else:
                uncompressed = item["input_bytes"]
            mib_s = (uncompressed / (1024 * 1024)) / (item["ns"] / 1e9) if item["ns"] else None
            rows.append(
                {
                    "codec": codec,
                    "task": task,
                    "decode_source": decode_source,
                    "file": src_name,
                    "phase": phase,
                    "repeat": repeat,
                    "ns": item["ns"],
                    "input_bytes": item["input_bytes"],
                    "output_bytes": item["output_bytes"],
                    "uncompressed_bytes": uncompressed,
                    "mib_s": mib_s,
                    "sha256_ok": True,
                }
            )

    for codec in CODECS:
        for task, decode_source, path_map in (
            ("compress-zlib", "", None),
            ("decompress-zlib", "libdeflate-gcc", common),
        ):
            paths = inputs if path_map is None else [path_map[p.name] for p in inputs]
            print(codec, task, decode_source or "encode", flush=True)
            for i in range(WARMUP):
                measured = run_driver(
                    codec, task, paths, WORK / "scratch" / codec / f"{task}-{decode_source}-w{i}"
                )
                record(codec, task, "warmup", i, measured, decode_source)
            for i in range(SAMPLES):
                measured = run_driver(
                    codec, task, paths, WORK / "scratch" / codec / f"{task}-{decode_source}-s{i}"
                )
                record(codec, task, "sample", i, measured, decode_source)

    sample_rows = [r for r in rows if r["phase"] == "sample"]
    summary = {}
    for codec in CODECS:
        summary[codec] = {}
        for task, decode_source in (("compress-zlib", ""), ("decompress-zlib", "libdeflate-gcc")):
            group = [
                r
                for r in sample_rows
                if r["codec"] == codec and r["task"] == task and r["decode_source"] == decode_source
            ]
            by_file = {}
            for file_name in sorted({r["file"] for r in group}):
                vals = [r["mib_s"] for r in group if r["file"] == file_name]
                sizes = [r["output_bytes"] for r in group if r["file"] == file_name]
                by_file[file_name] = {
                    "mib_s": summarize(vals),
                    "output_bytes": sizes[0],
                    "output_bytes_stable": len(set(sizes)) == 1,
                }
            file_medians = [by_file[f]["mib_s"]["median"] for f in by_file]
            summary[codec][f"{task}:{decode_source or 'encode'}"] = {
                "geomean_of_file_medians_mib_s": geomean(file_medians),
                "files": by_file,
            }

    csv_path = ROOT / "raw" / "experiment-d1.csv"
    with csv_path.open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
        writer.writeheader()
        writer.writerows(rows)

    payload = {
        "meta": {
            "utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
            "level": LEVEL,
            "warmup": WARMUP,
            "samples": SAMPLES,
            "pin": "taskset -c 0",
            "mode": "warm whole-file encode and common-stream decode",
            "common_stream": "libdeflate-gcc",
            "loadavg_end": Path("/proc/loadavg").read_text().strip(),
            "codecs": {k: {"path": str(v), "sha256": sha256(v)} for k, v in CODECS.items()},
            "corpus_hashes": observed,
            "hash_failures": hash_failures,
            "mismatches": 0,
            "repeats": SAMPLES,
        },
        "summary": summary,
    }
    (ROOT / "raw" / "experiment-d1.json").write_text(json.dumps(payload, indent=2) + "\n")
    print("wrote", csv_path)


if __name__ == "__main__":
    main()
