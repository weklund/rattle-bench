#!/usr/bin/env python3
"""Small zlib subset: Rattle faster unproved-O3 vs zlib-rs, 1 MiB local files."""

from __future__ import annotations

import csv
import json
import statistics
import subprocess
import time
from pathlib import Path

OUT = Path("/workspace/results/cloud-vm-probe")
WORK = Path("/tmp/rattle-zlib")
WARMUP = 2
SAMPLES = 12


def pct(sorted_vals: list[float], p: float) -> float:
    if len(sorted_vals) == 1:
        return sorted_vals[0]
    k = (len(sorted_vals) - 1) * (p / 100.0)
    lo = int(k)
    hi = min(lo + 1, len(sorted_vals) - 1)
    frac = k - lo
    return sorted_vals[lo] * (1.0 - frac) + sorted_vals[hi] * frac


def summarize(values: list[float]) -> dict:
    ordered = sorted(values)
    return {
        "n": len(values),
        "samples": values,
        "median": statistics.median(values),
        "p95": pct(ordered, 95),
        "p99": pct(ordered, 99),
        "min": min(values),
        "max": max(values),
        "mean": statistics.mean(values),
        "variance": statistics.variance(values) if len(values) > 1 else 0.0,
        "stdev": statistics.stdev(values) if len(values) > 1 else 0.0,
    }


def time_cmd(cmd: list[str], stdin_path: Path, stdout_path: Path) -> float:
    with stdin_path.open("rb") as inf, stdout_path.open("wb") as outf:
        start = time.perf_counter()
        proc = subprocess.run(cmd, stdin=inf, stdout=outf, stderr=subprocess.PIPE)
        elapsed = time.perf_counter() - start
    if proc.returncode != 0:
        raise RuntimeError(f"{cmd} failed: {proc.stderr.decode()}")
    return elapsed


def make_inputs() -> dict[str, Path]:
    WORK.mkdir(parents=True, exist_ok=True)
    patterned = WORK / "patterned-1mib.bin"
    randomish = WORK / "xorshift-1mib.bin"
    data = bytearray()
    for i in range(1 << 20):
        data.append((i * 131 + 17) & 0xFF)
        if i % 97 == 0:
            data.extend(b"rattle-bench-zlib-subset")
    patterned.write_bytes(bytes(data[: 1 << 20]))

    x = 0xC0FFEE01
    rnd = bytearray()
    for _ in range(1 << 20):
        x ^= (x << 13) & 0xFFFFFFFF
        x ^= (x >> 17) & 0xFFFFFFFF
        x ^= (x << 5) & 0xFFFFFFFF
        rnd.append(x & 0xFF)
    randomish.write_bytes(bytes(rnd))
    return {"patterned_1mib": patterned, "xorshift_1mib": randomish}


def bench_codec(name: str, compress_cmd, decompress_cmd, inputs: dict[str, Path]) -> tuple[list[dict], dict]:
    rows = []
    summary = {}
    for input_name, src in inputs.items():
        zpath = WORK / f"{name}-{input_name}.z"
        outpath = WORK / f"{name}-{input_name}.out"
        # Prepare a compressed stream once for decode timings, after a correctness check.
        time_cmd(compress_cmd, src, zpath)
        time_cmd(decompress_cmd, zpath, outpath)
        if outpath.read_bytes() != src.read_bytes():
            raise RuntimeError(f"{name} roundtrip failed for {input_name}")

        encode_s = []
        decode_s = []
        for i in range(WARMUP + SAMPLES):
            phase = "warmup" if i < WARMUP else "sample"
            idx = i if i < WARMUP else i - WARMUP
            enc = time_cmd(compress_cmd, src, zpath)
            dec = time_cmd(decompress_cmd, zpath, outpath)
            if outpath.read_bytes() != src.read_bytes():
                raise RuntimeError(f"{name} roundtrip failed during timing for {input_name}")
            rows.append(
                {
                    "codec": name,
                    "input": input_name,
                    "phase": phase,
                    "i": idx,
                    "encode_s": enc,
                    "decode_s": dec,
                    "input_bytes": src.stat().st_size,
                    "compressed_bytes": zpath.stat().st_size,
                }
            )
            if phase == "sample":
                encode_s.append(enc)
                decode_s.append(dec)
        input_mib = src.stat().st_size / (1024 * 1024)
        encode_mibs = [input_mib / s for s in encode_s]
        decode_mibs = [input_mib / s for s in decode_s]
        summary[input_name] = {
            "compressed_bytes": zpath.stat().st_size,
            "encode_s": summarize(encode_s),
            "decode_s": summarize(decode_s),
            "encode_MiB_s": summarize(encode_mibs),
            "decode_MiB_s": summarize(decode_mibs),
        }
    return rows, summary


def main() -> None:
    inputs = make_inputs()
    rattle_compress = [str(WORK / "compress"), "6"]
    rattle_decompress = [str(WORK / "decompress")]
    zlibrs = [str(WORK / "zlibrs-driver/target/release/zlibrs-driver")]

    rows = []
    summaries = {}
    r_rows, r_sum = bench_codec("rattle-faster-unproved-o3", rattle_compress, rattle_decompress, inputs)
    rows.extend(r_rows)
    summaries["rattle-faster-unproved-o3"] = r_sum
    z_rows, z_sum = bench_codec(
        "zlib-rs",
        zlibrs + ["compress", "6"],
        zlibrs + ["decompress"],
        inputs,
    )
    rows.extend(z_rows)
    summaries["zlib-rs"] = z_sum

    csv_path = OUT / "zlib-subset.csv"
    with csv_path.open("w", newline="") as f:
        writer = csv.DictWriter(
            f,
            fieldnames=[
                "codec",
                "input",
                "phase",
                "i",
                "encode_s",
                "decode_s",
                "input_bytes",
                "compressed_bytes",
            ],
        )
        writer.writeheader()
        writer.writerows(rows)

    payload = {
        "meta": {
            "utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
            "note": "Unproved Rattle O3 faster variant; not a proved verdict build. zlib-rs 0.6.8 with feature avx512, compiled by rustc 1.98.0 with -C opt-level=3 -C target-cpu=native -C lto=fat -C codegen-units=1 -C panic=abort. Inputs generated locally; no 25 GB corpus download.",
            "rustc": subprocess.check_output(
                ["rustup", "run", "1.98.0", "rustc", "--version", "--verbose"], text=True
            ),
            "zlibrs_driver": str(WORK / "zlibrs-driver/target/release/zlibrs-driver"),
            "rattle_compress": str(WORK / "compress"),
            "rattle_decompress": str(WORK / "decompress"),
            "warmup": WARMUP,
            "samples": SAMPLES,
            "level": 6,
            "loadavg": Path("/proc/loadavg").read_text().strip(),
        },
        "results": summaries,
    }
    (OUT / "zlib-subset.json").write_text(json.dumps(payload, indent=2) + "\n")
    print(json.dumps(payload["results"], indent=2))


if __name__ == "__main__":
    main()
