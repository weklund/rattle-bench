#!/usr/bin/env python3
"""Experiment B: matched compile time at three crate scales."""

from __future__ import annotations

import csv
import json
import os
import shutil
import subprocess
import time
from pathlib import Path

from stats import summarize

ROOT = Path("/workspace/results/full-suite")
RATTLE_SRC = Path("/tmp/rattle-src/rattle")
RATTLE = RATTLE_SRC / "build/rattle"
PROGRAMS = ROOT / "programs/compile"
WORK = Path("/tmp/full-suite-compile")
WARMUP = 2
SAMPLES = 10
TOOLCHAIN = "1.98.0"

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


def clean_env() -> dict:
    env = os.environ.copy()
    env.pop("RUSTFLAGS", None)
    env.pop("CARGO_ENCODED_RUSTFLAGS", None)
    env["RUSTUP_TOOLCHAIN"] = TOOLCHAIN
    return env


def run_timed(cmd: list[str], cwd: Path | None = None) -> float:
    start = time.perf_counter()
    proc = subprocess.run(cmd, cwd=cwd, env=clean_env(), stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    elapsed_ms = (time.perf_counter() - start) * 1000.0
    if proc.returncode != 0:
        raise RuntimeError(f"{cmd} failed\n{proc.stdout}\n{proc.stderr}")
    return elapsed_ms


def rattle_build(src_dir: Path, output: Path, release: bool) -> float:
    if output.exists():
        output.unlink()
    cmd = [str(RATTLE), "build", "--unproved"]
    if release:
        cmd += ["-O3", "--whole-program"]
    cmd += ["--crate-name", "prog", "--output", str(output), *LIB_ARGS, f"prog={src_dir / 'main.rs'},core,std"]
    return run_timed(cmd, cwd=RATTLE_SRC)


def cargo_build(crate: Path, release: bool, clean: bool) -> float:
    if clean:
        subprocess.run(
            ["rustup", "run", TOOLCHAIN, "cargo", "clean"],
            cwd=crate,
            env=clean_env(),
            check=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        )
    cmd = ["rustup", "run", TOOLCHAIN, "cargo", "build"]
    if release:
        cmd.append("--release")
    return run_timed(cmd, cwd=crate)


def rustc_build(src_dir: Path, output: Path, release: bool) -> float:
    if output.exists():
        output.unlink()
    cmd = ["rustup", "run", TOOLCHAIN, "rustc", "--edition", "2021", "-o", str(output), str(src_dir / "main.rs")]
    if release:
        cmd[3:3] = []  # keep command simple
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
            str(output),
            str(src_dir / "main.rs"),
        ]
    else:
        cmd = [
            "rustup",
            "run",
            TOOLCHAIN,
            "rustc",
            "--edition",
            "2021",
            "-C",
            "opt-level=0",
            "-C",
            "debuginfo=2",
            "-o",
            str(output),
            str(src_dir / "main.rs"),
        ]
    return run_timed(cmd, cwd=src_dir)


def binary_stdout(path: Path) -> str:
    proc = subprocess.run([str(path)], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    if proc.returncode != 0:
        raise RuntimeError(f"{path} failed: {proc.stderr}")
    return proc.stdout.strip()


class RattleIncremental:
    def __init__(self, src_dir: Path, output: Path):
        cmd = [
            str(RATTLE),
            "build",
            "--unproved",
            "--incremental",
            "--crate-name",
            "prog",
            "--output",
            str(output),
            *LIB_ARGS,
            f"prog={src_dir / 'main.rs'},core,std",
        ]
        self.proc = subprocess.Popen(
            cmd,
            cwd=RATTLE_SRC,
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
                raise RuntimeError(f"rattle incremental exited: {err}")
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


def edit_leaf(path: Path, n: int) -> None:
    text = path.read_text()
    a = "pub const SEED: u64 = 0x1234_5678_9ABC_DEF0;"
    b = "pub const SEED: u64 = 0x1234_5678_9ABC_DEF1;"
    if b in text:
        path.write_text(text.replace(b, a, 1))
    elif a in text:
        path.write_text(text.replace(a, b, 1))
    else:
        raise RuntimeError(f"edit site missing in {path} at {n}")


def copy_tree(src: Path, dst: Path) -> None:
    if dst.exists():
        shutil.rmtree(dst)
    shutil.copytree(src, dst)


def measure_series(fn, warmup: int, samples: int) -> tuple[list[dict], list[float]]:
    rows = []
    kept = []
    for i in range(warmup):
        rows.append({"phase": "warmup", "i": i, "ms": fn()})
    for i in range(samples):
        ms = fn()
        kept.append(ms)
        rows.append({"phase": "sample", "i": i, "ms": ms})
    return rows, kept


def main() -> None:
    WORK.mkdir(parents=True, exist_ok=True)
    all_rows = []
    summary = {
        "meta": {
            "utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
            "rattle_sha256": subprocess.check_output(["sha256sum", str(RATTLE)], text=True).split()[0],
            "rustc": subprocess.check_output(
                ["rustup", "run", TOOLCHAIN, "rustc", "--version", "--verbose"], text=True, env=clean_env()
            ),
            "warmup": WARMUP,
            "samples": SAMPLES,
            "edit": "toggle leaf::SEED between ...DEF0 and ...DEF1; stdout must change",
            "loadavg_start": Path("/proc/loadavg").read_text().strip(),
        }
    }

    for scale in ("small", "medium", "large"):
        print("scale", scale, flush=True)
        src_rattle = WORK / scale / "rattle"
        src_rust_mod = WORK / scale / "rust-src"
        crate = WORK / scale / "cargo"
        copy_tree(PROGRAMS / scale / "rattle", src_rattle)
        copy_tree(PROGRAMS / scale / "rust" / "src", src_rust_mod)
        copy_tree(PROGRAMS / scale / "rust", crate)

        expected = None

        def check(path: Path) -> None:
            nonlocal expected
            got = binary_stdout(path)
            if expected is None:
                expected = got
            elif got != expected:
                raise RuntimeError(f"{scale} output mismatch {path}: {got} != {expected}")

        # Cold debug
        rattle_out = WORK / scale / "rattle-debug"
        rows, kept = measure_series(lambda: rattle_build(src_rattle, rattle_out, False), WARMUP, SAMPLES)
        check(rattle_out)
        for row in rows:
            all_rows.append({"scale": scale, "lane": "rattle_cold_debug", **row})
        summary.setdefault(scale, {})["rattle_cold_debug"] = summarize(kept)
        summary[scale]["rattle_debug_bytes"] = rattle_out.stat().st_size

        rows, kept = measure_series(lambda: cargo_build(crate, False, True), WARMUP, SAMPLES)
        check(crate / "target/debug" / scale)
        for row in rows:
            all_rows.append({"scale": scale, "lane": "cargo_cold_debug", **row})
        summary[scale]["cargo_cold_debug"] = summarize(kept)
        summary[scale]["cargo_debug_bytes"] = (crate / "target/debug" / scale).stat().st_size

        rustc_out = WORK / scale / "rustc-debug"
        rows, kept = measure_series(lambda: rustc_build(src_rust_mod, rustc_out, False), WARMUP, SAMPLES)
        check(rustc_out)
        for row in rows:
            all_rows.append({"scale": scale, "lane": "rustc_cold_debug", **row})
        summary[scale]["rustc_cold_debug"] = summarize(kept)
        summary[scale]["rustc_debug_bytes"] = rustc_out.stat().st_size

        # Cold release / O3
        rattle_rel = WORK / scale / "rattle-o3"
        rows, kept = measure_series(lambda: rattle_build(src_rattle, rattle_rel, True), WARMUP, SAMPLES)
        check(rattle_rel)
        for row in rows:
            all_rows.append({"scale": scale, "lane": "rattle_cold_o3", **row})
        summary[scale]["rattle_cold_o3"] = summarize(kept)
        summary[scale]["rattle_o3_bytes"] = rattle_rel.stat().st_size

        rows, kept = measure_series(lambda: cargo_build(crate, True, True), WARMUP, SAMPLES)
        check(crate / "target/release" / scale)
        for row in rows:
            all_rows.append({"scale": scale, "lane": "cargo_cold_release", **row})
        summary[scale]["cargo_cold_release"] = summarize(kept)
        summary[scale]["cargo_release_bytes"] = (crate / "target/release" / scale).stat().st_size

        rustc_rel = WORK / scale / "rustc-release"
        rows, kept = measure_series(lambda: rustc_build(src_rust_mod, rustc_rel, True), WARMUP, SAMPLES)
        check(rustc_rel)
        for row in rows:
            all_rows.append({"scale": scale, "lane": "rustc_cold_release", **row})
        summary[scale]["rustc_cold_release"] = summarize(kept)
        summary[scale]["rustc_release_bytes"] = rustc_rel.stat().st_size

        # Incremental: real codegen-changing edit
        before = binary_stdout(rattle_out)
        edit_leaf(src_rattle / "leaf.rs", 0)
        rattle_build(src_rattle, rattle_out, False)
        after = binary_stdout(rattle_out)
        if before == after:
            raise RuntimeError(f"{scale}: leaf edit did not change Rattle stdout")
        # restore original seed for a clean incremental start
        (src_rattle / "leaf.rs").write_text((PROGRAMS / scale / "rattle" / "leaf.rs").read_text())
        (src_rust_mod / "leaf.rs").write_text((PROGRAMS / scale / "rust" / "src" / "leaf.rs").read_text())
        shutil.copy(src_rust_mod / "leaf.rs", crate / "src" / "leaf.rs")

        inc_out = WORK / scale / "rattle-inc"
        inc = RattleIncremental(src_rattle, inc_out)
        try:
            kept = []
            for i in range(WARMUP + SAMPLES):
                edit_leaf(src_rattle / "leaf.rs", i)
                ms = inc.rebuild()
                phase = "warmup" if i < WARMUP else "sample"
                idx = i if i < WARMUP else i - WARMUP
                all_rows.append({"scale": scale, "lane": "rattle_incremental_edit", "phase": phase, "i": idx, "ms": ms})
                if phase == "sample":
                    kept.append(ms)
            summary[scale]["rattle_incremental_edit"] = summarize(kept)
            summary[scale]["rattle_incremental_bytes"] = inc_out.stat().st_size
            summary[scale]["rattle_incremental_stdout"] = binary_stdout(inc_out)
        finally:
            inc.close()

        cargo_build(crate, False, False)
        kept = []
        for i in range(WARMUP + SAMPLES):
            edit_leaf(crate / "src" / "leaf.rs", i)
            ms = cargo_build(crate, False, False)
            phase = "warmup" if i < WARMUP else "sample"
            idx = i if i < WARMUP else i - WARMUP
            all_rows.append({"scale": scale, "lane": "cargo_incremental_edit", "phase": phase, "i": idx, "ms": ms})
            if phase == "sample":
                kept.append(ms)
        summary[scale]["cargo_incremental_edit"] = summarize(kept)
        summary[scale]["cargo_incremental_stdout"] = binary_stdout(crate / "target/debug" / scale)
        if summary[scale]["rattle_incremental_stdout"] != summary[scale]["cargo_incremental_stdout"]:
            raise RuntimeError(f"{scale}: incremental stdout diverged")

        summary[scale]["stdout_original"] = expected

    summary["meta"]["loadavg_end"] = Path("/proc/loadavg").read_text().strip()
    with (ROOT / "experiment-b.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=["scale", "lane", "phase", "i", "ms"])
        writer.writeheader()
        writer.writerows(all_rows)
    (ROOT / "experiment-b.json").write_text(json.dumps(summary, indent=2) + "\n")
    print("wrote experiment B")


if __name__ == "__main__":
    main()
