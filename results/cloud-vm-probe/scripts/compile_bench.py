#!/usr/bin/env python3
"""Compile-time benchmark: Rattle vs pinned rustc/cargo on the matched bank program."""

from __future__ import annotations

import csv
import json
import os
import shutil
import statistics
import subprocess
import time
from pathlib import Path

ROOT = Path("/tmp/rattle-src/rattle")
RATTLE = ROOT / "build/rattle"
OUT = Path("/workspace/results/cloud-vm-probe")
WORK = Path("/tmp/rattle-bench-compile")
WARMUP = 2
SAMPLES = 12
# Pin the Rust toolchain used for the matched cargo/rustc comparison.
# Default VM rustc is 1.83.0; zlib-rs 0.6.8 with feature avx512 needs a newer
# compiler, and Anthropic's zlib harness pins rustc 1.98.0.
RUST_TOOLCHAIN = "1.98.0"


def cargo_cmd(*args: str) -> list[str]:
    return ["rustup", "run", RUST_TOOLCHAIN, "cargo", *args]


def rustc_version_text() -> str:
    return subprocess.check_output(
        ["rustup", "run", RUST_TOOLCHAIN, "rustc", "--version", "--verbose"],
        text=True,
        env=clean_env(),
    )


def cargo_version_text() -> str:
    return subprocess.check_output(
        ["rustup", "run", RUST_TOOLCHAIN, "cargo", "--version", "--verbose"],
        text=True,
        env=clean_env(),
    )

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


def pct(sorted_vals: list[float], p: float) -> float:
    if not sorted_vals:
        raise ValueError("empty")
    if len(sorted_vals) == 1:
        return sorted_vals[0]
    k = (len(sorted_vals) - 1) * (p / 100.0)
    lo = int(k)
    hi = min(lo + 1, len(sorted_vals) - 1)
    frac = k - lo
    return sorted_vals[lo] * (1.0 - frac) + sorted_vals[hi] * frac


def summarize(values_ms: list[float]) -> dict:
    ordered = sorted(values_ms)
    return {
        "n": len(values_ms),
        "samples_ms": values_ms,
        "median_ms": statistics.median(values_ms),
        "p95_ms": pct(ordered, 95),
        "p99_ms": pct(ordered, 99),
        "min_ms": min(values_ms),
        "max_ms": max(values_ms),
        "mean_ms": statistics.mean(values_ms),
        "variance_ms2": statistics.variance(values_ms) if len(values_ms) > 1 else 0.0,
        "stdev_ms": statistics.stdev(values_ms) if len(values_ms) > 1 else 0.0,
    }


def clean_env() -> dict:
    env = os.environ.copy()
    # Keep the cargo/rustc comparison on the pinned toolchain and profile.
    env.pop("RUSTFLAGS", None)
    env.pop("CARGO_ENCODED_RUSTFLAGS", None)
    env["RUSTUP_TOOLCHAIN"] = RUST_TOOLCHAIN
    return env


def run_timed(cmd: list[str], cwd: Path | None = None, env: dict | None = None) -> float:
    start = time.perf_counter()
    proc = subprocess.run(
        cmd,
        cwd=cwd,
        env=env if env is not None else clean_env(),
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    elapsed_ms = (time.perf_counter() - start) * 1000.0
    if proc.returncode != 0:
        raise RuntimeError(
            f"command failed ({proc.returncode}): {' '.join(cmd)}\nstdout:\n{proc.stdout}\nstderr:\n{proc.stderr}"
        )
    return elapsed_ms


def rattle_cold(src: Path, output: Path) -> float:
    if output.exists():
        output.unlink()
    cmd = [
        str(RATTLE),
        "build",
        "--unproved",
        "--crate-name",
        "bank",
        "--output",
        str(output),
        *LIB_ARGS,
        f"bank={src},core,std",
    ]
    return run_timed(cmd, cwd=ROOT)


def cargo_cold(crate: Path) -> float:
    subprocess.run(
        cargo_cmd("clean"),
        cwd=crate,
        check=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        env=clean_env(),
    )
    return run_timed(cargo_cmd("build"), cwd=crate)


def cargo_incremental(crate: Path) -> float:
    return run_timed(cargo_cmd("build"), cwd=crate)


class RattleIncremental:
    def __init__(self, src: Path, output: Path):
        self.src = src
        self.output = output
        cmd = [
            str(RATTLE),
            "build",
            "--unproved",
            "--incremental",
            "--crate-name",
            "bank",
            "--output",
            str(output),
            *LIB_ARGS,
            f"bank={src},core,std",
        ]
        self.proc = subprocess.Popen(
            cmd,
            cwd=ROOT,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            bufsize=1,
            env=clean_env(),
        )
        self._wait_ok()

    def _wait_ok(self) -> None:
        assert self.proc.stdout is not None
        while True:
            line = self.proc.stdout.readline()
            if line == "":
                err = self.proc.stderr.read() if self.proc.stderr else ""
                raise RuntimeError(f"rattle incremental exited early: {err}")
            if line.strip() == "ok":
                return
            if line.strip() == "failed":
                err = self.proc.stderr.read() if self.proc.stderr else ""
                raise RuntimeError(f"rattle incremental failed: {err}")

    def rebuild(self) -> float:
        assert self.proc.stdin is not None
        start = time.perf_counter()
        self.proc.stdin.write("\n")
        self.proc.stdin.flush()
        self._wait_ok()
        return (time.perf_counter() - start) * 1000.0

    def close(self) -> None:
        if self.proc.stdin:
            self.proc.stdin.close()
        self.proc.terminate()
        try:
            self.proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            self.proc.kill()


def edit_bank(src: Path, n: int) -> None:
    text = src.read_text()
    # Toggle a one-line comment marker so the edit is a real source change.
    needle_a = "    let total: u64 = bank.accounts.iter().map(|a| a.cents).sum();"
    needle_b = "    let total: u64 = bank.accounts.iter().map(|a| a.cents).sum(); // bench"
    if needle_b in text:
        src.write_text(text.replace(needle_b, needle_a, 1))
    elif needle_a in text:
        src.write_text(text.replace(needle_a, needle_b, 1))
    else:
        raise RuntimeError(f"edit site missing in {src} at iteration {n}")


def main() -> None:
    WORK.mkdir(parents=True, exist_ok=True)
    rattle_src_dir = WORK / "rattle-bank"
    rust_crate = WORK / "rust-bank"
    if rattle_src_dir.exists():
        shutil.rmtree(rattle_src_dir)
    if rust_crate.exists():
        shutil.rmtree(rust_crate)
    (rattle_src_dir / "src").mkdir(parents=True)
    (rust_crate / "src").mkdir(parents=True)

    original = (ROOT / "tests/first_programs/bank/src/main.rt").read_text()
    rattle_src = rattle_src_dir / "src/main.rt"
    rattle_src.write_text(original)
    rust_src = rust_crate / "src/main.rs"
    rust_src.write_text(original.replace("#![dialect(Rust)]\n", ""))
    (rust_crate / "Cargo.toml").write_text(
        """[package]
name = "bank"
version = "0.1.0"
edition = "2021"

[profile.dev]
opt-level = 0
debug = true
"""
    )

    meta = {
        "utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "rattle_binary": str(RATTLE),
        "rattle_sha256": subprocess.check_output(["sha256sum", str(RATTLE)], text=True).split()[0],
        "rattle_flags": "build --unproved (dev/debug default; no -O3)",
        "rustc_toolchain": RUST_TOOLCHAIN,
        "rustc": rustc_version_text(),
        "cargo": cargo_version_text(),
        "rust_flags": "rustup run 1.98.0 cargo build (dev profile: opt-level=0, debug=true); no extra RUSTFLAGS",
        "program": "tests/first_programs/bank (matched dialect Rust / rustc)",
        "warmup": WARMUP,
        "samples": SAMPLES,
        "loadavg_start": Path("/proc/loadavg").read_text().strip(),
    }

    rows = []

    # Cold Rattle
    rattle_out = rattle_src_dir / "bank"
    for i in range(WARMUP):
        ms = rattle_cold(rattle_src, rattle_out)
        rows.append({"bench": "rattle_cold_debug", "phase": "warmup", "i": i, "ms": ms})
    rattle_cold_samples = []
    for i in range(SAMPLES):
        ms = rattle_cold(rattle_src, rattle_out)
        rattle_cold_samples.append(ms)
        rows.append({"bench": "rattle_cold_debug", "phase": "sample", "i": i, "ms": ms})

    # Cold Cargo
    for i in range(WARMUP):
        ms = cargo_cold(rust_crate)
        rows.append({"bench": "cargo_cold_debug", "phase": "warmup", "i": i, "ms": ms})
    cargo_cold_samples = []
    for i in range(SAMPLES):
        ms = cargo_cold(rust_crate)
        cargo_cold_samples.append(ms)
        rows.append({"bench": "cargo_cold_debug", "phase": "sample", "i": i, "ms": ms})

    # Incremental Rattle: keep process alive, edit one line, send rebuild
    inc_out = rattle_src_dir / "bank.incremental"
    inc = RattleIncremental(rattle_src, inc_out)
    try:
        for i in range(WARMUP):
            edit_bank(rattle_src, i)
            ms = inc.rebuild()
            rows.append({"bench": "rattle_incremental_edit", "phase": "warmup", "i": i, "ms": ms})
        rattle_inc_samples = []
        for i in range(SAMPLES):
            edit_bank(rattle_src, i)
            ms = inc.rebuild()
            rattle_inc_samples.append(ms)
            rows.append({"bench": "rattle_incremental_edit", "phase": "sample", "i": i, "ms": ms})
    finally:
        inc.close()

    # Incremental Cargo: first populate target/, then edit+rebuild
    cargo_incremental(rust_crate)
    for i in range(WARMUP):
        edit_bank(rust_src, i)
        ms = cargo_incremental(rust_crate)
        rows.append({"bench": "cargo_incremental_edit", "phase": "warmup", "i": i, "ms": ms})
    cargo_inc_samples = []
    for i in range(SAMPLES):
        edit_bank(rust_src, i)
        ms = cargo_incremental(rust_crate)
        cargo_inc_samples.append(ms)
        rows.append({"bench": "cargo_incremental_edit", "phase": "sample", "i": i, "ms": ms})

    summary = {
        "meta": meta,
        "rattle_cold_debug": summarize(rattle_cold_samples),
        "cargo_cold_debug": summarize(cargo_cold_samples),
        "rattle_incremental_edit": summarize(rattle_inc_samples),
        "cargo_incremental_edit": summarize(cargo_inc_samples),
        "rattle_cold_binary_bytes": rattle_out.stat().st_size if rattle_out.exists() else None,
        "rattle_incremental_binary_bytes": inc_out.stat().st_size if inc_out.exists() else None,
        "cargo_debug_binary_bytes": (rust_crate / "target/debug/bank").stat().st_size,
        "loadavg_end": Path("/proc/loadavg").read_text().strip(),
    }

    csv_path = OUT / "compile-bench.csv"
    with csv_path.open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=["bench", "phase", "i", "ms"])
        writer.writeheader()
        writer.writerows(rows)
    (OUT / "compile-bench.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps({k: summary[k] for k in summary if k != "meta"}, indent=2))


if __name__ == "__main__":
    main()
