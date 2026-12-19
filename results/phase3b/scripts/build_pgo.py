#!/usr/bin/env python3
"""PGO-train libdeflate and zlib-rs strictly on Silesia, then rebuild."""

from __future__ import annotations

import json
import os
import shutil
import subprocess
from pathlib import Path

ROOT = Path("/workspace/results/phase3b")
DRIVER = ROOT / "scripts/libdeflate-driver"
RUST = ROOT / "scripts/rust-codec-driver"
LIB = Path("/tmp/full-suite-src/libdeflate-1.26")
SILESIA = Path("/tmp/bench-corpus/silesia")
BIN = Path("/tmp/phase3b-bin")
WORK = Path("/tmp/phase3b-pgo")
LOG = ROOT / "logs"
LLVM_PROFDATA = Path("/usr/bin/llvm-profdata")
RUST_PROFDATA = Path(
    "/usr/local/rustup/toolchains/1.98.0-x86_64-unknown-linux-gnu/lib/rustlib/x86_64-unknown-linux-gnu/bin/llvm-profdata"
)


def run(cmd: list[str], cwd: Path | None = None, env: dict | None = None) -> None:
    proc = subprocess.run(cmd, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    if proc.returncode != 0:
        raise RuntimeError(f"{cmd} failed\n{proc.stdout}\n{proc.stderr}")


def silesia_files() -> list[Path]:
    return sorted(p for p in SILESIA.iterdir() if p.is_file())


def train(binary: Path, tag: str) -> None:
    streams = WORK / f"train-{tag}"
    streams.mkdir(parents=True, exist_ok=True)
    files = silesia_files()
    args = [str(binary), "compress-zlib", "6"]
    for path in files:
        args.extend([str(path.stat().st_size), str(path)])
    proc = subprocess.run(args, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if proc.returncode != 0:
        raise RuntimeError(proc.stderr.decode(errors="replace"))
    # Split compressed streams using stderr lengths and decode each one.
    offset = 0
    lines = [ln for ln in proc.stderr.decode().splitlines() if ln.strip()]
    if len(lines) != len(files):
        raise RuntimeError(f"{tag} train compress lines {lines!r}")
    for path, line in zip(files, lines):
        length = int(line.split()[1])
        zpath = streams / f"{path.name}.z"
        zpath.write_bytes(proc.stdout[offset : offset + length])
        offset += length
        dec = subprocess.run(
            [str(binary), "decompress-zlib", "6", str(length), str(zpath)],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        )
        if dec.returncode != 0 or dec.stdout != path.read_bytes():
            raise RuntimeError(f"{tag} train roundtrip failed for {path.name}")


def build_libdeflate(compiler: str, tag: str, profile: str, profile_arg: str) -> Path:
    build = WORK / f"libdeflate-{tag}-{profile}"
    if build.exists():
        shutil.rmtree(build)
    build.mkdir(parents=True)
    flags = f"-O3 -DNDEBUG -march=native -flto {profile_arg}"
    run(
        [
            "cmake",
            "-S",
            str(LIB),
            "-B",
            str(build),
            f"-DCMAKE_C_COMPILER={compiler}",
            f"-DCMAKE_C_FLAGS_RELEASE={flags}",
            "-DCMAKE_BUILD_TYPE=Release",
            "-DLIBDEFLATE_BUILD_SHARED_LIB=OFF",
        ]
    )
    run(["cmake", "--build", str(build), "-j", "4"])
    out = BIN / f"libdeflate-{tag}"
    run(
        [
            compiler,
            "-O3",
            "-DNDEBUG",
            "-march=native",
            "-flto",
            *profile_arg.split(),
            "-I",
            str(DRIVER),
            "-I",
            str(LIB),
            str(DRIVER / "main.c"),
            str(DRIVER / "libdeflate.c"),
            str(build / "libdeflate.a"),
            "-o",
            str(out),
        ]
    )
    return out


def build_zlib_rs(profile_flag: str, out_name: str) -> Path:
    env = os.environ.copy()
    env.pop("CARGO_ENCODED_RUSTFLAGS", None)
    env["RUSTUP_TOOLCHAIN"] = "1.98.0"
    env["RUSTFLAGS"] = (
        "-C opt-level=3 -C target-cpu=native -C codegen-units=1 -C lto=fat -C panic=abort "
        + profile_flag
    )
    run(["rustup", "run", "1.98.0", "cargo", "build", "--release"], cwd=RUST, env=env)
    src = RUST / "target/release/rust-codec-driver"
    dest = BIN / out_name
    shutil.copy(src, dest)
    dest.chmod(0o755)
    return dest


def main() -> None:
    BIN.mkdir(parents=True, exist_ok=True)
    WORK.mkdir(parents=True, exist_ok=True)
    LOG.mkdir(parents=True, exist_ok=True)
    record = {"training_corpus": str(SILESIA), "training_files": [p.name for p in silesia_files()], "builds": {}}

    for compiler, tag in (("gcc", "gcc-pgo"), ("clang", "clang-pgo")):
        gen_dir = WORK / f"prof-{tag}"
        if gen_dir.exists():
            shutil.rmtree(gen_dir)
        gen_dir.mkdir(parents=True)
        print("generate", tag, flush=True)
        instrumented = build_libdeflate(compiler, f"{tag}-gen", "gen", f"-fprofile-generate={gen_dir}")
        train(instrumented, tag)
        if compiler == "clang":
            raw = list(gen_dir.glob("*.profraw"))
            if not raw:
                raise RuntimeError(f"no clang profiles in {gen_dir}")
            merged = gen_dir / "merged.profdata"
            run([str(LLVM_PROFDATA), "merge", "-o", str(merged), *map(str, raw)])
            use = f"-fprofile-use={merged}"
        else:
            use = f"-fprofile-use={gen_dir}"
        print("use", tag, flush=True)
        final = build_libdeflate(compiler, tag, "use", use)
        record["builds"][tag] = {"path": str(final), "profile": use, "compiler": compiler}

    print("generate zlib-rs", flush=True)
    prof = WORK / "prof-zlib-rs"
    if prof.exists():
        shutil.rmtree(prof)
    prof.mkdir(parents=True)
    # Clean so the instrumented build is not reused as the final binary.
    shutil.rmtree(RUST / "target", ignore_errors=True)
    instrumented = build_zlib_rs(f"-C profile-generate={prof}", "zlib-rs-pgo-gen")
    train(instrumented, "zlib-rs")
    raw = list(prof.glob("*.profraw"))
    if not raw:
        raise RuntimeError(f"no zlib-rs profiles in {prof}")
    merged = prof / "merged.profdata"
    run([str(RUST_PROFDATA), "merge", "-o", str(merged), *map(str, raw)])
    shutil.rmtree(RUST / "target", ignore_errors=True)
    final = build_zlib_rs(f"-C profile-use={merged}", "zlib-rs-pgo")
    record["builds"]["zlib-rs-pgo"] = {
        "path": str(final),
        "profile": str(merged),
        "profraw_files": len(raw),
        "rustc": "1.98.0",
        "features": "zlib-rs 0.6.8 avx512",
    }
    (ROOT / "raw/pgo-build.json").write_text(json.dumps(record, indent=2) + "\n")
    print("pgo builds done")


if __name__ == "__main__":
    main()
