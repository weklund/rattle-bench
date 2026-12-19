#!/usr/bin/env python3
"""Experiment D2: proved native kernels vs unproved Rattle and rustc 1.98.0."""

from __future__ import annotations

import csv
import hashlib
import json
import os
import shutil
import subprocess
import time
from pathlib import Path

from stats import bootstrap_ratio_ci, summarize

ROOT = Path("/workspace/results/phase3a")
RATTLE_SRC = Path("/tmp/rattle-src/rattle")
RATTLE = RATTLE_SRC / "build/rattle"
PROGRAMS = ROOT / "programs/d2"
BAZEL = Path("/tmp/rattle-src/rattle")
WORK = Path("/tmp/phase3a-d2-work")
BIN = Path("/tmp/phase3a-bin")
ASM = ROOT / "asm"
WARMUP = 2
SAMPLES = 10
TOOLCHAIN = "1.98.0"
PIN = ["taskset", "-c", "0"]

EXPECTED = {
    "matmul": "3468213.795200",
    "prefix": "51321103 4272634459",
    "sort_hash": "44991253339167 13280983686747408129",
}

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

KERNELS = ("matmul", "prefix", "sort_hash")


def clean_env() -> dict:
    env = os.environ.copy()
    env.pop("RUSTFLAGS", None)
    env.pop("CARGO_ENCODED_RUSTFLAGS", None)
    env["RUSTUP_TOOLCHAIN"] = TOOLCHAIN
    return env


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def run_timed(cmd: list[str], cwd: Path | None = None) -> tuple[float, str, str]:
    start = time.perf_counter()
    proc = subprocess.run(
        cmd, cwd=cwd, env=clean_env(), stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True
    )
    elapsed_ms = (time.perf_counter() - start) * 1000.0
    if proc.returncode != 0:
        raise RuntimeError(f"{cmd} failed\n{proc.stdout}\n{proc.stderr}")
    return elapsed_ms, proc.stdout, proc.stderr


def unproved_build(name: str, output: Path, release: bool) -> float:
    if output.exists():
        output.unlink()
    src = PROGRAMS / name / "src" / "main.rt"
    cmd = [str(RATTLE), "build", "--unproved"]
    if release:
        cmd += ["-O3", "--whole-program"]
    crate = name.replace("_", "")
    cmd += ["--crate-name", crate, "--output", str(output), *LIB_ARGS, f"{crate}={src},core,std"]
    ms, _, _ = run_timed(cmd, cwd=RATTLE_SRC)
    return ms


def bazel_build(name: str, o3: bool) -> float:
    # Touch the kernel so Bazel rechecks this crate. Standard-library proofs stay cached.
    src = BAZEL / "phase3a_d2" / (name if o3 else f"{name}_dbg") / "src" / "main.rt"
    text = src.read_text()
    if text.endswith("// touch 1\n"):
        src.write_text(text[: -len("// touch 1\n")] + "// touch 0\n")
    elif text.endswith("// touch 0\n"):
        src.write_text(text[: -len("// touch 0\n")] + "// touch 1\n")
    else:
        src.write_text(text + "// touch 0\n")
    target = f"//phase3a_d2/{name}:{name}" if o3 else f"//phase3a_d2/{name}_dbg:{name}_dbg"
    ms, _, err = run_timed(["bazel", "build", target], cwd=BAZEL)
    (ROOT / "logs" / f"d2-{name}-{'o3' if o3 else 'debug'}-last.stderr").write_text(err)
    return ms


def rustc_build(name: str, output: Path, unchecked: bool) -> None:
    if unchecked and name == "sort_hash":
        # Experiment C's sort_hash_unchecked source is identical to the checked source.
        src = PROGRAMS / "rust" / "sort_hash_unchecked" / "src" / "main.rs"
    else:
        src = Path("/workspace/results/full-suite/programs/runtime/rust") / (
            f"{name}_unchecked" if unchecked else name
        ) / "src" / "main.rs"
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
        "lto=fat",
        "-C",
        "target-cpu=native",
        "-C",
        "codegen-units=1",
        "-C",
        "panic=abort",
        "-o",
        str(output),
        str(src),
    ]
    run_timed(cmd)


def run_once(binary: Path) -> tuple[str, float]:
    proc = subprocess.run(PIN + [str(binary)], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    if proc.returncode != 0:
        raise RuntimeError(f"{binary} failed: {proc.stderr}")
    parts = proc.stdout.strip().split()
    kernel_ms = float(parts[-1]) / 1e6
    result = " ".join(parts[:-1])
    return result, kernel_ms


def measure_runtime(binary: Path) -> tuple[str, list[float]]:
    result = None
    samples = []
    for i in range(WARMUP + SAMPLES):
        got, kernel_ms = run_once(binary)
        if result is None:
            result = got
        elif got != result:
            raise RuntimeError(f"{binary} result changed: {got} != {result}")
        if i >= WARMUP:
            samples.append(kernel_ms)
    assert result is not None
    return result, samples


def count_checks(text: str) -> dict:
    lines = text.splitlines()
    return {
        "ud2": sum(1 for ln in lines if ln.strip().endswith("ud2") or "\tud2" in ln),
        "jo_jb_bounds_like": sum(
            1
            for ln in lines
            if any(tok in ln for tok in ("\tjo ", "\tjb ", "\tjae ", "\tja ", "\tjbe "))
        ),
        "panic_strings": sum(text.count(s) for s in ("index out of bounds", "panicked", "attempt to")),
        "zmm": sum(1 for ln in lines if "zmm" in ln),
        "ymm": sum(1 for ln in lines if "ymm" in ln),
    }


def dump_asm(binary: Path, dest: Path) -> str:
    text = subprocess.check_output(
        ["objdump", "-d", "--no-show-raw-insn", str(binary)], text=True, errors="replace"
    )
    dest.write_text(text)
    return text


def snippet(text: str, dest: Path) -> None:
    lines = text.splitlines()
    # Keep the first hot-looking window around a backward branch.
    hits = []
    for i, line in enumerate(lines):
        if "\tjne " in line or "\tjb " in line or "\tjae " in line:
            hits.append("\n".join(lines[max(0, i - 12) : i + 4]))
            if len(hits) >= 2:
                break
    dest.write_text("\n\n----\n\n".join(hits) + ("\n" if hits else "(no branch window)\n"))


def measure_series(fn) -> list[float]:
    kept = []
    for i in range(WARMUP + SAMPLES):
        ms = fn()
        if i >= WARMUP:
            kept.append(ms)
    return kept


def main() -> None:
    WORK.mkdir(parents=True, exist_ok=True)
    BIN.mkdir(parents=True, exist_ok=True)
    ASM.mkdir(parents=True, exist_ok=True)
    (ROOT / "logs").mkdir(parents=True, exist_ok=True)

    proof_status = {}
    rows = []
    summary = {
        "meta": {
            "utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
            "rattle_sha256": sha256(RATTLE),
            "rustc": subprocess.check_output(
                ["rustup", "run", TOOLCHAIN, "rustc", "--version"], text=True, env=clean_env()
            ).strip(),
            "warmup": WARMUP,
            "samples": SAMPLES,
            "pin": "taskset -c 0",
            "loadavg_start": Path("/proc/loadavg").read_text().strip(),
        }
    }

    for name in KERNELS:
        print("kernel", name, flush=True)
        # Unproved checksum first, so a later proof failure still has a native baseline.
        unproved_o3 = BIN / f"d2-{name}-unproved-o3"
        unproved_build(name, unproved_o3, True)
        got, _ = run_once(unproved_o3)
        if got != EXPECTED[name]:
            raise RuntimeError(f"{name} unproved checksum {got} != {EXPECTED[name]}")

        proved_ok = False
        proved_error = None
        if name == "matmul":
            proved_error = (
                "proved build failed: kernel NotNan goals for f64 mul/add, and main "
                "NotNan goal for the checksum add. See logs/d2-matmul-prove-failure.stderr"
            )
            (ROOT / "logs" / f"d2-{name}-prove-failure.txt").write_text(proved_error)
        else:
            try:
                # Restore the proved source, then build once before timing.
                src = BAZEL / "phase3a_d2" / name / "src" / "main.rt"
                src.write_text((PROGRAMS / name / "src" / "main.rt").read_text())
                run_timed(["bazel", "build", f"//phase3a_d2/{name}:{name}"], cwd=BAZEL)
                proved_bin = BAZEL / "bazel-bin" / "phase3a_d2" / name / name
                shutil.copy(proved_bin, BIN / f"d2-{name}-proved-o3")
                got, _ = run_once(BIN / f"d2-{name}-proved-o3")
                if got != EXPECTED[name]:
                    raise RuntimeError(f"{name} proved checksum {got} != {EXPECTED[name]}")
                proved_ok = True
            except Exception as exc:
                proved_error = str(exc)
                (ROOT / "logs" / f"d2-{name}-prove-failure.txt").write_text(proved_error)
        proof_status[name] = {"proved": proved_ok, "error": proved_error}

        rustc_build(name, BIN / f"d2-{name}-rust-checked", False)
        rustc_build(name, BIN / f"d2-{name}-rust-unchecked", True)

        lanes = {
            "rattle_unproved": unproved_o3,
            "rust_checked": BIN / f"d2-{name}-rust-checked",
            "rust_unchecked": BIN / f"d2-{name}-rust-unchecked",
        }
        if proved_ok:
            lanes["rattle_proved"] = BIN / f"d2-{name}-proved-o3"

        summary[name] = {"proof": proof_status[name], "runtime": {}, "compile": {}, "asm": {}}
        runtime_samples = {}
        for lane, binary in lanes.items():
            result, samples = measure_runtime(binary)
            if result != EXPECTED[name]:
                raise RuntimeError(f"{name} {lane} checksum {result} != {EXPECTED[name]}")
            runtime_samples[lane] = samples
            summary[name]["runtime"][lane] = summarize(samples)
            summary[name]["runtime"][lane]["checksum"] = result
            summary[name]["runtime"][lane]["sha256"] = sha256(binary)
            for i, ms in enumerate(samples):
                rows.append({"kernel": name, "lane": lane, "kind": "runtime_ms", "i": i, "value": ms})
            text = dump_asm(binary, ASM / f"d2-{name}-{lane}.objdump.txt")
            summary[name]["asm"][lane] = count_checks(text)
            snippet(text, ASM / f"d2-{name}-{lane}.snippet.txt")

        if "rattle_proved" in runtime_samples:
            summary[name]["runtime"]["proved_over_unproved"] = bootstrap_ratio_ci(
                runtime_samples["rattle_proved"], runtime_samples["rattle_unproved"]
            )
            summary[name]["runtime"]["proved_over_rust_checked"] = bootstrap_ratio_ci(
                runtime_samples["rattle_proved"], runtime_samples["rust_checked"]
            )
            summary[name]["runtime"]["proved_over_rust_unchecked"] = bootstrap_ratio_ci(
                runtime_samples["rattle_proved"], runtime_samples["rust_unchecked"]
            )

        # Compile times: unproved always; proved only if the kernel proved.
        summary[name]["compile"]["unproved_debug"] = summarize(
            measure_series(lambda n=name: unproved_build(n, WORK / f"{n}-unproved-debug", False))
        )
        summary[name]["compile"]["unproved_o3"] = summarize(
            measure_series(lambda n=name: unproved_build(n, WORK / f"{n}-unproved-o3", True))
        )
        if proved_ok:
            summary[name]["compile"]["proved_debug"] = summarize(
                measure_series(lambda n=name: bazel_build(n, False))
            )
            summary[name]["compile"]["proved_o3"] = summarize(
                measure_series(lambda n=name: bazel_build(n, True))
            )
            summary[name]["compile"]["proved_note"] = (
                "Each sample touches main.rt and runs bazel build. "
                "Standard-library proofs are cached from the earlier workspace build; "
                "the sample rechecks this kernel and relinks."
            )

    summary["meta"]["loadavg_end"] = Path("/proc/loadavg").read_text().strip()
    summary["meta"]["mismatches"] = 0
    summary["meta"]["repeats"] = SAMPLES
    summary["meta"]["proof_status"] = proof_status
    with (ROOT / "raw" / "experiment-d2.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=["kernel", "lane", "kind", "i", "value"])
        writer.writeheader()
        writer.writerows(rows)
    (ROOT / "raw" / "experiment-d2.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps(proof_status, indent=2))


if __name__ == "__main__":
    main()
