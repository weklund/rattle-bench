#!/usr/bin/env python3
"""Run Phase 6 N2 probes in Bazel proved mode and rattle --unproved."""

from __future__ import annotations

import json
import os
import signal
import subprocess
import time
from pathlib import Path

RATTLE_SRC = Path("/tmp/rattle-src/rattle")
RATTLE = RATTLE_SRC / "build" / "rattle"
RAW = Path("/workspace/results/phase6/raw")
LOGS = Path("/workspace/results/phase6/logs")
WORK = Path("/tmp/phase6-n2")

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

PROBES = [
    "n2_01_oob_index",
    "n2_02_signed_overflow",
    "n2_03_div_by_zero",
    "n2_04_false_ensures",
    "n2_05_proof_hole",
    "n2_06_non_termination",
    "n2_07_unsafe_raw_ptr",
    "n2_08_broken_caller_requires",
]


def run(cmd, cwd, log_stem, timeout):
    started = time.perf_counter()
    try:
        proc = subprocess.run(
            cmd,
            cwd=cwd,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            timeout=timeout,
        )
        timed_out = False
        code = proc.returncode
        stdout = proc.stdout.decode("utf-8", "replace")
        stderr = proc.stderr.decode("utf-8", "replace")
    except subprocess.TimeoutExpired as exc:
        timed_out = True
        code = None
        stdout = (exc.stdout or b"").decode("utf-8", "replace")
        stderr = (exc.stderr or b"").decode("utf-8", "replace") + "\nTIMEOUT"
    seconds = time.perf_counter() - started
    (LOGS / f"{log_stem}.cmd").write_text(" ".join(cmd) + "\n", encoding="utf-8")
    (LOGS / f"{log_stem}.stdout").write_text(stdout, encoding="utf-8")
    (LOGS / f"{log_stem}.stderr").write_text(stderr, encoding="utf-8")
    (LOGS / f"{log_stem}.meta").write_text(
        f"exit={code}\nseconds={seconds:.6f}\ntimed_out={timed_out}\n",
        encoding="utf-8",
    )
    return {
        "cmd": cmd,
        "exit": code,
        "seconds": seconds,
        "timed_out": timed_out,
        "stdout": stdout,
        "stderr": stderr,
    }


def first_error(text: str) -> str:
    for line in text.splitlines():
        if line.startswith("error:") or line.startswith("error["):
            return line
    for line in text.splitlines():
        if "error" in line.lower() and line.strip():
            return line
    return ""


def signal_name(code):
    if code is None:
        return None
    if code < 0:
        try:
            return signal.Signals(-code).name
        except ValueError:
            return str(-code)
    if code > 128:
        try:
            return signal.Signals(code - 128).name
        except ValueError:
            return None
    return None


def main() -> None:
    WORK.mkdir(parents=True, exist_ok=True)
    rows = []
    for name in PROBES:
        bazel = run(
            ["bazel", "build", f"//phase6_audit/{name}:{name}"],
            RATTLE_SRC,
            f"n2_{name}_bazel",
            timeout=180,
        )
        src = RATTLE_SRC / "phase6_audit" / name / "src" / "main.rt"
        out = WORK / name
        unproved = run(
            [
                str(RATTLE),
                "build",
                "--unproved",
                "--crate-name",
                name,
                "--output",
                str(out),
                *LIB_ARGS,
                f"{name}={src},core,std",
            ],
            RATTLE_SRC,
            f"n2_{name}_unproved_build",
            timeout=120,
        )
        runtime = None
        if unproved["exit"] == 0 and out.exists():
            runtime = run([str(out)], WORK, f"n2_{name}_unproved_run", timeout=3)
        row = {
            "probe": name,
            "bazel_exit": bazel["exit"],
            "bazel_seconds": bazel["seconds"],
            "bazel_timed_out": bazel["timed_out"],
            "bazel_first_error": first_error(bazel["stderr"] + "\n" + bazel["stdout"]),
            "unproved_build_exit": unproved["exit"],
            "unproved_build_seconds": unproved["seconds"],
            "unproved_build_first_error": first_error(unproved["stderr"] + "\n" + unproved["stdout"]),
            "unproved_run_exit": None if runtime is None else runtime["exit"],
            "unproved_run_seconds": None if runtime is None else runtime["seconds"],
            "unproved_run_timed_out": None if runtime is None else runtime["timed_out"],
            "unproved_run_signal": None if runtime is None else signal_name(runtime["exit"]),
            "unproved_run_stdout": None if runtime is None else runtime["stdout"],
            "unproved_run_stderr": None if runtime is None else runtime["stderr"],
        }
        rows.append(row)
        print(json.dumps({k: row[k] for k in row if not k.endswith("stdout") and not k.endswith("stderr")}))
    (RAW / "n2_probes.json").write_text(json.dumps(rows, indent=2) + "\n", encoding="utf-8")
    with (RAW / "n2_probes.csv").open("w", encoding="utf-8") as handle:
        handle.write(
            "probe,bazel_exit,bazel_seconds,bazel_first_error,unproved_build_exit,"
            "unproved_run_exit,unproved_run_signal,unproved_run_timed_out\n"
        )
        for row in rows:
            err = row["bazel_first_error"].replace(",", ";")
            handle.write(
                f"{row['probe']},{row['bazel_exit']},{row['bazel_seconds']:.3f},{err},"
                f"{row['unproved_build_exit']},{row['unproved_run_exit']},"
                f"{row['unproved_run_signal']},{row['unproved_run_timed_out']}\n"
            )


if __name__ == "__main__":
    main()
