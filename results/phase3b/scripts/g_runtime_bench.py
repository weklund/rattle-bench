#!/usr/bin/env python3
"""Experiment G: allocator, pointer-chase, and thread workloads."""

from __future__ import annotations

import csv
import hashlib
import json
import os
import subprocess
import time
from pathlib import Path

from stats import bootstrap_ratio_ci, summarize

ROOT = Path("/workspace/results/phase3b")
RATTLE_SRC = Path("/tmp/rattle-src/rattle")
RATTLE = RATTLE_SRC / "build/rattle"
PROGRAMS = ROOT / "programs"
BIN = Path("/tmp/phase3b-bin")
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

# L3 is 320 MiB. 48 MiB fits in L3. 384 MiB does not.
CHASE_IN_L3 = 48 * 1024 * 1024 // 4
CHASE_PAST_L3 = 384 * 1024 * 1024 // 4
CHASE_STEPS = 40_000_000


def clean_env() -> dict:
    env = os.environ.copy()
    env.pop("RUSTFLAGS", None)
    env.pop("CARGO_ENCODED_RUSTFLAGS", None)
    env["RUSTUP_TOOLCHAIN"] = TOOLCHAIN
    return env


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def build_rattle(name: str) -> tuple[Path | None, str]:
    out = BIN / f"g-rattle-{name}"
    src = PROGRAMS / name / "main.rs"
    crate = name.replace("_", "")
    cmd = [
        str(RATTLE),
        "build",
        "--unproved",
        "-O3",
        "--whole-program",
        "--crate-name",
        crate,
        "--output",
        str(out),
        *LIB_ARGS,
        f"{crate}={src},core,std",
    ]
    proc = subprocess.run(cmd, cwd=RATTLE_SRC, env=clean_env(), stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    log = ROOT / "logs" / f"build-rattle-{name}.txt"
    log.write_text(proc.stdout + "\n" + proc.stderr)
    if proc.returncode != 0:
        return None, proc.stderr
    return out, ""


def build_rust(name: str) -> Path:
    out = BIN / f"g-rust-{name}"
    src = PROGRAMS / name / "main.rs"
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


def run_once(binary: Path, args: list[str], pin: bool) -> tuple[str, float, float]:
    cmd = (PIN if pin else []) + [str(binary), *args]
    start = time.perf_counter()
    proc = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    wall_ms = (time.perf_counter() - start) * 1000.0
    if proc.returncode != 0:
        raise RuntimeError(f"{binary} {args} failed: {proc.stderr}")
    parts = proc.stdout.strip().split()
    kernel_ns = float(parts[-1])
    result = " ".join(parts[:-1])
    return result, kernel_ns / 1e6, wall_ms


def bench_lane(binary: Path, args: list[str], pin: bool) -> dict:
    kernel = []
    wall = []
    result = None
    for i in range(WARMUP + SAMPLES):
        got, kernel_ms, wall_ms = run_once(binary, args, pin)
        if result is None:
            result = got
        elif got != result:
            raise RuntimeError(f"{binary} result {got} != {result}")
        if i >= WARMUP:
            kernel.append(kernel_ms)
            wall.append(wall_ms)
    return {
        "result": result,
        "kernel_ms": summarize(kernel),
        "wall_ms": summarize(wall),
        "binary": str(binary),
        "sha256": sha256(binary),
        "binary_bytes": binary.stat().st_size,
    }


def main() -> None:
    BIN.mkdir(parents=True, exist_ok=True)
    (ROOT / "logs").mkdir(parents=True, exist_ok=True)
    rows = []
    summary = {
        "meta": {
            "utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
            "rustc": subprocess.check_output(
                ["rustup", "run", TOOLCHAIN, "rustc", "--version"], text=True, env=clean_env()
            ).strip(),
            "rattle": str(RATTLE),
            "rattle_sha256": sha256(RATTLE),
            "rattle_flags": "build --unproved -O3 --whole-program",
            "rustc_flags": "-C opt-level=3 -C target-cpu=native -C lto=fat -C codegen-units=1 -C panic=abort",
            "warmup": WARMUP,
            "samples": SAMPLES,
            "repeats": SAMPLES,
            "l3_bytes": 335544320,
            "loadavg_start": Path("/proc/loadavg").read_text().strip(),
        },
        "builds": {},
        "workloads": {},
    }

    # Programs both toolchains should compile. Bump-allocator programs are Rust-only.
    shared = [
        "g1_parse",
        "g1_format",
        "g1_format_manual",
        "g1_parse_prealloc",
        "g1_alloc",
        "g2_chase",
        "g3_threads",
        "g3_thread_repro",
    ]
    rust_only = ["g1_parse_bump", "g1_alloc_bump"]
    binaries: dict[tuple[str, str], Path] = {}
    for name in shared:
        rust_bin = build_rust(name)
        binaries[(name, "rust")] = rust_bin
        rattle_bin, err = build_rattle(name)
        summary["builds"][name] = {
            "rust": str(rust_bin),
            "rust_sha256": sha256(rust_bin),
            "rattle_ok": rattle_bin is not None,
            "rattle_error": err[-4000:] if err else "",
        }
        if rattle_bin is not None:
            binaries[(name, "rattle")] = rattle_bin
            summary["builds"][name]["rattle"] = str(rattle_bin)
            summary["builds"][name]["rattle_sha256"] = sha256(rattle_bin)
        print("built", name, "rattle", rattle_bin is not None, flush=True)
    for name in rust_only:
        rust_bin = build_rust(name)
        binaries[(name, "rust")] = rust_bin
        summary["builds"][name] = {"rust": str(rust_bin), "rust_sha256": sha256(rust_bin), "rattle_ok": False}
        print("built", name, "rust-only", flush=True)

    cases = [
        ("g1_parse", [], True),
        ("g1_format", [], True),
        ("g1_format_manual", [], True),
        ("g1_parse_prealloc", [], True),
        ("g1_parse_bump", [], True),
        ("g1_alloc", [], True),
        ("g1_alloc_bump", [], True),
        ("g2_chase_l3", ["g2_chase", str(CHASE_IN_L3), str(CHASE_STEPS)], True),
        ("g2_chase_past_l3", ["g2_chase", str(CHASE_PAST_L3), str(CHASE_STEPS)], True),
    ]

    expected: dict[str, str] = {}
    for case in cases:
        if len(case) == 3 and isinstance(case[1], list) and case[0].startswith("g2_"):
            label, spec, pin = case
            prog, *args = spec
        else:
            label, args, pin = case
            prog = label
        summary["workloads"][label] = {"args": args, "pin": "taskset -c 0" if pin else "unpinned"}
        for lane in ("rattle", "rust"):
            key = (prog, lane)
            if key not in binaries:
                summary["workloads"][label][lane] = {"skipped": True, "reason": "build failed"}
                continue
            print("bench", label, lane, flush=True)
            measured = bench_lane(binaries[key], args, pin)
            if label not in expected:
                expected[label] = measured["result"]
            elif measured["result"] != expected[label]:
                raise RuntimeError(f"{label} {lane} {measured['result']} != {expected[label]}")
            summary["workloads"][label][lane] = measured
            for i, (k, w) in enumerate(zip(measured["kernel_ms"]["samples"], measured["wall_ms"]["samples"])):
                rows.append(
                    {
                        "workload": label,
                        "lane": lane,
                        "repeat": i,
                        "kernel_ms": k,
                        "wall_ms": w,
                        "result": measured["result"],
                    }
                )
        if "rattle" in summary["workloads"][label] and "kernel_ms" in summary["workloads"][label].get("rattle", {}):
            if "kernel_ms" in summary["workloads"][label].get("rust", {}):
                summary["workloads"][label]["ratio_rattle_over_rust"] = bootstrap_ratio_ci(
                    summary["workloads"][label]["rattle"]["kernel_ms"]["samples"],
                    summary["workloads"][label]["rust"]["kernel_ms"]["samples"],
                )

    # G3: threads. Wall time is the scaling metric. Pin is off so threads can use other CPUs.
    summary["g3"] = {"thread_counts": [1, 2, 4], "per_thread_iters": 8_000_000}
    if ("g3_thread_repro", "rattle") in binaries:
        proc = subprocess.run(
            [str(binaries[("g3_thread_repro", "rattle")])],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        summary["g3"]["rattle_repro"] = {
            "returncode": proc.returncode,
            "stdout": proc.stdout.strip(),
            "stderr": proc.stderr.strip(),
        }
    else:
        summary["g3"]["rattle_repro"] = {"build_failed": summary["builds"]["g3_thread_repro"]["rattle_error"]}

    if ("g3_threads", "rattle") in binaries and ("g3_threads", "rust") in binaries:
        for threads in (1, 2, 4):
            label = f"g3_threads_{threads}"
            summary["workloads"][label] = {"args": [str(threads)], "pin": "unpinned"}
            for lane in ("rattle", "rust"):
                print("bench", label, lane, flush=True)
                measured = bench_lane(binaries[("g3_threads", lane)], [str(threads)], pin=False)
                if label not in expected:
                    expected[label] = measured["result"]
                elif measured["result"] != expected[label]:
                    raise RuntimeError(f"{label} {lane} mismatch")
                summary["workloads"][label][lane] = measured
                for i, (k, w) in enumerate(zip(measured["kernel_ms"]["samples"], measured["wall_ms"]["samples"])):
                    rows.append(
                        {
                            "workload": label,
                            "lane": lane,
                            "repeat": i,
                            "kernel_ms": k,
                            "wall_ms": w,
                            "result": measured["result"],
                        }
                    )
            summary["workloads"][label]["ratio_rattle_over_rust"] = bootstrap_ratio_ci(
                summary["workloads"][label]["rattle"]["wall_ms"]["samples"],
                summary["workloads"][label]["rust"]["wall_ms"]["samples"],
            )
        for lane in ("rattle", "rust"):
            t1 = summary["workloads"]["g3_threads_1"][lane]["wall_ms"]["median"]
            summary["g3"][f"{lane}_scaling"] = {
                str(n): t1 / summary["workloads"][f"g3_threads_{n}"][lane]["wall_ms"]["median"]
                for n in (1, 2, 4)
            }
    else:
        summary["g3"]["limitation"] = summary["builds"].get("g3_threads", {})

    mismatches = 0
    summary["meta"]["mismatches"] = mismatches
    summary["meta"]["hash_failures"] = 0
    summary["meta"]["loadavg_end"] = Path("/proc/loadavg").read_text().strip()
    with (ROOT / "raw/experiment-g.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
        writer.writeheader()
        writer.writerows(rows)
    (ROOT / "raw/experiment-g.json").write_text(json.dumps(summary, indent=2) + "\n")
    print("wrote g")


if __name__ == "__main__":
    main()
