#!/usr/bin/env python3
"""Experiment C: matched runtime workloads, checked and unchecked Rust vs Rattle O3."""

from __future__ import annotations

import csv
import json
import os
import subprocess
import time
from pathlib import Path

from stats import bootstrap_ratio_ci, summarize

ROOT = Path("/workspace/results/full-suite")
RATTLE_SRC = Path("/tmp/rattle-src/rattle")
RATTLE = RATTLE_SRC / "build/rattle"
PROGRAMS = ROOT / "programs/runtime"
WORK = Path("/tmp/full-suite-runtime")
BIN = Path("/tmp/full-suite-bin")
WARMUP = 2
SAMPLES = 10
TOOLCHAIN = "1.98.0"
PIN = ["taskset", "-c", "0"]

LIB_ARGS = [
    "--library-crates",
    "core,os,access,heap,global,alloc,std",
    "core=library/core/src/lib.rt",
    "os=library/os/src/lib.rt,core",
    "access=library/access/src/lib.rt,core,os",
    "global=library/global/src/lib.rt,core",
    "alloc=library/alloc/src/lib.rt,core,global",
    "heap=library/heap/src/lib.rt,core,access,os",
    "std=library/std/src/lib.rt,core,access,alloc,global,heap,os",
]

WORKLOADS = ["matmul", "prefix", "parse", "sort_hash"]


def clean_env() -> dict:
    env = os.environ.copy()
    env.pop("RUSTFLAGS", None)
    env.pop("CARGO_ENCODED_RUSTFLAGS", None)
    env["RUSTUP_TOOLCHAIN"] = TOOLCHAIN
    return env


def build_rattle(name: str) -> Path:
    out = BIN / f"rattle-{name}"
    src = PROGRAMS / "rattle" / name / "main.rs"
    cmd = [
        str(RATTLE),
        "build",
        "--unproved",
        "-O3",
        "--whole-program",
        "--crate-name",
        name.replace("_", ""),
        "--output",
        str(out),
        *LIB_ARGS,
        f"{name.replace('_', '')}={src},core,std",
    ]
    proc = subprocess.run(cmd, cwd=RATTLE_SRC, env=clean_env(), stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    if proc.returncode != 0:
        raise RuntimeError(proc.stderr)
    return out


def build_rust(name: str) -> Path:
    out = BIN / f"rust-{name}"
    src = PROGRAMS / "rust" / name / "src" / "main.rs"
    cmd = [
        "rustup",
        "run",
        TOOLCHAIN,
        "rustc",
        "--edition",
        "2021",
        "-C",
        "opt-level=3",
        "-C",
        "target-cpu=native",
        "-C",
        "lto=fat",
        "-C",
        "codegen-units=1",
        "-C",
        "panic=abort",
        "-o",
        str(out),
        str(src),
    ]
    proc = subprocess.run(cmd, env=clean_env(), stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    if proc.returncode != 0:
        raise RuntimeError(proc.stderr)
    return out


def run_once(binary: Path) -> tuple[str, float, float]:
    start = time.perf_counter()
    proc = subprocess.run(PIN + [str(binary)], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    wall_ms = (time.perf_counter() - start) * 1000.0
    if proc.returncode != 0:
        raise RuntimeError(f"{binary} failed: {proc.stderr}")
    parts = proc.stdout.strip().split()
    kernel_ns = float(parts[-1])
    result = " ".join(parts[:-1])
    return result, kernel_ns / 1e6, wall_ms


def main() -> None:
    WORK.mkdir(parents=True, exist_ok=True)
    BIN.mkdir(parents=True, exist_ok=True)
    lanes = []
    for workload in WORKLOADS:
        lanes.append((workload, "rattle", workload, build_rattle(workload)))
        lanes.append((workload, "rust_checked", workload, build_rust(workload)))
        unchecked = f"{workload}_unchecked"
        lanes.append((workload, "rust_unchecked", unchecked, build_rust(unchecked)))

    rows = []
    summary = {
        "meta": {
            "utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
            "rustc": subprocess.check_output(
                ["rustup", "run", TOOLCHAIN, "rustc", "--version"], text=True, env=clean_env()
            ).strip(),
            "rattle_flags": "build --unproved -O3 --whole-program",
            "rustc_flags": "-C opt-level=3 -C target-cpu=native -C lto=fat -C codegen-units=1 -C panic=abort",
            "warmup": WARMUP,
            "samples": SAMPLES,
            "pin": "taskset -c 0",
            "loadavg_start": Path("/proc/loadavg").read_text().strip(),
        }
    }

    results_by_lane: dict[tuple[str, str], list[float]] = {}
    expected: dict[str, str] = {}
    for workload, lane, prog, binary in lanes:
        print(workload, lane, flush=True)
        kernel_samples = []
        wall_samples = []
        for i in range(WARMUP + SAMPLES):
            result, kernel_ms, wall_ms = run_once(binary)
            if workload not in expected:
                expected[workload] = result
            elif result != expected[workload]:
                # floating matmul may print the same checksum; require exact string match
                raise RuntimeError(f"{workload} {lane} result {result} != {expected[workload]}")
            phase = "warmup" if i < WARMUP else "sample"
            idx = i if i < WARMUP else i - WARMUP
            rows.append(
                {
                    "workload": workload,
                    "lane": lane,
                    "program": prog,
                    "phase": phase,
                    "i": idx,
                    "kernel_ms": kernel_ms,
                    "wall_ms": wall_ms,
                    "result": result,
                    "binary_bytes": binary.stat().st_size,
                }
            )
            if phase == "sample":
                kernel_samples.append(kernel_ms)
                wall_samples.append(wall_ms)
        results_by_lane[(workload, lane)] = kernel_samples
        summary.setdefault(workload, {})[lane] = {
            "kernel_ms": summarize(kernel_samples),
            "wall_ms": summarize(wall_samples),
            "result": expected[workload],
            "binary": str(binary),
            "binary_bytes": binary.stat().st_size,
            "sha256": subprocess.check_output(["sha256sum", str(binary)], text=True).split()[0],
        }

    for workload in WORKLOADS:
        rattle = results_by_lane[(workload, "rattle")]
        checked = results_by_lane[(workload, "rust_checked")]
        unchecked = results_by_lane[(workload, "rust_unchecked")]
        summary[workload]["ratio_rattle_over_rust_checked"] = bootstrap_ratio_ci(rattle, checked)
        summary[workload]["ratio_rattle_over_rust_unchecked"] = bootstrap_ratio_ci(rattle, unchecked)

    summary["meta"]["loadavg_end"] = Path("/proc/loadavg").read_text().strip()
    with (ROOT / "experiment-c.csv").open("w", newline="") as f:
        writer = csv.DictWriter(
            f,
            fieldnames=["workload", "lane", "program", "phase", "i", "kernel_ms", "wall_ms", "result", "binary_bytes"],
        )
        writer.writeheader()
        writer.writerows(rows)
    (ROOT / "experiment-c.json").write_text(json.dumps(summary, indent=2) + "\n")
    print("wrote experiment C")


if __name__ == "__main__":
    main()
