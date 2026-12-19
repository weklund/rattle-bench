#!/usr/bin/env python3
"""Experiment A: Silesia whole-file and 4 KiB zlib, warm in-process and fresh CLI."""

from __future__ import annotations

import csv
import hashlib
import json
import os
import subprocess
import time
from pathlib import Path

from stats import geomean, summarize

ROOT = Path("/workspace/results/full-suite")
CORPUS = Path("/tmp/bench-corpus/silesia")
PIECES = Path("/tmp/bench-corpus/silesia-4k")
WORK = Path("/tmp/full-suite-zlib")
BIN = Path("/tmp/full-suite-bin")
WARMUP = 2
SAMPLES = 10
LEVEL = 6
PIN = ["taskset", "-c", "0"]

CODECS = {
    "rattle-lean-zip": BIN / "rattle-lean-zip",
    "rattle-faster": BIN / "rattle-faster",
    "rattle-assembly": BIN / "rattle-assembly",
    "zlib-rs": BIN / "zlib-rs",
    "miniz_oxide": BIN / "miniz_oxide",
    "libdeflate-gcc": BIN / "libdeflate-gcc",
    "libdeflate-clang": BIN / "libdeflate-clang",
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
    # Split concatenated stdout by the lengths reported on stderr.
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


def prepare_streams(codec: str, inputs: list[Path], set_name: str) -> dict[str, Path]:
    zdir = WORK / "streams" / set_name / codec
    ddir = WORK / "decoded" / set_name / codec
    rows = run_driver(codec, "compress-zlib", inputs, zdir)
    streams = {}
    for src, row in zip(inputs, rows):
        zpath = Path(row["output_path"])
        streams[src.name] = zpath
        decoded = run_driver(codec, "decompress-zlib", [zpath], ddir / src.name)
        check_roundtrip(src, Path(decoded[0]["output_path"]))
    return streams


def measure_set(set_name: str, inputs: list[Path], originals: dict[str, Path]) -> tuple[list[dict], dict]:
    rows: list[dict] = []
    # Encode once per codec to freeze compressed streams and sizes.
    streams = {codec: prepare_streams(codec, inputs, set_name) for codec in CODECS}
    common_codec = "libdeflate-gcc"
    common = streams[common_codec]

    def record(codec, mode, task, phase, repeat, measured, decode_source):
        for item in measured:
            src_name = item["file"]
            if task.startswith("decompress"):
                original = originals[src_name]
                check_roundtrip(original, Path(item["output_path"]))
                uncompressed = original.stat().st_size
            else:
                uncompressed = item["input_bytes"]
            mib_s = (uncompressed / (1024 * 1024)) / (item["ns"] / 1e9) if item["ns"] else None
            rows.append(
                {
                    "codec": codec,
                    "set": set_name,
                    "mode": mode,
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

    # Warm: one reused process codes the whole set. Warmup processes discarded.
    for codec in CODECS:
        for task, decode_source, path_map in (
            ("compress-zlib", "", None),
            ("decompress-zlib", "own", streams[codec]),
            ("decompress-zlib", "libdeflate-gcc", common),
        ):
            paths = inputs if path_map is None else [path_map[p.name] for p in inputs]
            for i in range(WARMUP):
                measured = run_driver(codec, task, paths, WORK / "scratch" / codec / f"{set_name}-{task}-{decode_source}-w{i}")
                record(codec, "warm", task, "warmup", i, measured, decode_source)
            for i in range(SAMPLES):
                measured = run_driver(codec, task, paths, WORK / "scratch" / codec / f"{set_name}-{task}-{decode_source}-s{i}")
                record(codec, "warm", task, "sample", i, measured, decode_source)

    # Fresh: one process per file. Interleave codecs inside each repeat.
    for task, decode_source in (
        ("compress-zlib", ""),
        ("decompress-zlib", "own"),
        ("decompress-zlib", "libdeflate-gcc"),
    ):
        for i in range(WARMUP + SAMPLES):
            phase = "warmup" if i < WARMUP else "sample"
            repeat = i if i < WARMUP else i - WARMUP
            for src in inputs:
                for codec in CODECS:
                    if task.startswith("compress"):
                        path = src
                    elif decode_source == "own":
                        path = streams[codec][src.name]
                    else:
                        path = common[src.name]
                    measured = run_driver(
                        codec,
                        task,
                        [path],
                        WORK / "scratch" / codec / f"fresh-{set_name}-{task}-{decode_source}-{src.name}-{phase}{repeat}",
                    )
                    # Fresh decode output name is the compressed file name; map back.
                    measured[0]["file"] = src.name
                    record(codec, "fresh", task, phase, repeat, measured, decode_source)
    return rows, streams


def summarize_rows(rows: list[dict]) -> dict:
    summary: dict = {}
    sample_rows = [r for r in rows if r["phase"] == "sample"]
    keys = sorted({(r["codec"], r["set"], r["mode"], r["task"], r["decode_source"]) for r in sample_rows})
    for codec, set_name, mode, task, decode_source in keys:
        group = [
            r
            for r in sample_rows
            if (r["codec"], r["set"], r["mode"], r["task"], r["decode_source"])
            == (codec, set_name, mode, task, decode_source)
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
        summary.setdefault(codec, {}).setdefault(set_name, {}).setdefault(mode, {})[
            f"{task}:{decode_source or 'encode'}"
        ] = {
            "geomean_of_file_medians_mib_s": geomean(file_medians),
            "files": by_file,
        }
    return summary


def main() -> None:
    WORK.mkdir(parents=True, exist_ok=True)
    whole = files_in(CORPUS)
    pieces = files_in(PIECES)
    originals_whole = {p.name: p for p in whole}
    # Piece names are file@N; original bytes are the piece itself.
    originals_pieces = {p.name: p for p in pieces}

    meta = {
        "utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "level": LEVEL,
        "warmup": WARMUP,
        "samples": SAMPLES,
        "pin": "taskset -c 0",
        "loadavg_start": Path("/proc/loadavg").read_text().strip(),
        "codecs": {k: {"path": str(v), "sha256": sha256(v)} for k, v in CODECS.items()},
        "note": (
            "Warm times are in-process nanoseconds from each driver's stderr after the driver "
            "has the file in memory. Fresh times are the same in-process clock from a one-file "
            "process. Rattle drivers are unproved -O3 --whole-program builds. Unproved Rattle "
            "runs asm fn references, not AVX-512 machine code."
        ),
    }

    all_rows: list[dict] = []
    summaries = {}
    for set_name, inputs, originals in (
        ("silesia", whole, originals_whole),
        ("silesia-4k", pieces, originals_pieces),
    ):
        print(f"measuring {set_name} ({len(inputs)} files)", flush=True)
        rows, _streams = measure_set(set_name, inputs, originals)
        all_rows.extend(rows)
        summaries[set_name] = summarize_rows(rows)

    csv_path = ROOT / "experiment-a.csv"
    with csv_path.open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(all_rows[0].keys()))
        writer.writeheader()
        writer.writerows(all_rows)

    payload = {
        "meta": meta | {"loadavg_end": Path("/proc/loadavg").read_text().strip()},
        "summary": summaries,
    }
    (ROOT / "experiment-a.json").write_text(json.dumps(payload, indent=2) + "\n")
    print("wrote", csv_path)


if __name__ == "__main__":
    main()
