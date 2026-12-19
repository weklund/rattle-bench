#!/usr/bin/env python3
"""Experiment M: CLI, tooling inventory, debug info, crash, targets, and diagnostics."""

from __future__ import annotations

import json
import os
import shutil
import subprocess
from pathlib import Path

ROOT = Path("/workspace/results/phase5")
RAW = ROOT / "raw"
LOGS = ROOT / "logs"
DIAG = ROOT / "diagnostics"
RATTLE_SRC = Path("/tmp/rattle-src/rattle")
RATTLE = RATTLE_SRC / "build" / "rattle"
WORK = Path("/tmp/phase5-m")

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

BUGS = {
    "type_mismatch": 'fn main() { let x: u32 = "no"; println!("{}", x); }\n',
    "undefined_variable": "fn main() { println!(\"{}\", missing); }\n",
    "use_after_move": 'fn main() { let text = String::from("moved"); let _taken = text; println!("{}", text); }\n',
    "non_exhaustive_match": "enum Token { Num(u32), Word }\nfn score(token: Token) -> u32 { match token { Token::Num(n) => n } }\nfn main() { println!(\"{}\", score(Token::Word)); }\n",
    "syntax_error": "fn main( { println!(\"hi\"); }\n",
}


def run(cmd, cwd=None, timeout=60):
    proc = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=timeout, text=True)
    return {"cmd": cmd, "returncode": proc.returncode, "stdout": proc.stdout, "stderr": proc.stderr}


def search(pattern: str) -> list[str]:
    proc = subprocess.run(
        ["rg", "-l", "--glob", "!bazel-*", "--glob", "!third_party/**", "--glob", "!antt/**", pattern, str(RATTLE_SRC)],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    paths = [line for line in proc.stdout.splitlines() if line]
    return paths[:40]


def main():
    RAW.mkdir(parents=True, exist_ok=True)
    LOGS.mkdir(parents=True, exist_ok=True)
    DIAG.mkdir(parents=True, exist_ok=True)
    if WORK.exists():
        shutil.rmtree(WORK)
    WORK.mkdir()

    help_text = run([str(RATTLE), "--help"])
    (LOGS / "rattle-help.txt").write_text(help_text["stdout"] + help_text["stderr"])
    bare = run([str(RATTLE)])
    (LOGS / "rattle-bare.txt").write_text(bare["stdout"] + bare["stderr"])

    # Cargo compatibility: a normal Cargo package, and whether rattle accepts Cargo.toml.
    cargo_dir = WORK / "cargo-demo"
    (cargo_dir / "src").mkdir(parents=True)
    (cargo_dir / "Cargo.toml").write_text(
        '[package]\nname = "cargo-demo"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\n'
    )
    (cargo_dir / "src" / "main.rs").write_text('fn main() { println!("cargo"); }\n')
    cargo = run(["rustup", "run", "1.98.0", "cargo", "build", "--offline"], cwd=str(cargo_dir), timeout=60)
    rattle_cargo = run(
        [str(RATTLE), "build", "--unproved", "--crate-name", "cargodemo", "--output", str(WORK / "cargo-demo-bin"), str(cargo_dir / "Cargo.toml")],
        cwd=str(RATTLE_SRC),
    )
    (LOGS / "cargo-rustc.txt").write_text(cargo["stdout"] + cargo["stderr"])
    (LOGS / "cargo-rattle.txt").write_text(rattle_cargo["stdout"] + rattle_cargo["stderr"])

    inventory = {
        "formatter": {
            "path": "tools/format/README.md",
            "exists": (RATTLE_SRC / "tools/format/README.md").exists(),
            "cli": "bazel run //tools/format/cli:rattle_format",
        },
        "frames": {"path": "tools/frames/README.md", "exists": (RATTLE_SRC / "tools/frames/README.md").exists()},
        "tracer": {"path": "tools/tracer", "exists": (RATTLE_SRC / "tools/tracer").exists()},
        "profile": {"path": "tools/profile", "exists": (RATTLE_SRC / "tools/profile").exists()},
        "stack_depth": {"path": "tools/stack-depth", "exists": (RATTLE_SRC / "tools/stack-depth").exists()},
        "searches": {
            "language_server": search(r"language.server|lsp-server|tower-lsp"),
            "tree_sitter": search(r"tree-sitter|tree_sitter"),
            "vscode": search(r"vscode|VS Code"),
            "rust_analyzer": search(r"rust-analyzer"),
            "clippy": search(r"\bclippy\b"),
            "rustdoc": search(r"\brustdoc\b"),
        },
        "root_cargo_toml": (RATTLE_SRC / "Cargo.toml").exists(),
        "root_module_bazel": (RATTLE_SRC / "MODULE.bazel").exists(),
        "gdb": shutil.which("gdb"),
        "addr2line": shutil.which("addr2line"),
        "nm": shutil.which("nm"),
    }

    # Build a small debug binary in each lane for DWARF and crash checks.
    crash_rs = WORK / "crash.rs"
    crash_rs.write_text(
        "fn main() {\n    let values = [1u32, 2, 3];\n    let index = std::env::args().len() + 8;\n    println!(\"{}\", values[index]);\n}\n"
    )
    crash_rt = WORK / "crash.rt"
    crash_rt.write_text(
        '#![targets("x86_64-linux")]\n#[unconfined]\nfn main() {\n    let values = [1u32, 2, 3];\n    let index = std::env::args().len() + 8;\n    println!("{}", values[index]);\n}\n'
    )
    rustc_bin = WORK / "crash-rustc"
    dialect_bin = WORK / "crash-dialect"
    native_bin = WORK / "crash-native"
    builds = {
        "rustc": run(["rustup", "run", "1.98.0", "rustc", "--edition", "2021", "-C", "opt-level=0", "-C", "debuginfo=2", str(crash_rs), "-o", str(rustc_bin)]),
        "dialect": run([str(RATTLE), "build", "--unproved", "--crate-name", "crashd", "--output", str(dialect_bin), *LIB_ARGS, f"crashd={crash_rs},core,std"], cwd=str(RATTLE_SRC)),
        "native": run([str(RATTLE), "build", "--unproved", "--crate-name", "crashn", "--output", str(native_bin), *LIB_ARGS, f"crashn={crash_rt},core,std"], cwd=str(RATTLE_SRC)),
    }
    debug = {}
    crashes = {}
    for name, binary in (("rustc", rustc_bin), ("dialect", dialect_bin), ("native", native_bin)):
        sections = run(["readelf", "-S", str(binary)]) if binary.exists() else {"stdout": "", "stderr": "missing", "returncode": 1}
        (LOGS / f"readelf-{name}.txt").write_text(sections["stdout"] + sections["stderr"])
        debug_sections = [line.strip() for line in sections["stdout"].splitlines() if ".debug_" in line]
        nm = run(["nm", "-C", str(binary)]) if binary.exists() else {"stdout": "", "returncode": 1}
        (LOGS / f"nm-{name}.txt").write_text(nm["stdout"][:20000])
        debug[name] = {
            "build_returncode": builds[name]["returncode"],
            "build_stderr": builds[name]["stderr"],
            "debug_sections": debug_sections,
            "has_debug_info": bool(debug_sections),
            "nm_symbol_lines": len(nm["stdout"].splitlines()),
        }
        if binary.exists():
            crashed = run(["taskset", "-c", "0", str(binary)])
            crashes[name] = {
                "returncode": crashed["returncode"],
                "stdout": crashed["stdout"],
                "stderr": crashed["stderr"],
            }
            (LOGS / f"crash-{name}.txt").write_text(
                f"returncode={crashed['returncode']}\nstdout:\n{crashed['stdout']}\nstderr:\n{crashed['stderr']}\n"
            )
            # addr2line the entry if we can find main
            addr = run(["bash", "-lc", f"nm -C {binary} | rg ' main$' | head -1"])
            crashes[name]["nm_main"] = addr["stdout"]

    # Diagnostics side by side.
    diagnostics = {}
    for name, source in BUGS.items():
        rs = WORK / f"{name}.rs"
        rs.write_text(source)
        rustc = run(["rustup", "run", "1.98.0", "rustc", "--edition", "2021", str(rs), "-o", str(WORK / f"{name}-rustc")])
        dialect = run(
            [str(RATTLE), "build", "--unproved", "--crate-name", "bug", "--output", str(WORK / f"{name}-dialect"), *LIB_ARGS, f"bug={rs},core,std"],
            cwd=str(RATTLE_SRC),
        )
        diagnostics[name] = {"rustc": rustc, "dialect": dialect}
        (DIAG / f"{name}.rustc.txt").write_text(rustc["stdout"] + rustc["stderr"])
        (DIAG / f"{name}.rattle.txt").write_text(dialect["stdout"] + dialect["stderr"])

    # Target strings in compiler and docs.
    targets = {
        "x86_64_linux_hits": search(r"x86_64-linux"),
        "aarch64_hits": search(r"aarch64"),
        "windows_hits": search(r"windows"),
        "macos_hits": search(r"macos|darwin"),
        "processor_help": "x86-64-v3 (default) or x86-64-v4+vbmi2+vnni+vpopcntdq",
    }

    # Library module inventory.
    modules = {}
    for lib in ("core", "std", "alloc"):
        root = RATTLE_SRC / "library" / lib / "src"
        modules[lib] = sorted(str(path.relative_to(RATTLE_SRC)) for path in root.rglob("*.rt"))

    payload = {
        "help_returncode": help_text["returncode"],
        "cargo_rustc": {"returncode": cargo["returncode"], "stderr_tail": cargo["stderr"][-500:]},
        "cargo_rattle": rattle_cargo,
        "inventory": inventory,
        "debug": debug,
        "crashes": crashes,
        "diagnostics": {
            name: {
                "rustc_returncode": item["rustc"]["returncode"],
                "dialect_returncode": item["dialect"]["returncode"],
            }
            for name, item in diagnostics.items()
        },
        "targets": {key: (value if isinstance(value, str) else value[:15]) for key, value in targets.items()},
        "module_counts": {key: len(value) for key, value in modules.items()},
    }
    (RAW / "experiment_m.json").write_text(json.dumps(payload, indent=2) + "\n")
    (RAW / "library_modules.json").write_text(json.dumps(modules, indent=2) + "\n")
    (RAW / "tooling_searches.json").write_text(json.dumps(inventory["searches"], indent=2) + "\n")
    (RAW / "target_searches.json").write_text(json.dumps(targets, indent=2) + "\n")
    print("wrote", RAW / "experiment_m.json")
    for name, item in crashes.items():
        print(name, "crash rc", item["returncode"], "stderr", repr(item["stderr"][:120]))
    for name, item in debug.items():
        print(name, "debug", item["has_debug_info"], "sections", len(item["debug_sections"]))


if __name__ == "__main__":
    main()
