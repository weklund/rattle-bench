#!/usr/bin/env python3
"""Experiment K: compile and run 24 language probes on rustc, Rattle dialect, and native Rattle."""

from __future__ import annotations

import hashlib
import json
import os
import shutil
import subprocess
import time
from pathlib import Path

ROOT = Path("/workspace/results/phase5")
PROBES = ROOT / "probes"
RAW = ROOT / "raw"
LOGS = ROOT / "logs"
WORK = Path("/tmp/phase5-k")
RATTLE_SRC = Path("/tmp/rattle-src/rattle")
RATTLE = RATTLE_SRC / "build" / "rattle"
EXPECTED_SHA = "f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0"
EXPECTED_HEAD = "3237c1496bb7566637d2bacf51c67d8c984d4e56"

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


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 16), b""):
            digest.update(chunk)
    return digest.hexdigest()


def run(cmd, cwd=None, timeout=60, env=None):
    started = time.perf_counter()
    try:
        proc = subprocess.run(
            cmd,
            cwd=cwd,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            timeout=timeout,
            env=env,
            text=True,
        )
        return {
            "cmd": cmd,
            "returncode": proc.returncode,
            "stdout": proc.stdout,
            "stderr": proc.stderr,
            "seconds": time.perf_counter() - started,
            "timed_out": False,
        }
    except subprocess.TimeoutExpired as exc:
        return {
            "cmd": cmd,
            "returncode": None,
            "stdout": exc.stdout.decode() if isinstance(exc.stdout, bytes) else (exc.stdout or ""),
            "stderr": (exc.stderr.decode() if isinstance(exc.stderr, bytes) else (exc.stderr or ""))
            + "\nTIMEOUT",
            "seconds": time.perf_counter() - started,
            "timed_out": True,
        }


def rustc_cmd(src: Path, out: Path, extra=None):
    cmd = [
        "rustup",
        "run",
        "1.98.0",
        "rustc",
        "--edition",
        "2024",
        "-C",
        "opt-level=0",
        str(src),
        "-o",
        str(out),
    ]
    if extra:
        cmd[4:4] = extra
    return cmd


def rattle_build(crate: str, src: Path, out: Path, opt: str | None = None, tests: bool = False):
    cmd = [str(RATTLE), "build", "--unproved"]
    if opt:
        cmd.append(opt)
    if tests:
        cmd.append("--tests")
    cmd += ["--crate-name", crate, "--output", str(out), *LIB_ARGS, f"{crate}={src},core,std"]
    return cmd


def verify_setup():
    digest = sha256(RATTLE)
    head = subprocess.check_output(["git", "-C", str(RATTLE_SRC), "rev-parse", "HEAD"], text=True).strip()
    rustc = subprocess.check_output(["rustup", "run", "1.98.0", "rustc", "--version"], text=True).strip()
    if digest != EXPECTED_SHA:
        raise SystemExit(f"compiler sha mismatch: {digest}")
    if head != EXPECTED_HEAD:
        raise SystemExit(f"source head mismatch: {head}")
    return {"rattle_sha256": digest, "rattle_head": head, "rustc": rustc}


def compile_and_run(lane: str, probe: dict, src: Path, out: Path, work: Path):
    if lane == "rustc":
        compiled = run(rustc_cmd(src, out), timeout=60)
    else:
        crate = f"k{probe['id']}{lane[:2]}"
        compiled = run(rattle_build(crate, src, out), cwd=str(RATTLE_SRC), timeout=90)
    result = {
        "lane": lane,
        "source": str(src),
        "compile_pass": compiled["returncode"] == 0 and out.exists(),
        "compile_returncode": compiled["returncode"],
        "compile_seconds": compiled["seconds"],
        "compile_stdout": compiled["stdout"],
        "compile_stderr": compiled["stderr"],
        "run_pass": False,
        "run_returncode": None,
        "run_stdout": "",
        "run_stderr": "",
        "output_match": False,
    }
    if not result["compile_pass"]:
        return result
    args = []
    for arg in probe["args"]:
        if arg == "FILE":
            path = work / f"{probe['id']}_{lane}.txt"
            args.append(str(path))
        else:
            args.append(arg)
    ran = run(["taskset", "-c", "0", str(out), *args], timeout=20)
    result["run_returncode"] = ran["returncode"]
    result["run_stdout"] = ran["stdout"]
    result["run_stderr"] = ran["stderr"]
    result["run_pass"] = ran["returncode"] == 0
    result["output_match"] = ran["stdout"] == probe["expect"]
    return result


def negative_compile(lane: str, src: Path, out: Path):
    if lane == "rustc":
        compiled = run(rustc_cmd(src, out), timeout=40)
    else:
        crate = "neg" + src.stem.replace("_", "")[:20]
        compiled = run(rattle_build(crate, src, out), cwd=str(RATTLE_SRC), timeout=60)
    return {
        "lane": lane,
        "source": str(src),
        "compile_rejected": compiled["returncode"] != 0,
        "compile_returncode": compiled["returncode"],
        "compile_stdout": compiled["stdout"],
        "compile_stderr": compiled["stderr"],
    }


def build_interfaces(work: Path):
    """test-list takes one source file, so library crates are passed as interfaces."""
    folder = work / "iface"
    folder.mkdir(parents=True, exist_ok=True)
    specs = [
        ("core", "library/core/src/lib.rt", []),
        ("os", "library/os/src/lib.rt", ["core"]),
        ("access", "library/access/src/lib.rt", ["core", "os"]),
        ("global", "library/global/src/lib.rt", ["core"]),
        ("alloc", "library/alloc/src/lib.rt", ["core", "global"]),
        ("heap", "library/heap/src/lib.rt", ["core", "access", "os"]),
        ("std", "library/std/src/lib.rt", ["core", "access", "alloc", "global", "heap", "os"]),
    ]
    logs = []
    for name, root, deps in specs:
        cmd = [
            str(RATTLE),
            "interface",
            "--crate-name",
            name,
            "--library-crates",
            ",".join([name, *deps]) if deps else name,
            "--output",
            str(folder / f"{name}.rti"),
            "--codegen-output",
            str(folder / f"{name}.rtc"),
        ]
        for dep in deps:
            cmd += ["--interface", str(folder / f"{dep}.rti"), "--codegen-interface", str(folder / f"{dep}.rtc")]
        cmd.append(root)
        result = run(cmd, cwd=str(RATTLE_SRC), timeout=120)
        logs.append({"crate": name, "returncode": result["returncode"], "stderr": result["stderr"], "stdout": result["stdout"]})
        if result["returncode"] != 0:
            break
    return folder, logs


def test_attribute(lane: str, src: Path, work: Path, iface: Path):
    """Compile with the test harness where the toolchain has one, and list tests for Rattle."""
    record = {"lane": lane, "source": str(src)}
    if lane == "rustc":
        out = work / "k24_rustc_test"
        compiled = run(
            [
                "rustup",
                "run",
                "1.98.0",
                "rustc",
                "--edition",
                "2024",
                "--test",
                str(src),
                "-o",
                str(out),
            ],
            timeout=40,
        )
        record["compile_pass"] = compiled["returncode"] == 0
        record["compile_stderr"] = compiled["stderr"]
        if record["compile_pass"]:
            ran = run([str(out), "--exact", "adds"], timeout=20)
            record["run_stdout"] = ran["stdout"]
            record["run_stderr"] = ran["stderr"]
            record["run_pass"] = ran["returncode"] == 0 and "adds ... ok" in ran["stdout"]
        else:
            record["run_pass"] = False
        return record
    cmd = [str(RATTLE), "test-list", "--crate-name", "k24tests", "--output", str(work / f"k24_{lane}.tests")]
    for dep in ("core", "os", "access", "global", "alloc", "heap", "std"):
        cmd += ["--interface", str(iface / f"{dep}.rti"), "--codegen-interface", str(iface / f"{dep}.rtc")]
    cmd.append(str(src))
    listed = run(cmd, cwd=str(RATTLE_SRC), timeout=60)
    record["test_list_returncode"] = listed["returncode"]
    record["test_list_stdout"] = listed["stdout"]
    record["test_list_stderr"] = listed["stderr"]
    listing = work / f"k24_{lane}.tests"
    record["test_list_file"] = listing.read_text() if listing.exists() else ""
    record["test_list_pass"] = listed["returncode"] == 0 and "adds" in (record["test_list_file"] + listed["stdout"])
    return record


def main():
    RAW.mkdir(parents=True, exist_ok=True)
    LOGS.mkdir(parents=True, exist_ok=True)
    if WORK.exists():
        shutil.rmtree(WORK)
    WORK.mkdir(parents=True)
    setup = verify_setup()
    manifest = json.loads((PROBES / "manifest.json").read_text())
    rows = []
    for probe in manifest:
        name = f"{probe['id']}_{probe['slug']}"
        lanes = [
            ("rustc", PROBES / "rust" / f"{name}.rs"),
            ("dialect", PROBES / "dialect" / f"{name}.rs"),
        ]
        if probe["native"]:
            lanes.append(("native", PROBES / "native" / f"{name}.rt"))
        for lane, src in lanes:
            out = WORK / f"{name}_{lane}"
            result = compile_and_run(lane, probe, src, out, WORK)
            result["id"] = probe["id"]
            result["slug"] = probe["slug"]
            result["expect"] = probe["expect"]
            rows.append(result)
            status = "PASS" if result["compile_pass"] and result["run_pass"] and result["output_match"] else "FAIL"
            print(f"{probe['id']} {lane:8} {status}", flush=True)
            log = LOGS / f"k_{probe['id']}_{lane}.log"
            log.write_text(
                f"compile_rc={result['compile_returncode']}\n"
                f"--- compile stdout ---\n{result['compile_stdout']}"
                f"--- compile stderr ---\n{result['compile_stderr']}"
                f"--- run stdout ---\n{result['run_stdout']}"
                f"--- run stderr ---\n{result['run_stderr']}"
            )

    negatives = []
    for src in sorted((PROBES / "negative").iterdir()):
        if src.suffix == ".rs":
            lanes = ["rustc", "dialect"]
        else:
            lanes = ["native"]
        for lane in lanes:
            out = WORK / f"neg_{src.stem}_{lane}"
            record = negative_compile(lane, src, out)
            negatives.append(record)
            print(f"neg {src.name} {lane} rejected={record['compile_rejected']}", flush=True)
            (LOGS / f"k_neg_{src.stem}_{lane}.log").write_text(
                record["compile_stdout"] + record["compile_stderr"]
            )

    iface, iface_logs = build_interfaces(WORK)
    (RAW / "experiment_k_interfaces.json").write_text(json.dumps(iface_logs, indent=2) + "\n")
    tests = []
    for lane, src in (
        ("rustc", PROBES / "rust" / "24_tcp_and_test.rs"),
        ("dialect", PROBES / "dialect" / "24_tcp_and_test.rs"),
        ("native", PROBES / "native" / "24_tcp_and_test.rt"),
    ):
        record = test_attribute(lane, src, WORK, iface)
        tests.append(record)
        print(f"test-attr {lane} {record}", flush=True)

    payload = {"setup": setup, "probes": rows, "negatives": negatives, "test_attribute": tests}
    (RAW / "experiment_k.json").write_text(json.dumps(payload, indent=2) + "\n")

    # Compact CSV of pass/fail.
    lines = ["id,slug,lane,compile_pass,run_pass,output_match"]
    for row in rows:
        lines.append(
            f"{row['id']},{row['slug']},{row['lane']},{row['compile_pass']},{row['run_pass']},{row['output_match']}"
        )
    (RAW / "experiment_k.csv").write_text("\n".join(lines) + "\n")
    print("wrote", RAW / "experiment_k.json")


if __name__ == "__main__":
    main()
