#!/usr/bin/env python3
"""D2 incremental edit compile time: unproved --incremental vs proved bazel .dev."""

from __future__ import annotations

import json
import os
import subprocess
import time
from pathlib import Path

from stats import summarize

ROOT = Path("/workspace/results/phase3a")
RATTLE_SRC = Path("/tmp/rattle-src/rattle")
RATTLE = RATTLE_SRC / "build/rattle"
PROGRAMS = ROOT / "programs/d2"
WARMUP = 2
SAMPLES = 10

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
    return env


def toggle(path: Path) -> None:
    """Flip a constant that the kernel uses, so the edit changes codegen."""
    text = path.read_text()
    a = "0xC0FFEE01u64"
    b = "0xC0FFEE02u64"
    c = "0x123456789abcdef0u64"
    d = "0x123456789abcdef1u64"
    e = "((i * 17 + 3) % 100)"
    f = "((i * 17 + 4) % 100)"
    if a in text:
        path.write_text(text.replace(a, b, 1))
    elif b in text:
        path.write_text(text.replace(b, a, 1))
    elif c in text:
        path.write_text(text.replace(c, d, 1))
    elif d in text:
        path.write_text(text.replace(d, c, 1))
    elif e in text:
        path.write_text(text.replace(e, f, 1))
    elif f in text:
        path.write_text(text.replace(f, e, 1))
    else:
        raise RuntimeError(f"no edit site in {path}")


class Incremental:
    def __init__(self, name: str, src: Path, output: Path):
        crate = name.replace("_", "")
        cmd = [
            str(RATTLE),
            "build",
            "--unproved",
            "--incremental",
            "--crate-name",
            crate,
            "--output",
            str(output),
            *LIB_ARGS,
            f"{crate}={src},core,std",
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
                raise RuntimeError(f"incremental exited: {err}")
            if line.strip() == "ok":
                return
            if line.strip() == "failed":
                err = self.proc.stderr.read() if self.proc.stderr else ""
                raise RuntimeError(f"incremental failed: {err}")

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


def proved_dev(name: str) -> float:
    start = time.perf_counter()
    proc = subprocess.run(
        ["bazel", "run", f"//phase3a_d2/{name}:{name}.dev"],
        cwd=RATTLE_SRC,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    ms = (time.perf_counter() - start) * 1000.0
    if proc.returncode != 0:
        raise RuntimeError(proc.stdout + proc.stderr)
    return ms


def series(fn) -> list[float]:
    kept = []
    for i in range(WARMUP + SAMPLES):
        ms = fn()
        if i >= WARMUP:
            kept.append(ms)
    return kept


def main() -> None:
    summary = {
        "meta": {
            "warmup": WARMUP,
            "samples": SAMPLES,
            "edit": "toggle a constant the kernel reads, so codegen changes",
            "proved_incremental": "bazel run //phase3a_d2/NAME:NAME.dev rechecks proofs and does not link",
            "unproved_incremental": "rattle build --unproved --incremental, time from stdin line to ok",
        }
    }
    work = Path("/tmp/phase3a-d2-inc")
    work.mkdir(parents=True, exist_ok=True)
    for name in ("matmul", "prefix", "sort_hash"):
        src = work / f"{name}.rt"
        src.write_text((PROGRAMS / name / "src" / "main.rt").read_text())
        inc = Incremental(name, src, work / f"{name}-unproved")
        try:
            def unproved_edit(src=src, inc=inc):
                toggle(src)
                return inc.rebuild()

            summary.setdefault(name, {})["unproved_incremental"] = summarize(series(unproved_edit))
        finally:
            inc.close()
        if name != "matmul":
            proved_src = RATTLE_SRC / "phase3a_d2" / name / "src" / "main.rt"
            original = (PROGRAMS / name / "src" / "main.rt").read_text()
            proved_src.write_text(original)
            # Prime the .dev cache once.
            proved_dev(name)

            def proved_edit(proved_src=proved_src, name=name):
                toggle(proved_src)
                return proved_dev(name)

            summary[name]["proved_dev_incremental"] = summarize(series(proved_edit))
            proved_src.write_text(original)
    (ROOT / "raw" / "experiment-d2-incremental.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps({k: {lk: lv.get("median") if isinstance(lv, dict) else lv for lk, lv in v.items()} for k, v in summary.items() if k != "meta"}, indent=2))


if __name__ == "__main__":
    main()
