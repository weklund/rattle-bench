#!/usr/bin/env python3
"""Experiment L benches: cold builds, incremental rebuild, binary size, and runtime."""

from __future__ import annotations

import hashlib
import json
import os
import shutil
import statistics
import subprocess
import time
from pathlib import Path

ROOT = Path("/workspace/results/phase5")
RAW = ROOT / "raw"
LOGS = ROOT / "logs"
RUST_SRC = ROOT / "logpulse" / "rust"
DIALECT_SRC = ROOT / "logpulse" / "dialect"
NATIVE_SRC = ROOT / "logpulse" / "native"
RATTLE_SRC = Path("/tmp/rattle-src/rattle")
RATTLE = RATTLE_SRC / "build" / "rattle"
WORK = Path("/tmp/phase5-l")
CORPUS = Path("/tmp/phase5-logpulse-100k.log")
WARMUP = 2
SAMPLES = 10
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

RUST_O3 = [
    "-C",
    "opt-level=3",
    "-C",
    "lto=fat",
    "-C",
    "target-cpu=native",
]


def percentile(sorted_vals, p):
    if len(sorted_vals) == 1:
        return sorted_vals[0]
    k = (len(sorted_vals) - 1) * (p / 100.0)
    lo = int(k)
    hi = min(lo + 1, len(sorted_vals) - 1)
    frac = k - lo
    return sorted_vals[lo] * (1.0 - frac) + sorted_vals[hi] * frac


def summarize(values):
    ordered = sorted(values)
    q1 = percentile(ordered, 25)
    q3 = percentile(ordered, 75)
    return {
        "n": len(values),
        "samples": values,
        "median": statistics.median(values),
        "p95": percentile(ordered, 95),
        "iqr": q3 - q1,
        "min": min(values),
        "max": max(values),
    }


def run(cmd, cwd=None, timeout=180):
    started = time.perf_counter()
    proc = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=timeout)
    return proc, time.perf_counter() - started


def rustc_build(src_main: Path, out: Path, opt: str):
    cmd = ["rustup", "run", "1.98.0", "rustc", "--edition", "2021"]
    if opt == "debug":
        cmd += ["-C", "opt-level=0"]
    else:
        cmd += RUST_O3
    cmd += [str(src_main), "-o", str(out)]
    return cmd


def rattle_build(crate: str, src: Path, out: Path, release: bool):
    cmd = [str(RATTLE), "build", "--unproved"]
    if release:
        cmd += ["-O3", "--whole-program"]
    cmd += ["--crate-name", crate, "--output", str(out), *LIB_ARGS, f"{crate}={src},core,std"]
    return cmd


def time_builds(label, builder, n=SAMPLES):
    samples = []
    for i in range(n):
        out = WORK / f"{label}-{i}"
        if out.exists():
            out.unlink()
        cmd = builder(out)
        proc, seconds = run(cmd, cwd=str(RATTLE_SRC) if cmd[0] == str(RATTLE) else None)
        if proc.returncode != 0:
            raise SystemExit(f"{label} build failed: {proc.stderr.decode()}")
        samples.append(seconds)
        print(f"  {label} cold {i}: {seconds:.3f}s", flush=True)
    return summarize(samples)


def incremental_rustc():
    """Edit one comment, rebuild, restore. Cold tree each sample, then one edit rebuild."""
    samples = []
    model = RUST_SRC / "model.rs"
    original = model.read_text()
    try:
        for i in range(SAMPLES):
            out = WORK / f"rustc-incr-{i}"
            proc, _ = run(rustc_build(RUST_SRC / "main.rs", out, "debug"))
            if proc.returncode != 0:
                raise SystemExit(proc.stderr.decode())
            model.write_text(original + f"\n// incremental edit {i}\n")
            proc, seconds = run(rustc_build(RUST_SRC / "main.rs", out, "debug"))
            if proc.returncode != 0:
                raise SystemExit(proc.stderr.decode())
            samples.append(seconds)
            model.write_text(original)
            print(f"  rustc incremental {i}: {seconds:.3f}s", flush=True)
    finally:
        model.write_text(original)
    return summarize(samples)


def incremental_rattle(label, src_dir: Path, ext: str):
    """rattle build --incremental reprints after each stdin line. Time one edit rebuild."""
    samples = []
    model = src_dir / f"model.{ext}"
    original = model.read_text()
    try:
        for i in range(SAMPLES):
            out = WORK / f"{label}-incr-{i}"
            cmd = [
                str(RATTLE),
                "build",
                "--unproved",
                "--incremental",
                "--crate-name",
                label.replace("-", ""),
                "--output",
                str(out),
                *LIB_ARGS,
                f"{label.replace('-', '')}={src_dir / ('main.' + ext)},core,std",
            ]
            proc = subprocess.Popen(
                cmd,
                cwd=str(RATTLE_SRC),
                stdin=subprocess.PIPE,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
            )
            # First line builds the initial program.
            proc.stdin.write("\n")
            proc.stdin.flush()
            first = proc.stdout.readline()
            if first.strip() != "ok":
                err = proc.stderr.read()
                proc.kill()
                raise SystemExit(f"{label} incremental initial failed: {first!r} {err}")
            model.write_text(original + f"\n// incremental edit {i}\n")
            started = time.perf_counter()
            proc.stdin.write("\n")
            proc.stdin.flush()
            second = proc.stdout.readline()
            seconds = time.perf_counter() - started
            proc.stdin.close()
            proc.wait(timeout=60)
            model.write_text(original)
            if second.strip() != "ok":
                raise SystemExit(f"{label} incremental edit failed: {second!r}")
            samples.append(seconds)
            print(f"  {label} incremental {i}: {seconds:.3f}s", flush=True)
    finally:
        model.write_text(original)
    return summarize(samples)


def runtime(binary: Path):
    for _ in range(WARMUP):
        proc, _ = run([*PIN, str(binary), str(CORPUS)], timeout=60)
        if proc.returncode != 0:
            raise SystemExit(proc.stderr.decode())
    samples = []
    outputs = []
    for i in range(SAMPLES):
        proc, seconds = run([*PIN, str(binary), str(CORPUS)], timeout=60)
        if proc.returncode != 0:
            raise SystemExit(proc.stderr.decode())
        samples.append(seconds)
        outputs.append(proc.stdout)
        print(f"  run {binary.name} {i}: {seconds:.4f}s", flush=True)
    if len(set(outputs)) != 1:
        raise SystemExit(f"{binary} output changed across samples")
    return summarize(samples), outputs[0]


def loc(folder: Path, ext: str) -> dict:
    files = {}
    total = 0
    for path in sorted(folder.glob(f"*.{ext}")):
        n = sum(1 for _ in path.open())
        files[path.name] = n
        total += n
    return {"files": files, "total": total}


def main():
    RAW.mkdir(parents=True, exist_ok=True)
    LOGS.mkdir(parents=True, exist_ok=True)
    if WORK.exists():
        shutil.rmtree(WORK)
    WORK.mkdir()
    gen = subprocess.check_output(["python3", str(ROOT / "scripts" / "generate_log.py"), str(CORPUS)], text=True)
    (LOGS / "corpus.txt").write_text(gen)

    # L1 drop-in
    l1_out = WORK / "l1-dialect"
    proc, l1_seconds = run(
        rattle_build("logpulsel1", RUST_SRC / "main.rs", l1_out, release=True),
        cwd=str(RATTLE_SRC),
    )
    (LOGS / "l1-drop-in.stderr").write_bytes(proc.stderr)
    (LOGS / "l1-drop-in.stdout").write_bytes(proc.stdout)
    error_lines = [line for line in proc.stderr.decode().splitlines() if line.startswith("error:")]
    l1 = {
        "returncode": proc.returncode,
        "seconds": l1_seconds,
        "error_count": len(error_lines),
        "errors": error_lines,
        "stderr": proc.stderr.decode(),
    }

    print("cold builds", flush=True)
    builds = {
        "rustc_debug": time_builds("rustc-debug", lambda out: rustc_build(RUST_SRC / "main.rs", out, "debug")),
        "rustc_o3": time_builds("rustc-o3", lambda out: rustc_build(RUST_SRC / "main.rs", out, "o3")),
        "dialect_debug": time_builds(
            "dialect-debug", lambda out: rattle_build("lpdd", DIALECT_SRC / "main.rs", out, False)
        ),
        "dialect_o3": time_builds(
            "dialect-o3", lambda out: rattle_build("lpdo", DIALECT_SRC / "main.rs", out, True)
        ),
        "native_debug": time_builds(
            "native-debug", lambda out: rattle_build("lpnd", NATIVE_SRC / "main.rt", out, False)
        ),
        "native_o3": time_builds(
            "native-o3", lambda out: rattle_build("lpno", NATIVE_SRC / "main.rt", out, True)
        ),
    }

    print("incremental", flush=True)
    incremental = {
        "rustc_debug_rebuild": incremental_rustc(),
        "dialect_debug": incremental_rattle("dialect-incr", DIALECT_SRC, "rs"),
        "native_debug": incremental_rattle("native-incr", NATIVE_SRC, "rt"),
    }

    # Final O3 binaries for size and runtime.
    bins = {
        "rustc": WORK / "final-rustc",
        "dialect": WORK / "final-dialect",
        "native": WORK / "final-native",
    }
    for cmd, cwd in (
        (rustc_build(RUST_SRC / "main.rs", bins["rustc"], "o3"), None),
        (rattle_build("finald", DIALECT_SRC / "main.rs", bins["dialect"], True), str(RATTLE_SRC)),
        (rattle_build("finaln", NATIVE_SRC / "main.rt", bins["native"], True), str(RATTLE_SRC)),
    ):
        proc, _ = run(cmd, cwd=cwd)
        if proc.returncode != 0:
            raise SystemExit(proc.stderr.decode())

    sizes = {name: path.stat().st_size for name, path in bins.items()}
    print("runtime", flush=True)
    runs = {}
    outputs = {}
    for name, path in bins.items():
        summary, output = runtime(path)
        runs[name] = summary
        outputs[name] = output
        (RAW / f"logpulse-{name}.stdout").write_bytes(output)

    identical = outputs["rustc"] == outputs["dialect"] == outputs["native"]
    if not identical:
        raise SystemExit("logpulse outputs differ")

    # stderr identity on one run
    stderrs = {}
    for name, path in bins.items():
        proc, _ = run([*PIN, str(path), str(CORPUS)])
        stderrs[name] = proc.stderr.decode()
    stderr_identical = stderrs["rustc"] == stderrs["dialect"] == stderrs["native"]

    payload = {
        "corpus": gen.strip(),
        "l1": l1,
        "loc": {
            "rust": loc(RUST_SRC, "rs"),
            "dialect": loc(DIALECT_SRC, "rs"),
            "native": loc(NATIVE_SRC, "rt"),
        },
        "builds": builds,
        "incremental": incremental,
        "binary_bytes": sizes,
        "runtime_seconds": runs,
        "stdout_identical": identical,
        "stderr_identical": stderr_identical,
        "stderr": stderrs,
        "stdout_sha256": hashlib.sha256(outputs["rustc"]).hexdigest(),
        "rustc_flags_o3": RUST_O3,
        "rattle_o3": ["-O3", "--whole-program"],
        "warmup": WARMUP,
        "samples": SAMPLES,
        "pin": "taskset -c 0",
    }
    (RAW / "experiment_l.json").write_text(json.dumps(payload, indent=2) + "\n")
    print("identical", identical, "stderr", stderr_identical)
    print("wrote", RAW / "experiment_l.json")


if __name__ == "__main__":
    main()
