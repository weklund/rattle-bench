#!/usr/bin/env python3
"""F2 follow-up: isolate libdeflate's untimed dummy call and repeat two-call timing."""

from __future__ import annotations

import json
import shutil
import statistics
import subprocess
import time
from pathlib import Path

from stats import geomean, summarize

ROOT = Path("/workspace/results/phase3b")
DRIVER = ROOT / "scripts/libdeflate-driver"
LIB = Path("/tmp/full-suite-src/libdeflate-gcc/libdeflate.a")
INC = Path("/tmp/full-suite-src/libdeflate-1.26")
BIN = Path("/tmp/phase3b-bin/libdeflate-gcc-nodummy")
PIECES = Path("/tmp/bench-corpus/silesia-4k")
STREAMS = Path("/tmp/phase3b-f2")
WARMUP = 2
SAMPLES = 10
PIN = ["taskset", "-c", "0"]


def build_nodummy() -> None:
    src = Path("/tmp/phase3b-f2/main-nodummy.c")
    text = (DRIVER / "main.c").read_text()
    old = """    // A library may examine the processor in its first call, so that one is for no data.
    byte empty[] = {0x78, 0x9c, 3, 0, 0, 0, 0, 1};
    code(is_zlib ? empty : empty + 2, is_compressing ? 0 : is_zlib ? 8 : 2, input, ROOM);
"""
    if old not in text:
        raise RuntimeError("dummy-call block not found")
    src.write_text(text.replace(old, "    // Dummy first call removed for the F2 audit.\n"))
    subprocess.run(
        [
            "gcc",
            "-O3",
            "-DNDEBUG",
            "-march=native",
            "-I",
            str(DRIVER),
            "-I",
            str(INC),
            str(src),
            str(DRIVER / "libdeflate.c"),
            str(LIB),
            "-o",
            str(BIN),
        ],
        check=True,
    )


def decode(binary: Path, zpath: Path, original: Path, twice: bool) -> list[int]:
    args = PIN + [str(binary), "decompress-zlib", "6", str(zpath.stat().st_size), str(zpath)]
    if twice:
        args.extend([str(zpath.stat().st_size), str(zpath)])
    proc = subprocess.run(args, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True)
    if twice:
        if proc.stdout != original.read_bytes() * 2:
            raise RuntimeError(f"{binary.name} twice mismatch {original.name}")
    elif proc.stdout != original.read_bytes():
        raise RuntimeError(f"{binary.name} mismatch {original.name}")
    return [int(line.split()[0]) for line in proc.stderr.decode().splitlines() if line.strip()]


def measure(binary: Path, pieces: list[Path]) -> dict:
    fresh = {p.name: [] for p in pieces}
    first = {p.name: [] for p in pieces}
    second = {p.name: [] for p in pieces}
    for i in range(WARMUP + SAMPLES):
        for src in pieces:
            zpath = STREAMS / f"{src.name}.z"
            ns = decode(binary, zpath, src, twice=False)[0]
            pair = decode(binary, zpath, src, twice=True)
            if i >= WARMUP:
                fresh[src.name].append(ns)
                first[src.name].append(pair[0])
                second[src.name].append(pair[1])
    file_mib = []
    for src in pieces:
        mibs = [(src.stat().st_size / (1024 * 1024)) / (ns / 1e9) for ns in fresh[src.name]]
        file_mib.append(statistics.median(mibs))
    return {
        "fresh_decode_geomean_mib_s": geomean(file_mib),
        "fresh_ns": summarize([float(statistics.median(fresh[p.name])) for p in pieces]),
        "two_call_first_ns": summarize([float(statistics.median(first[p.name])) for p in pieces]),
        "two_call_second_ns": summarize([float(statistics.median(second[p.name])) for p in pieces]),
    }


def startup_wall(cmd: list[str]) -> dict:
    samples = []
    for i in range(WARMUP + SAMPLES):
        start = time.perf_counter()
        subprocess.run(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True)
        wall = (time.perf_counter() - start) * 1e9
        if i >= WARMUP:
            samples.append(wall)
    return summarize(samples)


def main() -> None:
    build_nodummy()
    pieces = sorted(p for p in PIECES.iterdir() if p.is_file())
    codecs = {
        "rattle-assembly-proved": Path("/tmp/phase3a-bin/rattle-assembly-proved"),
        "rattle-faster": Path("/tmp/phase3a-bin/rattle-faster"),
        "libdeflate-gcc": Path("/tmp/phase3a-bin/libdeflate-gcc"),
        "libdeflate-gcc-nodummy": BIN,
        "zlib-rs": Path("/tmp/phase3a-bin/zlib-rs"),
    }
    summary = {}
    for name, binary in codecs.items():
        print("measure", name, flush=True)
        summary[name] = measure(binary, pieces)
        print(
            name,
            round(summary[name]["fresh_decode_geomean_mib_s"], 2),
            "first",
            summary[name]["two_call_first_ns"]["median"],
            "second",
            summary[name]["two_call_second_ns"]["median"],
            flush=True,
        )
        trace = ROOT / "logs" / f"f2-followup-strace-{name}.txt"
        zpath = STREAMS / f"{pieces[0].name}.z"
        subprocess.run(
            ["strace", "-c", "-o", str(trace), *PIN, str(binary), "decompress-zlib", "6", str(zpath.stat().st_size), str(zpath)],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            check=True,
        )
        timed = ROOT / "logs" / f"f2-followup-time-{name}.txt"
        subprocess.run(
            ["/usr/bin/time", "-v", "-o", str(timed), *PIN, str(binary), "decompress-zlib", "6", str(zpath.stat().st_size), str(zpath)],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            check=True,
        )

    # Process-startup baseline: exec a trivial binary, and each driver on the same 4 KiB piece.
    zpath = STREAMS / f"{pieces[0].name}.z"
    startup = {
        "true": startup_wall(PIN + ["/bin/true"]),
    }
    for name, binary in codecs.items():
        startup[name] = startup_wall(
            PIN + [str(binary), "decompress-zlib", "6", str(zpath.stat().st_size), str(zpath)]
        )

    payload = {
        "meta": {
            "warmup": WARMUP,
            "samples": SAMPLES,
            "repeats": SAMPLES,
            "mismatches": 0,
            "hash_failures": 0,
            "note": "libdeflate-gcc-nodummy is the same gcc driver with the untimed empty decompress removed.",
            "nodummy_sha256": subprocess.check_output(["sha256sum", str(BIN)], text=True).split()[0],
        },
        "summary": summary,
        "process_wall_ns": startup,
    }
    (ROOT / "raw/experiment-f2-followup.json").write_text(json.dumps(payload, indent=2) + "\n")
    print("wrote f2 followup")


if __name__ == "__main__":
    main()
