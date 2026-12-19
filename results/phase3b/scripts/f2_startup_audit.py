#!/usr/bin/env python3
"""Experiment F2: fresh 4 KiB decode gap, syscalls, faults, and timing breakdown."""

from __future__ import annotations

import csv
import json
import statistics
import subprocess
import time
from pathlib import Path

from stats import geomean, summarize

ROOT = Path("/workspace/results/phase3b")
PIECES = Path("/tmp/bench-corpus/silesia-4k")
WORK = Path("/tmp/phase3b-f2")
WARMUP = 2
SAMPLES = 10
LEVEL = 6
PIN = ["taskset", "-c", "0"]
CODECS = {
    "rattle-assembly-proved": Path("/tmp/phase3a-bin/rattle-assembly-proved"),
    "rattle-faster": Path("/tmp/phase3a-bin/rattle-faster"),
    "libdeflate-gcc": Path("/tmp/phase3a-bin/libdeflate-gcc"),
    "zlib-rs": Path("/tmp/phase3a-bin/zlib-rs"),
}


def compress_piece(src: Path, dest: Path) -> None:
    proc = subprocess.run(
        [str(CODECS["libdeflate-gcc"]), "compress-zlib", str(LEVEL), str(src.stat().st_size), str(src)],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=True,
    )
    dest.write_bytes(proc.stdout)


def fresh_decode(codec: str, zpath: Path, original: Path) -> tuple[int, float]:
    start = time.perf_counter()
    proc = subprocess.run(
        PIN + [str(CODECS[codec]), "decompress-zlib", str(LEVEL), str(zpath.stat().st_size), str(zpath)],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    wall_ns = (time.perf_counter() - start) * 1e9
    if proc.returncode != 0:
        raise RuntimeError(proc.stderr.decode(errors="replace"))
    if proc.stdout != original.read_bytes():
        raise RuntimeError(f"{codec} fresh decode mismatch {original.name}")
    inproc_ns = int(proc.stderr.decode().split()[0])
    return inproc_ns, wall_ns


def two_call(codec: str, zpath: Path) -> tuple[int, int]:
    proc = subprocess.run(
        PIN
        + [
            str(CODECS[codec]),
            "decompress-zlib",
            str(LEVEL),
            str(zpath.stat().st_size),
            str(zpath),
            str(zpath.stat().st_size),
            str(zpath),
        ],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=True,
    )
    lines = [ln for ln in proc.stderr.decode().splitlines() if ln.strip()]
    return int(lines[0].split()[0]), int(lines[1].split()[0])


def profile_one(codec: str, zpath: Path) -> dict:
    trace = ROOT / "logs" / f"f2-strace-{codec}.txt"
    timed = ROOT / "logs" / f"f2-time-{codec}.txt"
    subprocess.run(
        ["strace", "-c", "-o", str(trace), *PIN, str(CODECS[codec]), "decompress-zlib", str(LEVEL), str(zpath.stat().st_size), str(zpath)],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        check=True,
    )
    subprocess.run(
        ["/usr/bin/time", "-v", "-o", str(timed), *PIN, str(CODECS[codec]), "decompress-zlib", str(LEVEL), str(zpath.stat().st_size), str(zpath)],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        check=True,
    )
    return {"strace": str(trace), "time": str(timed), "strace_text": trace.read_text(), "time_text": timed.read_text()}


def parse_time_v(text: str) -> dict:
    out = {}
    for line in text.splitlines():
        if ":" not in line:
            continue
        key, val = line.split(":", 1)
        key = key.strip()
        val = val.strip()
        if key in (
            "Minor (reclaiming a frame) page faults",
            "Major (requiring I/O) page faults",
            "Maximum resident set size (kbytes)",
            "Voluntary context switches",
            "Involuntary context switches",
            "System time (seconds)",
            "User time (seconds)",
            "Elapsed (wall clock) time (h:mm:ss or m:ss)",
        ):
            out[key] = val
    return out


def main() -> None:
    WORK.mkdir(parents=True, exist_ok=True)
    (ROOT / "logs").mkdir(parents=True, exist_ok=True)
    pieces = sorted(p for p in PIECES.iterdir() if p.is_file())
    streams = {}
    for src in pieces:
        zpath = WORK / f"{src.name}.z"
        compress_piece(src, zpath)
        streams[src.name] = zpath

    rows = []
    summary = {}
    for codec in CODECS:
        inproc = {p.name: [] for p in pieces}
        wall = {p.name: [] for p in pieces}
        for i in range(WARMUP + SAMPLES):
            for src in pieces:
                ns, wall_ns = fresh_decode(codec, streams[src.name], src)
                if i >= WARMUP:
                    inproc[src.name].append(ns)
                    wall[src.name].append(wall_ns)
                    rows.append(
                        {
                            "codec": codec,
                            "file": src.name,
                            "repeat": i - WARMUP,
                            "inproc_ns": ns,
                            "wall_ns": int(wall_ns),
                        }
                    )
        file_mib = []
        files = {}
        for src in pieces:
            mibs = [(src.stat().st_size / (1024 * 1024)) / (ns / 1e9) for ns in inproc[src.name]]
            files[src.name] = {
                "inproc_mib_s": summarize(mibs),
                "inproc_ns": summarize([float(v) for v in inproc[src.name]]),
                "wall_ns": summarize(wall[src.name]),
            }
            file_mib.append(files[src.name]["inproc_mib_s"]["median"])
        # Two-call breakdown on every piece, one sample after the timed set.
        firsts = []
        seconds = []
        for src in pieces:
            a, b = two_call(codec, streams[src.name])
            firsts.append(a)
            seconds.append(b)
        profile = profile_one(codec, streams[pieces[0].name])
        summary[codec] = {
            "fresh_decode_geomean_mib_s": geomean(file_mib),
            "files": files,
            "two_call_first_median_ns": statistics.median(firsts),
            "two_call_second_median_ns": statistics.median(seconds),
            "time_v": parse_time_v(profile["time_text"]),
            "strace_log": profile["strace"],
            "time_log": profile["time"],
        }
        print(
            codec,
            round(summary[codec]["fresh_decode_geomean_mib_s"], 2),
            "first",
            summary[codec]["two_call_first_median_ns"],
            "second",
            summary[codec]["two_call_second_median_ns"],
            flush=True,
        )

    payload = {
        "meta": {
            "pieces": len(pieces),
            "piece_bytes": 4096,
            "warmup": WARMUP,
            "samples": SAMPLES,
            "repeats": SAMPLES,
            "mismatches": 0,
            "hash_failures": 0,
            "common_stream": "libdeflate-gcc",
            "pin": "taskset -c 0",
            "note": "Fresh means one compressed 4 KiB piece per process. The driver clock is in-process nanoseconds.",
        },
        "summary": summary,
    }
    with (ROOT / "raw/experiment-f2.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
        writer.writeheader()
        writer.writerows(rows)
    (ROOT / "raw/experiment-f2.json").write_text(json.dumps(payload, indent=2) + "\n")
    print("wrote f2")


if __name__ == "__main__":
    main()
