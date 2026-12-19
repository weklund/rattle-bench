#!/usr/bin/env python3
"""Build and bench Phase 4 experiments H, I, and J."""

from __future__ import annotations

import csv
import hashlib
import json
import os
import shutil
import subprocess
import time
from pathlib import Path

from stats import bootstrap_ratio_ci, geomean, summarize

ROOT = Path("/workspace/results/phase4")
RATTLE_SRC = Path("/tmp/rattle-src/rattle")
RATTLE = RATTLE_SRC / "build/rattle"
BIN = Path("/tmp/phase4-bin")
PROGRAMS = ROOT / "programs"
WARMUP = 2
SAMPLES = 10
TOOLCHAIN = "1.98.0"
PIN = ["taskset", "-c", "0"]
RUST_FLAGS = [
    "-C", "opt-level=3",
    "-C", "lto=fat",
    "-C", "target-cpu=native",
    "-C", "codegen-units=1",
    "-C", "panic=abort",
]
LIB_ARGS = [
    "--library-crates", "core,os,access,heap,global,alloc,std",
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


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def run(cmd, cwd=None, env=None) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, cwd=cwd, env=env or clean_env(), stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)


def build_rattle(name: str, src: Path, whole: bool) -> Path:
    out = BIN / name
    crate = name.replace("-", "").replace("_", "")
    cmd = [str(RATTLE), "build", "--unproved", "-O3"]
    if whole:
        cmd.append("--whole-program")
    cmd += ["--crate-name", crate, "--output", str(out), *LIB_ARGS, f"{crate}={src},core,std"]
    proc = run(cmd, cwd=RATTLE_SRC)
    (ROOT / "logs" / f"build-{name}.txt").write_text(proc.stdout + "\n" + proc.stderr)
    if proc.returncode != 0:
        raise RuntimeError(f"rattle {name} failed\n{proc.stderr}")
    return out


def build_rust(name: str, src: Path, extra: list[str] | None = None, target: str | None = None) -> Path:
    out = BIN / name
    flags = list(RUST_FLAGS)
    if target:
        # Replace target-cpu=native with an explicit target feature set.
        flags = [f for f in flags if f != "target-cpu=native" and f != "-C"]
        rebuilt = []
        skip = False
        src_flags = list(RUST_FLAGS)
        i = 0
        while i < len(src_flags):
            if src_flags[i] == "-C" and i + 1 < len(src_flags) and src_flags[i + 1] == "target-cpu=native":
                i += 2
                continue
            rebuilt.append(src_flags[i])
            i += 1
        flags = rebuilt + ["-C", f"target-cpu={target}"]
    if extra:
        flags += extra
    cmd = ["rustup", "run", TOOLCHAIN, "rustc", "--edition", "2021", *flags, "-o", str(out), str(src)]
    proc = run(cmd)
    if proc.returncode != 0:
        raise RuntimeError(f"rustc {name} failed\n{proc.stderr}")
    return out


def bench(binary: Path, args: list[str] | None = None) -> dict:
    args = args or []
    samples = []
    walls = []
    result = None
    for i in range(WARMUP + SAMPLES):
        start = time.perf_counter()
        proc = subprocess.run(PIN + [str(binary), *args], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        wall_ms = (time.perf_counter() - start) * 1000.0
        if proc.returncode != 0:
            raise RuntimeError(f"{binary} failed: {proc.stderr}")
        parts = proc.stdout.strip().split()
        kernel_ms = float(parts[-1]) / 1e6
        got = " ".join(parts[:-1])
        if result is None:
            result = got
        elif got != result:
            raise RuntimeError(f"{binary} result changed {got} != {result}")
        if i >= WARMUP:
            samples.append(kernel_ms)
            walls.append(wall_ms)
    return {
        "result": result,
        "kernel_ms": summarize(samples),
        "wall_ms": summarize(walls),
        "sha256": sha256(binary),
        "bytes": binary.stat().st_size,
        "path": str(binary),
    }


def text_info(binary: Path) -> dict:
    proc = subprocess.run(["objdump", "-h", str(binary)], stdout=subprocess.PIPE, text=True, check=True)
    size = None
    align = None
    for line in proc.stdout.splitlines():
        parts = line.split()
        if len(parts) >= 3 and parts[1] == ".text":
            size = int(parts[2], 16)
        if "2**" in line and size is not None and align is None:
            align = line.strip().split()[-1]
    text = subprocess.run(["objdump", "-s", "-j", ".text", str(binary)], stdout=subprocess.PIPE, check=True).stdout
    return {"text_bytes": size, "align": align, "text_sha256": hashlib.sha256(text).hexdigest()}


def disasm_counts(binary: Path, label: str) -> dict:
    proc = subprocess.run(["objdump", "-d", str(binary)], stdout=subprocess.PIPE, text=True, check=True)
    text = proc.stdout
    (ROOT / "asm" / f"{label}.objdump.txt").write_text(text)
    lines = text.splitlines()
    # Keep a short excerpt around the first dense arithmetic region for the report.
    excerpt = []
    for line in lines:
        if any(tok in line for tok in ("jo ", "ymm", "xmm", "crc32", "pclmul", "sha256")):
            excerpt.append(line)
        if len(excerpt) >= 40:
            break
    (ROOT / "asm" / f"{label}.snippet.txt").write_text("\n".join(excerpt) + "\n")
    jo = sum(1 for line in lines if "\tjo " in line or line.strip().startswith("jo "))
    ymm = sum(1 for line in lines if "%ymm" in line)
    xmm = sum(1 for line in lines if "%xmm" in line)
    crc = sum(1 for line in lines if "crc32" in line)
    pclmul = sum(1 for line in lines if "pclmul" in line)
    sha = sum(1 for line in lines if "sha256" in line)
    bounds = 0
    for idx, line in enumerate(lines):
        if "panic_bounds_check" in line or "_panic" in line and "call" in line:
            # Count a preceding conditional branch in the previous 6 lines as a bounds check.
            window = lines[max(0, idx - 6) : idx]
            if any((" j" in w or w.strip().startswith("j")) and "jmp" not in w for w in window):
                bounds += 1
    return {
        "jo": jo,
        "ymm": ymm,
        "xmm": xmm,
        "crc32": crc,
        "pclmul": pclmul,
        "sha256": sha,
        "bounds_panic_sites": bounds,
        "lines": len(lines),
    }


def record_lane(summary: dict, rows: list, experiment: str, workload: str, lane: str, measured: dict) -> None:
    summary.setdefault(experiment, {}).setdefault(workload, {})[lane] = measured
    for i, (k, w) in enumerate(zip(measured["kernel_ms"]["samples"], measured["wall_ms"]["samples"])):
        rows.append({
            "experiment": experiment,
            "workload": workload,
            "lane": lane,
            "repeat": i,
            "kernel_ms": k,
            "wall_ms": w,
            "result": measured["result"],
        })


def expect_same(summary_workload: dict, workload: str) -> None:
    results = []
    for lane, rec in summary_workload.items():
        if isinstance(rec, dict) and "result" in rec:
            results.append((lane, rec["result"]))
    if not results:
        return
    base = results[0][1]
    for lane, got in results:
        if got != base:
            raise RuntimeError(f"{workload} {lane} {got} != {base}")


def codec_run(binary: Path, task: str, level: int, paths: list[Path], out_dir: Path) -> list[dict]:
    out_dir.mkdir(parents=True, exist_ok=True)
    args = PIN + [str(binary), task, str(level)]
    for path in paths:
        args += [str(path.stat().st_size), str(path)]
    proc = subprocess.run(args, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if proc.returncode != 0:
        raise RuntimeError(f"{binary.name} {task} failed: {proc.stderr.decode(errors='replace')}")
    lines = [ln for ln in proc.stderr.decode().splitlines() if ln.strip()]
    if len(lines) != len(paths):
        raise RuntimeError(f"{binary.name} lines {lines!r}")
    offset = 0
    rows = []
    blob = proc.stdout
    for path, line in zip(paths, lines):
        ns, length_s = line.split()
        length = int(length_s)
        chunk = blob[offset:offset + length]
        offset += length
        dest = out_dir / path.name
        dest.write_bytes(chunk)
        rows.append({"file": path.name, "ns": int(ns), "bytes": length, "path": dest})
    if offset != len(blob):
        raise RuntimeError("leftover stdout")
    return rows


def bench_codec(name: str, binary: Path, corpus: list[Path], common: dict[str, Path], level: int) -> dict:
    # Roundtrip own stream and common stream once.
    own = codec_run(binary, "compress-zlib", level, corpus, Path("/tmp/phase4-zlib") / name / "own")
    mismatches = 0
    compressed = 0
    for src, row in zip(corpus, own):
        compressed += row["bytes"]
        decoded = codec_run(binary, "decompress-zlib", level, [row["path"]], Path("/tmp/phase4-zlib") / name / "rt" / src.name)
        if decoded[0]["path"].read_bytes() != src.read_bytes():
            mismatches += 1
        decoded_c = codec_run(binary, "decompress-zlib", level, [common[src.name]], Path("/tmp/phase4-zlib") / name / "crt" / src.name)
        if decoded_c[0]["path"].read_bytes() != src.read_bytes():
            mismatches += 1
    if mismatches:
        raise RuntimeError(f"{name} mismatches {mismatches}")
    summary = {"compressed_bytes": compressed, "mismatches": 0}
    for task, paths in (
        ("compress-zlib", corpus),
        ("decompress-zlib", [common[p.name] for p in corpus]),
    ):
        for _ in range(WARMUP):
            codec_run(binary, task, level, paths, Path("/tmp/phase4-zlib") / name / "scratch")
        kept = {p.name: [] for p in corpus}
        for _ in range(SAMPLES):
            measured = codec_run(binary, task, level, paths, Path("/tmp/phase4-zlib") / name / "scratch")
            for item, src in zip(measured, corpus):
                raw = src.stat().st_size
                kept[src.name].append((raw / (1024 * 1024)) / (item["ns"] / 1e9))
        medians = []
        files = {}
        for file_name, vals in kept.items():
            files[file_name] = summarize(vals)
            medians.append(files[file_name]["median"])
        summary[task] = {"geomean_mib_s": geomean(medians), "files": files}
    return summary


def main() -> None:
    BIN.mkdir(parents=True, exist_ok=True)
    (ROOT / "logs").mkdir(parents=True, exist_ok=True)
    (ROOT / "asm").mkdir(parents=True, exist_ok=True)
    rows = []
    summary = {
        "meta": {
            "utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
            "rustc": run(["rustup", "run", TOOLCHAIN, "rustc", "--version"]).stdout.strip(),
            "rattle_sha256": sha256(RATTLE),
            "warmup": WARMUP,
            "samples": SAMPLES,
            "repeats": SAMPLES,
            "pin": "taskset -c 0",
            "rust_flags": "-C opt-level=3 -C lto=fat -C target-cpu=native -C codegen-units=1 -C panic=abort",
        }
    }

    # ----- H builds -----
    h_bins = {}
    h_bins["h1_rattle_slice_checked"] = build_rattle("h1-rattle-slice-checked", PROGRAMS / "h1/slice_checked.rs", True)
    h_bins["h1_rattle_vec_checked"] = build_rattle("h1-rattle-vec-checked", PROGRAMS / "h1/vec_checked.rs", True)
    h_bins["h1_rattle_slice_wrapping"] = build_rattle("h1-rattle-slice-wrapping", PROGRAMS / "h1/slice_wrapping.rs", True)
    h_bins["h1_rattle_native_checked"] = build_rattle("h1-rattle-native-checked", PROGRAMS / "h1/native_checked.rt", True)
    h_bins["h1_rattle_native_wrapping"] = build_rattle("h1-rattle-native-wrapping", PROGRAMS / "h1/native_wrapping.rt", True)
    h_bins["h1_rust_slice"] = build_rust("h1-rust-slice", PROGRAMS / "h1/slice_checked.rs")
    h_bins["h1_rust_slice_ov"] = build_rust("h1-rust-slice-ov", PROGRAMS / "h1/slice_checked.rs", ["-C", "overflow-checks=on"])
    h_bins["h1_rust_vec_ov"] = build_rust("h1-rust-vec-ov", PROGRAMS / "h1/vec_checked.rs", ["-C", "overflow-checks=on"])
    proved_h1 = Path("/tmp/phase4-bin/h1-rattle-proved")
    bazel_h1 = RATTLE_SRC / "bazel-bin/phase4_h1/h1"
    if bazel_h1.exists():
        shutil.copy(bazel_h1, proved_h1)
        proved_h1.chmod(0o755)
        h_bins["h1_rattle_proved"] = proved_h1

    h_bins["h2_rattle_slice_checked"] = build_rattle("h2-rattle-slice-checked", PROGRAMS / "h2/slice_checked.rs", True)
    h_bins["h2_rattle_vec_checked"] = build_rattle("h2-rattle-vec-checked", PROGRAMS / "h2/vec_checked.rs", True)
    h_bins["h2_rattle_slice_wrapping"] = build_rattle("h2-rattle-slice-wrapping", PROGRAMS / "h2/slice_wrapping.rs", True)
    h_bins["h2_rattle_native_checked"] = build_rattle("h2-rattle-native-checked", PROGRAMS / "h2/native_checked.rt", True)
    h_bins["h2_rust_slice"] = build_rust("h2-rust-slice", PROGRAMS / "h2/slice_checked.rs")
    h_bins["h2_rust_slice_ov"] = build_rust("h2-rust-slice-ov", PROGRAMS / "h2/slice_checked.rs", ["-C", "overflow-checks=on"])
    bazel_h2 = RATTLE_SRC / "bazel-bin/phase4_h2/h2"
    if bazel_h2.exists():
        proved_h2 = BIN / "h2-rattle-proved"
        shutil.copy(bazel_h2, proved_h2)
        proved_h2.chmod(0o755)
        h_bins["h2_rattle_proved"] = proved_h2

    for lane, binary in h_bins.items():
        workload = "h1" if lane.startswith("h1_") else "h2"
        print("bench", lane, flush=True)
        measured = bench(binary)
        measured["asm"] = disasm_counts(binary, lane)
        measured["text"] = text_info(binary)
        record_lane(summary, rows, "H", workload, lane, measured)
    expect_same(summary["H"]["h1"], "h1")
    expect_same(summary["H"]["h2"], "h2")

    # text identity of proved vs unproved native, when both exist
    if "h1_rattle_proved" in h_bins:
        summary["H"]["h1"]["proved_text_sha256"] = summary["H"]["h1"]["h1_rattle_proved"]["text"]["text_sha256"]
        summary["H"]["h1"]["unproved_native_text_sha256"] = summary["H"]["h1"]["h1_rattle_native_checked"]["text"]["text_sha256"]
        summary["H"]["h1"]["proved_unproved_text_identical"] = (
            summary["H"]["h1"]["proved_text_sha256"] == summary["H"]["h1"]["unproved_native_text_sha256"]
        )

    # ----- I builds -----
    i_bins = {}
    i_bins["utf8_rattle_o3"] = build_rattle("utf8-rattle-o3", PROGRAMS / "i1/utf8.rs", False)
    i_bins["utf8_rattle_wp"] = build_rattle("utf8-rattle-wp", PROGRAMS / "i1/utf8.rs", True)
    i_bins["utf8_rust"] = build_rust("utf8-rust", PROGRAMS / "i1/utf8.rs")
    i_bins["prefix_rattle_o3"] = build_rattle("prefix-rattle-o3", PROGRAMS / "i1/prefix.rs", False)
    i_bins["prefix_rattle_wp"] = build_rattle("prefix-rattle-wp", PROGRAMS / "i1/prefix.rs", True)
    i_bins["prefix_rust"] = build_rust("prefix-rust", PROGRAMS / "i1/prefix.rs")
    for src_name, dest_name, bazel_path in (
        ("utf8", "utf8-rattle-proved", RATTLE_SRC / "bazel-bin/phase4_utf8/utf8"),
        ("utf8plain", "utf8-rattle-proved-plain", RATTLE_SRC / "bazel-bin/phase4_utf8/utf8_plain"),
        ("prefix", "prefix-rattle-proved", RATTLE_SRC / "bazel-bin/phase3a_d2/prefix/prefix"),
    ):
        if bazel_path.exists():
            dest = BIN / dest_name
            shutil.copy(bazel_path, dest)
            dest.chmod(0o755)
            i_bins[dest_name] = dest

    for lane, binary in i_bins.items():
        workload = "utf8" if lane.startswith("utf8") else "prefix"
        print("bench", lane, flush=True)
        measured = bench(binary)
        measured["text"] = text_info(binary)
        record_lane(summary, rows, "I", workload, lane, measured)
    expect_same(summary["I"]["utf8"], "utf8")
    expect_same(summary["I"]["prefix"], "prefix")

    for kind in ("by_value", "out_param", "small_enum"):
        src = PROGRAMS / "i2" / f"{kind}.rs"
        rb = build_rattle(f"i2-rattle-{kind}", src, True)
        ub = build_rust(f"i2-rust-{kind}", src)
        for lane, binary in ((f"rattle_{kind}", rb), (f"rust_{kind}", ub)):
            print("bench", lane, flush=True)
            measured = bench(binary)
            measured["asm"] = disasm_counts(binary, f"i2-{lane}")
            record_lane(summary, rows, "I", "aggregate", lane, measured)
        if summary["I"]["aggregate"][f"rattle_{kind}"]["result"] != summary["I"]["aggregate"][f"rust_{kind}"]["result"]:
            raise RuntimeError(f"i2 {kind} checksum mismatch")

    # ----- J1 -----
    crc_r = build_rattle("crc-rattle", PROGRAMS / "j1/crc32_scalar.rs", True)
    crc_u = build_rust("crc-rust-scalar", PROGRAMS / "j1/crc32_scalar.rs")
    sha_r = build_rattle("sha-rattle", PROGRAMS / "j1/sha256_scalar.rs", True)
    sha_u = build_rust("sha-rust-scalar", PROGRAMS / "j1/sha256_scalar.rs")
    # hardware crates
    hash_dir = ROOT / "scripts/rust-hash"
    for label, cpu in (("native", "native"), ("v3", "x86-64-v3")):
        env = clean_env()
        env["RUSTFLAGS"] = f"-C opt-level=3 -C lto=fat -C embed-bitcode=yes -C target-cpu={cpu} -C codegen-units=1 -C panic=abort"
        proc = run(["rustup", "run", TOOLCHAIN, "cargo", "build", "--release"], cwd=hash_dir, env=env)
        if proc.returncode != 0:
            raise RuntimeError(proc.stderr)
        dest = BIN / f"rust-hash-{label}"
        shutil.copy(hash_dir / "target/release/rust-hash", dest)
        dest.chmod(0o755)

    for lane, binary, args in (
        ("crc_rattle_scalar", crc_r, []),
        ("crc_rust_scalar", crc_u, []),
        ("crc_rust_hw_native", BIN / "rust-hash-native", ["crc32"]),
        ("crc_rust_hw_v3", BIN / "rust-hash-v3", ["crc32"]),
        ("sha_rattle_scalar", sha_r, []),
        ("sha_rust_scalar", sha_u, []),
        ("sha_rust_hw_native", BIN / "rust-hash-native", ["sha256"]),
        ("sha_rust_hw_v3", BIN / "rust-hash-v3", ["sha256"]),
    ):
        print("bench", lane, flush=True)
        measured = bench(binary, args)
        measured["asm"] = disasm_counts(binary, lane)
        workload = "crc32" if lane.startswith("crc") else "sha256"
        record_lane(summary, rows, "J", workload, lane, measured)
    expect_same(summary["J"]["crc32"], "crc32")
    expect_same(summary["J"]["sha256"], "sha256")

    # ----- J2 ISA-L -----
    isal = BIN / "isal-zlib"
    proc = subprocess.run(
        ["gcc", "-O3", "-march=native", str(ROOT / "scripts/isal_driver.c"), "-lisal", "-o", str(isal)],
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
    )
    (ROOT / "logs/isal-build.txt").write_text(proc.stdout + proc.stderr)
    if proc.returncode != 0:
        summary["J"]["isal"] = {"built": False, "stderr": proc.stderr}
    else:
        summary["J"]["isal"] = {"built": True, "sha256": sha256(isal), "package": "libisal-dev 2.31.0-0.1build1"}
        codecs = {
            "isal": isal,
            "rattle-assembly-proved": Path("/tmp/phase3a-bin/rattle-assembly-proved"),
            "rattle-faster": Path("/tmp/phase3a-bin/rattle-faster"),
            "libdeflate-clang": Path("/tmp/phase3a-bin/libdeflate-clang"),
            "zlib-rs": Path("/tmp/phase3a-bin/zlib-rs"),
        }
        corpora = {
            "silesia": sorted(p for p in Path("/tmp/bench-corpus/silesia").iterdir() if p.is_file()),
            "heldout": sorted(p for p in Path("/tmp/phase3b-heldout").iterdir() if p.is_file()),
        }
        # Common decode stream from libdeflate-clang, level 6. ISA-L encode uses level 3, its maximum.
        for corpus_name, files in corpora.items():
            common_rows = codec_run(codecs["libdeflate-clang"], "compress-zlib", 6, files, Path("/tmp/phase4-zlib/common") / corpus_name)
            common = {row["file"]: row["path"] for row in common_rows}
            summary["J"].setdefault(corpus_name, {})
            for codec_name, binary in codecs.items():
                level = 3 if codec_name == "isal" else 6
                print("codec", corpus_name, codec_name, "level", level, flush=True)
                summary["J"][corpus_name][codec_name] = bench_codec(
                    f"{corpus_name}-{codec_name}", binary, files, common, level
                )
                summary["J"][corpus_name][codec_name]["level"] = level

    summary["meta"]["mismatches"] = 0
    summary["meta"]["hash_failures"] = 0
    summary["meta"]["loadavg_end"] = Path("/proc/loadavg").read_text().strip()
    with (ROOT / "raw/phase4.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
        writer.writeheader()
        writer.writerows(rows)
    (ROOT / "raw/phase4.json").write_text(json.dumps(summary, indent=2) + "\n")
    # hashes
    lines = [f"{sha256(p)}  {p}" for p in sorted(BIN.iterdir()) if p.is_file()]
    (ROOT / "raw/binary-hashes.txt").write_text("\n".join(lines) + "\n")
    print("wrote phase4")


if __name__ == "__main__":
    main()
